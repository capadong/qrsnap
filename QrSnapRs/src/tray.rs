//! 托盘图标与右键菜单
use tray_icon::menu::{Menu, MenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder};

pub fn create(icon: tray_icon::Icon) -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("capture", "截屏识别 (Alt+Q)", true, None))?;
    menu.append(&MenuItem::with_id("open", "打开主窗口", true, None))?;
    menu.append(&MenuItem::with_id("quit", "退出", true, None))?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("QrSnap — 按 Alt+Q 截屏识别二维码")
        .with_icon(icon)
        .build()?;
    Ok(tray)
}
