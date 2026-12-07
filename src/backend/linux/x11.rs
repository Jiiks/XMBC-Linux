/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use crate::{
    BackendEvent,
    backend::{TBackEnd, TWindowing, Trigger, XmbclWindow, linux::x11::windowing::Windowing},
};
use delegate::delegate;
use enclose::enclose;
use evdev::{
    AttributeSet, Device, EventType, InputEvent, KeyCode, RelativeAxisCode, uinput::VirtualDevice,
};
use iced::futures::channel::mpsc::UnboundedSender;
use libudev::{Context, Enumerator};
use std::sync::Mutex;
use std::{error::Error, fmt, fs::OpenOptions, os::unix::prelude::OwnedFd, sync::Arc};
use users::os::unix::UserExt;

mod key_translation;
mod windowing;

#[derive(Debug)]
pub enum DeviceError {
    NotFound,
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::NotFound => write!(f, "No matching device found"),
        }
    }
}
impl Error for DeviceError {}

#[allow(unused)]
pub struct BackEnd {
    mouse: Device,
    vkbd: VirtualDevice,
    vmou: VirtualDevice,
    windowing: Windowing,
    tx: UnboundedSender<BackendEvent>,
}

impl BackEnd {
    pub fn new(tx: UnboundedSender<BackendEvent>) -> anyhow::Result<Self> {
        let windowing = windowing::Windowing::new()?;
        let mut s = Self {
            mouse: get_physical_mouse()?,
            vkbd: create_vkbd()?,
            vmou: create_vmou()?,
            windowing,
            tx: tx.clone(),
        };

        s.windowing
            .on_window_focus_changed(enclose! {(tx) move |window| {
                println!("Focus Changed? {window:?}");
                let _ = tx.unbounded_send(BackendEvent::WindowFocusChanged(window));
            }});

        vprintln!("Mouse: {}, VKBD: {:?}, VMOU: {:?}", s.mouse, s.vkbd, s.vmou);

        Ok(s)
    }

    pub fn grab_mouse(&mut self) {
        if !self.mouse.is_grabbed() {
            let _ = self.mouse.grab();
        }
    }

    pub fn release_mouse(&mut self) {
        if self.mouse.is_grabbed() {
            let _ = self.mouse.ungrab();
        }
    }
}

impl TBackEnd for BackEnd {
    fn mouse_click(&mut self, key: crate::backend::Key) {
        println!("MOUSE CLICK {key:?}");
    }

    fn process_inputs<F>(&mut self, should_passthrough: bool, is_remapped: F) -> anyhow::Result<()>
    where
        F: Fn(crate::backend::Trigger, i32) -> Option<crate::backend::Key>,
    {
        // This is not really required as the mouse should always be grabbed.
        if !self.mouse.is_grabbed() {
            return Ok(());
        }

        for event in self.mouse.fetch_events()? {
            if should_passthrough {
                self.vmou.emit(&[event])?;
                continue;
            }
            let trigger = match event.event_type() {
                EventType::KEY => {
                    let key = key_translation::from_linux_evdev_keycode(event.code());
                    Some(Trigger::Key(key))
                }
                EventType::RELATIVE => match evdev::RelativeAxisCode(event.code()) {
                    RelativeAxisCode::REL_WHEEL => Some(tern!(
                        event.value() > 0 ?
                        Trigger::WheelUp :
                        Trigger::WheelDown
                    )),
                    RelativeAxisCode::REL_HWHEEL => Some(tern!(
                        event.value() > 0 ?
                        Trigger::WheelRight :
                        Trigger::WheelLeft
                    )),
                    _ => None,
                },

                _ => None,
            };

            if let Some(trigger) = trigger
                && let Some(remap) = is_remapped(trigger, event.value())
            {
                println!("Remapped {trigger:?} -> {remap:?}");

                let vdev = tern!(remap.is_mouse_button() ? &mut self.vmou : &mut self.vkbd);
                let code = key_translation::to_linux_evdev(remap);

                match trigger {
                    Trigger::Key(_) => {
                        vdev.emit(&[InputEvent::new(EventType::KEY.0, code, event.value())])?;
                    }
                    // Wheel rebind requires full stack
                    Trigger::WheelUp
                    | Trigger::WheelDown
                    | Trigger::WheelLeft
                    | Trigger::WheelRight => {
                        vdev.emit(&[
                            InputEvent::new(EventType::KEY.0, code, 1),
                            InputEvent::new(EventType::SYNCHRONIZATION.0, 0, 0),
                            InputEvent::new(EventType::KEY.0, code, 0),
                        ])?;
                    }
                    _ => {
                        println!("Unknown Trigger");
                    }
                }
                continue;
            }

            // Is not remapped so pass through to the virtual mouse.
            self.vmou.emit(&[event])?;
        }

        Ok(())
    }

    fn list_windows(&mut self, refresh: bool) -> anyhow::Result<Vec<XmbclWindow>> {
        Ok(self.windowing.list_windows(refresh))
    }

    fn get_device_name(&self) -> String {
        self.mouse.name().unwrap_or("Unknown").into()
    }

    //fn get_device_name(&self) -> String {
    //    self.mouse.name().map_or_else(|_| "Unknown".to_string())
    //}

    fn get_focused_window(&mut self) -> Option<XmbclWindow> {
        self.windowing.get_active_window()
    }

    // TODO: No
    fn get_focused_window_cached(&mut self) -> Option<XmbclWindow> {
        let guard = self.windowing.active_window.lock().unwrap();
        guard.clone()
    }

    fn open_url(&self, url: &str) -> anyhow::Result<()> {
        use std::os::unix::process::CommandExt;

        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(url);

        // Drop to user if sudo
        if let (Ok(uid_str), Ok(gid_str)) = (std::env::var("SUDO_UID"), std::env::var("SUDO_GID"))
            && let (Ok(uid), Ok(gid)) = (uid_str.parse::<u32>(), gid_str.parse::<u32>())
        {
            cmd.uid(uid).gid(gid);

            if let Ok(sudo_user) = std::env::var("SUDO_USER")
                && let Some(user) = users::get_user_by_name(&sudo_user)
            {
                cmd.env("HOME", user.home_dir());
            }

            let xdg_runtime_dir = format!("/run/user/{uid}");
            if std::path::Path::new(&xdg_runtime_dir).exists() {
                cmd.env("XDG_RUNTIME_DIR", xdg_runtime_dir);
            }
        }

        cmd.spawn()?;

        Ok(())
    }
}

impl TBackEnd for Arc<Mutex<BackEnd>> {
    delegate! {
        to self.lock().unwrap() {
            fn mouse_click(&mut self, key: crate::backend::Key);
            fn get_device_name(&self) -> String;
            fn list_windows(&mut self, refresh: bool) -> anyhow::Result<Vec<XmbclWindow>>;

            fn process_inputs<F>(&mut self, should_pass_through: bool, is_remapped: F) -> anyhow::Result<()>
            where
                F: Fn(crate::backend::Trigger, i32) -> Option<crate::backend::Key>;
            fn get_focused_window(&mut self) -> Option<XmbclWindow>;
            fn get_focused_window_cached(&mut self) -> Option<XmbclWindow>;
            fn open_url(&self, url: &str) -> anyhow::Result<()>;
        }
    }
}

impl Drop for BackEnd {
    fn drop(&mut self) {
        self.release_mouse();
    }
}

fn create_vmou() -> anyhow::Result<VirtualDevice> {
    let mut rel = AttributeSet::<RelativeAxisCode>::new();
    let mut btns = AttributeSet::<KeyCode>::new();

    rel.insert(RelativeAxisCode::REL_X);
    rel.insert(RelativeAxisCode::REL_Y);
    rel.insert(RelativeAxisCode::REL_WHEEL);

    btns.insert(KeyCode::BTN_LEFT);
    btns.insert(KeyCode::BTN_RIGHT);
    btns.insert(KeyCode::BTN_MIDDLE);

    Ok(VirtualDevice::builder()?
        .name("xmbcl-vmou")
        .with_relative_axes(&rel)?
        .with_keys(&btns)?
        .build()?)
}

fn create_vkbd() -> anyhow::Result<VirtualDevice> {
    let mut keys = AttributeSet::<KeyCode>::new();
    for code in 1..0x100 {
        keys.insert(KeyCode::new(code));
    }

    Ok(VirtualDevice::builder()?
        .name("xmbcl-vkbd")
        .with_keys(&keys)?
        .build()?)
}

fn is_mouse(device: &Device) -> bool {
    let evts = device.supported_events();
    if !evts.contains(EventType::RELATIVE) || !evts.contains(EventType::KEY) {
        return false;
    }

    if let Some(sra) = device.supported_relative_axes() {
        sra.contains(RelativeAxisCode::REL_X) && sra.contains(RelativeAxisCode::REL_Y)
    } else {
        false
    }
}

fn get_physical_mouse() -> anyhow::Result<Device> {
    println!("Getting mouse");
    let ctx = Context::new()?;
    let mut en = Enumerator::new(&ctx)?;
    en.match_subsystem("input")?;

    let mut ret: Option<Device> = None;

    for device in en.scan_devices()? {
        if device.property_value("ID_INPUT").is_none()
            || device.property_value("ID_INPUT_MOUSE").is_none()
        {
            continue;
        }

        let Some(devpath) = device.devpath().and_then(|d| d.to_str()) else {
            println!("Device has no path?");
            continue;
        };

        let Some(syspath) = device.syspath().and_then(|d| d.to_str()) else {
            println!("Device has no path?");
            continue;
        };

        if devpath.contains("/sound/")
            || devpath.contains("LNXSYSTM")
            || devpath.contains("virtual")
        {
            continue;
        }

        if let Some(dev_node) = device.devnode() {
            if let Some(fname) = dev_node.file_name().and_then(|n| n.to_str())
                && !fname.starts_with("event")
            {
                continue;
            }

            /*
                        let fd = OpenOptions::new()
            .read(true)
            .open(dev_node)?;

                         */

            let fd = anyhow::Context::with_context(
                OpenOptions::new()
                    .read(true)
                    //.custom_flags(libc::O_NONBLOCK)
                    .open(dev_node),
                || format!("Failed to open '{}'", dev_node.display()),
            );

            match fd {
                Ok(fd) => {
                    let owned_fd: OwnedFd = fd.into();
                    let evdev = Device::from_fd(owned_fd);
                    match evdev {
                        Ok(device) => {
                            if is_mouse(&device) {
                                println!("Found Device [");
                                println!("   Name: {}", device.name().unwrap_or("_NO_NAME_"));
                                println!("   Path: {}", devpath);
                                println!("   SysP: {}", syspath);
                                println!("   Node: {:?}", dev_node);
                                println!("]");
                                ret = Some(device);
                            } else {
                                println!("Not a mouse {:?}", dev_node);
                            }
                        }
                        Err(e) => {
                            eprintln!("Evdev error {:?} - {:?}", dev_node, e);
                            anyhow::bail!(e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("ERROR {}", e);
                    anyhow::bail!(e);
                }
            }
        }
    }

    if let Some(r) = ret {
        Ok(r)
    } else {
        Err(DeviceError::NotFound.into())
    }
}
