/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt, EventMask, Window,
};
use x11rb::rust_connection::RustConnection;

use crate::backend::{TWindowing, XmbclWindow, print_window_vec};

#[allow(unused)]
#[derive(Debug, Clone)]
pub struct Windowing {
    connection: Arc<RustConnection>,
    screen_num: usize,
    root: u32,
    net_active_window: u32,
    pub active_window: Arc<Mutex<Option<XmbclWindow>>>,
    window_list: Vec<XmbclWindow>,
}

impl Windowing {
    // TODO: error handling as usual
    #[allow(unused)]
    pub fn new() -> anyhow::Result<Self> {
        let (connection, screen_num) = RustConnection::connect(None)?;
        let screen = &connection.setup().roots[screen_num];
        let root = screen.root;

        let net_active_window = connection
            .intern_atom(false, b"_NET_ACTIVE_WINDOW")?
            .reply()?
            .atom;

        Ok(Self {
            connection: connection.into(),
            screen_num,
            root,
            net_active_window,
            active_window: Arc::new(Mutex::new(None)),
            window_list: Vec::new(),
        })
    }

    // If some window has pid 0 then it should be investigated why.
    fn get_window_pid(conn: &RustConnection, window: Window) -> Option<u32> {
        let net_wm_pid = conn
            .intern_atom(false, b"_NET_WM_PID")
            .ok()?
            .reply()
            .ok()?
            .atom;

        let reply = conn
            .get_property(false, window, net_wm_pid, AtomEnum::CARDINAL, 0, 1)
            .ok()?
            .reply()
            .ok()?;

        if reply.value_len == 0 {
            return None;
        }
        reply.value32()?.next()
    }

    fn get_process_name(pid: u32) -> Option<String> {
        let path = format!("/proc/{}/comm", pid);
        std::fs::read_to_string(path)
            .ok()
            .map(|s| s.trim().to_string())
    }
}

impl TWindowing for Windowing {
    fn list_windows(&mut self, refresh: bool) -> Vec<XmbclWindow> {
        if !refresh && !self.window_list.is_empty() {
            return self.window_list.clone();
        }

        self.window_list = list_windows(&self.connection, self.screen_num);
        self.window_list.clone()
    }
    fn get_active_window(&mut self) -> Option<XmbclWindow> {
        let awi = self.get_active_window_id().unwrap();
        let windows = self.list_windows(true);

        windows.iter().find(|w| w.window == awi).cloned()
    }
    fn get_window_class(&self, id: u32) -> Option<(String, String)> {
        get_wm_class(&self.connection, id)
    }
    fn get_active_window_id(&self) -> Option<u32> {
        let reply = self
            .connection
            .get_property(
                false,
                self.root,
                self.net_active_window,
                AtomEnum::WINDOW,
                0,
                1,
            )
            .ok()?
            .reply()
            .ok()?;

        if reply.value_len == 0 {
            return None;
        }

        Some(u32::from_ne_bytes(reply.value[..4].try_into().ok()?))
    }

    fn on_window_focus_changed<F>(&mut self, cb: F)
    where
        F: Fn(XmbclWindow) + Send + 'static,
    {
        let mut this = self.clone();
        thread::spawn(move || {
            let mut active = this.get_active_window_id().unwrap();
            let (conn, screen_num) = RustConnection::connect(None).unwrap();
            let root = conn.setup().roots[screen_num].root;
            let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
            conn.change_window_attributes(root, &aux).unwrap();
            conn.flush().unwrap();
            loop {
                match conn.wait_for_event() {
                    Ok(_event) => {
                        if let Some(cur_active) = this.get_active_window_id() {
                            if cur_active == active {
                                continue;
                            }

                            let awi = this.get_active_window();
                            match awi {
                                Some(w) => {
                                    let mut aw_guard = this.active_window.lock().unwrap();
                                    *aw_guard = Some(w.clone());
                                    cb(w);
                                    active = cur_active;
                                }
                                None => println!("No window even though focus changed?"),
                            }
                        } else {
                            std::thread::sleep(Duration::from_millis(100));
                            println!(
                                "Strange {:?} {}",
                                this.get_active_window_id(),
                                this.net_active_window
                            );
                        }
                    }
                    Err(err) => {
                        eprintln!("X11 error: {:?}", err);
                        break;
                    }
                }
            }
        });
    }
}

#[allow(unused)]
fn list_windows(conn: &RustConnection, screen_num: usize) -> Vec<XmbclWindow> {
    let root = conn.setup().roots[screen_num].root;

    let net_client_list = conn
        .intern_atom(false, b"_NET_CLIENT_LIST")
        .unwrap()
        .reply()
        .unwrap()
        .atom;

    let reply = conn
        .get_property(false, root, net_client_list, AtomEnum::WINDOW, 0, u32::MAX)
        .unwrap()
        .reply()
        .unwrap();

    let windows: Vec<Window> = reply.value32().unwrap().collect();

    let mut ret: Vec<XmbclWindow> = Vec::new();

    for w in windows {
        let get_wm_class = get_wm_class(conn, w);
        let title = get_window_title(conn, w)
            .ok()
            .flatten()
            .unwrap_or_else(|| "Untitled".to_string());

        // TODO: Unknown currently returns 0 which is the kernel pid. This should be fixed to return something else.
        // If some window has pid 0 then it should be investigated why.
        let pid = Windowing::get_window_pid(conn, w).unwrap_or(0);
        let proc_name = Windowing::get_process_name(pid).unwrap_or("Unkwnown".to_string());

        if let Some((instance, class)) = get_wm_class {
            ret.push(XmbclWindow {
                pid,
                proc_name,
                window: w,
                title,
                instance,
                class,
            });
        }
    }

    ret
}

#[allow(unused)]
fn get_wm_class(conn: &RustConnection, window: Window) -> Option<(String, String)> {
    let reply = conn
        .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 1024)
        .ok()?
        .reply()
        .ok()?;

    let bytes = reply.value;
    let parts: Vec<&[u8]> = bytes.split(|b| *b == 0).collect();
    if parts.len() >= 2 {
        Some((
            String::from_utf8_lossy(parts[0]).into(),
            String::from_utf8_lossy(parts[1]).into(),
        ))
    } else {
        None
    }
}

#[allow(unused)]
fn get_window_title(
    conn: &RustConnection,
    window: Window,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let net_wm_name = conn.intern_atom(false, b"_NET_WM_NAME")?.reply()?.atom;
    let utf8_string = conn.intern_atom(false, b"UTF8_STRING")?.reply()?.atom;

    let reply = conn
        .get_property(false, window, net_wm_name, utf8_string, 0, u32::MAX)?
        .reply()?;

    if reply.type_ != x11rb::NONE && !reply.value.is_empty() {
        return Ok(Some(String::from_utf8_lossy(&reply.value).into_owned()));
    }

    let reply = conn
        .get_property(
            false,
            window,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            0,
            u32::MAX,
        )?
        .reply()?;

    if reply.type_ != x11rb::NONE && !reply.value.is_empty() {
        return Ok(Some(String::from_utf8_lossy(&reply.value).into_owned()));
    }

    Ok(None)
}

#[allow(unused)]
pub fn test_windowing(windowing: &mut Windowing) {
    println!("Test Windowing [");
    print_window_vec(windowing.list_windows(true));
    println!("Active Window ID: {:?}", windowing.get_active_window_id());

    if let Some(awi) = windowing.get_active_window() {
        println!("Active Window: {}", awi);
        if let Some(awi_class) = windowing.get_window_class(awi.window) {
            println!("Active Window Class: {:?}", awi_class);
        } else {
            println!("Active Window Class not found!");
        }
    } else {
        println!("Active window not found!");
    }

    println!("]");
}

// TODO: Delete old code ref
/*
fn subscribe(&mut self) -> std::sync::mpsc::Receiver<XmbclWindow> {
        let (tx, rx) = mpsc::channel();
        let mut this = self.clone();
        thread::spawn(move || {
            let mut active = this.get_active_window_id().unwrap();
            let _keep_alive = &tx;
            let (conn, screen_num) = RustConnection::connect(None).unwrap();
            let root = conn.setup().roots[screen_num].root;
            let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
            conn.change_window_attributes(root, &aux).unwrap();
            conn.flush().unwrap();
            loop {
                match conn.wait_for_event() {
                    Ok(_event) => {
                        if let Some(cur_active) = this.get_active_window_id() {
                            if cur_active == active {
                                continue;
                            }

                            let awi = this.get_active_window();
                            match awi {
                                Some(w) => {
                                    let _ = tx.send(w);
                                    active = cur_active;
                                }
                                None => println!("No window even though focus changed?"),
                            }
                        } else {
                            std::thread::sleep(Duration::from_millis(100));
                            println!(
                                "What the fuck? {:?} {}",
                                this.get_active_window_id(),
                                this.net_active_window
                            );
                        }

                        // let cur_active = this.get_active_window_id().unwrap();
                        //if (cur_active == this.net_active_window) {
                        //    continue;
                        //}
                    }
                    Err(err) => {
                        eprintln!("X11 error: {:?}", err);
                        break;
                    }
                }
                //if let Ok(event) = conn.wait_for_event() {
                //    println!("EVENT! {:?}", event);
                //}
            }
        });

        rx
    }
*/
