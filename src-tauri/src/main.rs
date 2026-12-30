#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // On Linux Wayland (e.g. Ubuntu GNOME), Mutter ignores client `set_position`
    // for xdg-toplevel windows and centers floating popups. Running GTK via
    // XWayland (`GDK_BACKEND=x11`) enables exact top-right corner positioning
    // for the custom floating toast overlay unless the user overrides it.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11");
    }

    git_noti_lib::run()
}
