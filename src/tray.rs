use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug, Clone)]
pub struct TrayNotificationEntry {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub enum TrayCommand {
    OpenSettings,
    OpenUrl(String),
    RefreshNow,
    MarkAllDone,
    TestNotification,
    ToggleDnd,
    Quit,
}

pub struct TrayHandle {
    #[cfg(target_os = "linux")]
    handle: Option<ksni::Handle<LinuxTray>>,
    #[cfg(target_os = "windows")]
    tray: Option<tray_icon::TrayIcon>,
}

impl TrayHandle {
    pub fn spawn(tx: UnboundedSender<TrayCommand>) -> Self {
        #[cfg(target_os = "linux")]
        {
            let service = ksni::TrayService::new(LinuxTray {
                tx,
                unread: 0,
                dnd: false,
                entries: Vec::new(),
            });
            let handle = service.handle();
            service.spawn();
            Self {
                handle: Some(handle),
            }
        }

        #[cfg(target_os = "windows")]
        {
            Self {
                tray: spawn_windows_tray(tx),
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = tx;
            Self {}
        }
    }

    pub fn update_state(&self, unread: usize, dnd: bool, entries: Vec<TrayNotificationEntry>) {
        #[cfg(target_os = "linux")]
        if let Some(handle) = &self.handle {
            handle.update(move |tray| {
                tray.unread = unread;
                tray.dnd = dnd;
                tray.entries = entries;
            });
        }

        #[cfg(target_os = "windows")]
        {
            let _ = entries;
            if let Some(tray) = &self.tray {
                let tip = if dnd {
                    format!("GitNoti ({} unread · DND)", unread)
                } else if unread > 0 {
                    format!("GitNoti ({} unread)", unread)
                } else {
                    "GitNoti — All caught up".to_string()
                };
                let _ = tray.set_tooltip(Some(tip));
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = (unread, dnd, entries);
        }
    }
}

/// Generates a crisp RGBA icon programmatically (GitLab orange bell on dark rounded badge)
/// so both window icon and system tray icon work everywhere without external file paths.
pub fn generate_app_icon_rgba(size: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let center = s / 2.0;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let dx = (fx - center).abs();
            let dy = (fy - center).abs();
            let radius = s * 0.24;
            let half = s * 0.46;

            let qx = (dx - (half - radius)).max(0.0);
            let qy = (dy - (half - radius)).max(0.0);
            let dist = (qx * qx + qy * qy).sqrt() - radius;

            let idx = ((y * size + x) * 4) as usize;
            if dist <= 0.5 {
                let mut r = 24u8;
                let mut g = 24u8;
                let mut b = 37u8;

                let nx = (fx - center) / (s * 0.34);
                let ny = (fy - center) / (s * 0.34);

                let in_bell_dome = (-0.78..=0.35).contains(&ny) && {
                    let dome_w = if ny < -0.15 {
                        let t = (ny + 0.78) / 0.63;
                        (1.0 - (1.0 - t) * (1.0 - t)).sqrt() * 0.68
                    } else {
                        0.68 + (ny + 0.15) * 0.38
                    };
                    nx.abs() <= dome_w
                };
                let in_bell_lip = ny > 0.35 && ny <= 0.54 && nx.abs() <= 0.88;
                let in_clapper =
                    ny > 0.58 && ny <= 0.84 && (nx * nx + (ny - 0.60) * (ny - 0.60)) <= 0.08;

                if in_bell_dome || in_bell_lip {
                    let t = ((ny + 0.78) / 1.32).clamp(0.0, 1.0);
                    r = (252.0 - t * 26.0) as u8;
                    g = (109.0 - t * 42.0) as u8;
                    b = (38.0 + t * 3.0) as u8;
                } else if in_clapper {
                    r = 252;
                    g = 163;
                    b = 38;
                }

                let dot_x = center + s * 0.25;
                let dot_y = center - s * 0.25;
                let dot_dist = ((fx - dot_x).powi(2) + (fy - dot_y).powi(2)).sqrt();
                if dot_dist <= s * 0.12 {
                    r = 166;
                    g = 227;
                    b = 161;
                }

                buf[idx] = r;
                buf[idx + 1] = g;
                buf[idx + 2] = b;
                buf[idx + 3] = 255;
            }
        }
    }
    buf
}

#[cfg(target_os = "linux")]
struct LinuxTray {
    tx: UnboundedSender<TrayCommand>,
    unread: usize,
    dnd: bool,
    entries: Vec<TrayNotificationEntry>,
}

#[cfg(target_os = "linux")]
impl ksni::Tray for LinuxTray {
    fn id(&self) -> String {
        "git-noti".to_string()
    }

    fn title(&self) -> String {
        if self.unread > 0 {
            format!("GitNoti ({} unread)", self.unread)
        } else {
            "GitNoti".to_string()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let size = 32u32;
        let rgba = generate_app_icon_rgba(size);
        let mut argb = Vec::with_capacity(rgba.len());
        for px in rgba.as_chunks::<4>().0 {
            argb.push(px[3]);
            argb.push(px[0]);
            argb.push(px[1]);
            argb.push(px[2]);
        }
        vec![ksni::Icon {
            width: size as i32,
            height: size as i32,
            data: argb,
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayCommand::OpenSettings);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        let mut items: Vec<ksni::MenuItem<Self>> = Vec::new();

        let status_label = if self.unread > 0 {
            format!("GitNoti · {} unread", self.unread)
        } else {
            "GitNoti · All caught up".to_string()
        };
        items.push(
            StandardItem {
                label: status_label,
                enabled: false,
                ..Default::default()
            }
            .into(),
        );

        if !self.entries.is_empty() {
            items.push(MenuItem::Separator);
            for entry in self.entries.iter().take(10) {
                let url = entry.url.clone();
                items.push(
                    StandardItem {
                        label: entry.label.clone(),
                        activate: Box::new(move |this: &mut Self| {
                            let _ = this.tx.send(TrayCommand::OpenUrl(url.clone()));
                        }),
                        ..Default::default()
                    }
                    .into(),
                );
            }
        }

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "↻ Sync Now".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::RefreshNow);
                }),
                ..Default::default()
            }
            .into(),
        );

        if self.unread > 0 {
            items.push(
                StandardItem {
                    label: "✓ Mark All Done".to_string(),
                    activate: Box::new(|this: &mut Self| {
                        let _ = this.tx.send(TrayCommand::MarkAllDone);
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }

        items.push(
            StandardItem {
                label: "🔔 Test Notification".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::TestNotification);
                }),
                ..Default::default()
            }
            .into(),
        );

        items.push(
            CheckmarkItem {
                label: "Do Not Disturb".to_string(),
                checked: self.dnd,
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::ToggleDnd);
                }),
                ..Default::default()
            }
            .into(),
        );

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "⚙ Settings & Accounts".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::OpenSettings);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Quit GitNoti".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

#[cfg(target_os = "windows")]
fn spawn_windows_tray(tx: UnboundedSender<TrayCommand>) -> Option<tray_icon::TrayIcon> {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    let menu = Menu::new();
    let settings_item = MenuItem::new("Settings & Accounts", true, None);
    let sync_item = MenuItem::new("Sync Now", true, None);
    let mark_all_item = MenuItem::new("Mark All Done", true, None);
    let test_item = MenuItem::new("Test Notification", true, None);
    let dnd_item = MenuItem::new("Toggle Do Not Disturb", true, None);
    let quit_item = MenuItem::new("Quit GitNoti", true, None);

    let settings_id = settings_item.id().clone();
    let sync_id = sync_item.id().clone();
    let mark_all_id = mark_all_item.id().clone();
    let test_id = test_item.id().clone();
    let dnd_id = dnd_item.id().clone();
    let quit_id = quit_item.id().clone();

    let _ = menu.append(&settings_item);
    let _ = menu.append(&sync_item);
    let _ = menu.append(&mark_all_item);
    let _ = menu.append(&test_item);
    let _ = menu.append(&dnd_item);
    let _ = menu.append(&quit_item);

    let rgba = generate_app_icon_rgba(32);
    let icon = Icon::from_rgba(rgba, 32, 32).ok()?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("GitNoti — Running in background")
        .with_icon(icon)
        .build()
        .ok()?;

    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        while let Ok(ev) = rx.recv() {
            if ev.id == settings_id {
                let _ = tx.send(TrayCommand::OpenSettings);
            } else if ev.id == sync_id {
                let _ = tx.send(TrayCommand::RefreshNow);
            } else if ev.id == mark_all_id {
                let _ = tx.send(TrayCommand::MarkAllDone);
            } else if ev.id == test_id {
                let _ = tx.send(TrayCommand::TestNotification);
            } else if ev.id == dnd_id {
                let _ = tx.send(TrayCommand::ToggleDnd);
            } else if ev.id == quit_id {
                let _ = tx.send(TrayCommand::Quit);
                break;
            }
        }
    });

    Some(tray)
}
