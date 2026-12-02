    mod tray_port {
        use super::*;
        use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
        use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Action { Show, Settings, Folder, Quit }

        pub(super) struct Controller {
            _icon: TrayIcon,
            pub(super) rx: mpsc::Receiver<Action>,
            show: MenuItem,
            settings: MenuItem,
            folder: MenuItem,
            quit: MenuItem,
        }

        fn label(lang: Language, chinese: &'static str, english: &'static str, spanish: &'static str) -> &'static str {
            match lang {
                Language::Chinese => chinese,
                Language::English => english,
                Language::Spanish => spanish,
            }
        }

        impl Controller {
            pub(super) fn new(ctx: &egui::Context, lang: Language) -> Result<Self, String> {
                let menu = Menu::new();
                let show = MenuItem::new(label(lang, "显示控制条", "Show toolbar", "Mostrar barra"), true, None);
                let settings = MenuItem::new(label(lang, "设置", "Settings", "Configuración"), true, None);
                let folder = MenuItem::new(label(lang, "打开文件夹", "Open recordings folder", "Abrir carpeta"), true, None);
                let quit = MenuItem::new(label(lang, "退出软件", "Exit ScreenRust", "Salir de ScreenRust"), true, None);
                for item in [&show, &settings, &folder] {
                    menu.append(item).map_err(|error| format!("托盘菜单创建失败：{error}"))?;
                }
                menu.append(&PredefinedMenuItem::separator())
                    .map_err(|error| format!("托盘分隔线创建失败：{error}"))?;
                menu.append(&quit).map_err(|error| format!("托盘退出菜单创建失败：{error}"))?;
                let icon = Icon::from_rgba(include_bytes!("../../assets/icon_64.rgba").to_vec(), 64, 64)
                    .map_err(|error| format!("托盘图标解码失败：{error}"))?;
                let (tx, rx) = mpsc::channel();
                let icon = TrayIconBuilder::new()
                    .with_icon(icon)
                    .with_tooltip("ScreenRust")
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false)
                    .build()
                    .map_err(|error| format!("无法创建 Windows 系统托盘图标：{error}"))?;

                let show_id = show.id().clone();
                let settings_id = settings.id().clone();
                let folder_id = folder.id().clone();
                let quit_id = quit.id().clone();
                let menu_sender = tx.clone();
                let menu_ctx = ctx.clone();
                MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
                    let action = if event.id == show_id { Some(Action::Show) }
                        else if event.id == settings_id { Some(Action::Settings) }
                        else if event.id == folder_id { Some(Action::Folder) }
                        else if event.id == quit_id { Some(Action::Quit) }
                        else { None };
                    if let Some(action) = action {
                        if menu_sender.send(action).is_ok() {
                            win_keys::show_when_hotkey();
                            menu_ctx.request_repaint();
                        }
                    }
                }));
                let click_ctx = ctx.clone();
                TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                    if let TrayIconEvent::Click { button: MouseButton::Left,
                        button_state: MouseButtonState::Up, .. } = event {
                        if tx.send(Action::Show).is_ok() {
                            win_keys::show_when_hotkey();
                            click_ctx.request_repaint();
                        }
                    }
                }));
                Ok(Self { _icon: icon, rx, show, settings, folder, quit })
            }

            pub(super) fn update_language(&self, lang: Language) {
                self.show.set_text(label(lang,"显示控制条","Show toolbar","Mostrar barra"));
                self.settings.set_text(label(lang,"设置","Settings","Configuración"));
                self.folder.set_text(label(lang,"打开文件夹","Open recordings folder","Abrir carpeta"));
                self.quit.set_text(label(lang,"退出软件","Exit ScreenRust","Salir de ScreenRust"));
            }
        }
    }

