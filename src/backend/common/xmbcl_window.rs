/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

#[derive(Debug, Clone)]
pub struct XmbclWindow {
    pub proc_name: String,
    pub pid: u32,
    pub window: u32,
    pub title: String,
    pub instance: String,
    pub class: String,
}

impl std::fmt::Display for XmbclWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ID: {} | Instance: {} | Class: {} | Title: {}",
            self.window, self.instance, self.class, self.title
        )
    }
}

pub fn print_window_vec(windows: Vec<XmbclWindow>) {
    let (id_w, inst_w, class_w) = windows
        .iter()
        .fold((0, 0, 0), |(id_w, inst_w, class_w), w| {
            (
                id_w.max(w.window.to_string().len()),
                inst_w.max(w.instance.chars().count()),
                class_w.max(w.class.chars().count()),
            )
        });

    for w in &windows {
        let title = if w.title.chars().count() > 15 {
            format!("{}...", w.title.chars().take(12).collect::<String>())
        } else {
            w.title.chars().take(15).collect::<String>()
        };

        println!(
            "Window [ID: {:<id_w$} | Instance: {:<inst_w$} | Class: {:<class_w$} | Title: {:<15}]",
            w.window, w.instance, w.class, title
        );
    }
}
