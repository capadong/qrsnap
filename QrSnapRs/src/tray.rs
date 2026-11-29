//! 托盘图标与右键菜单
use tray_icon::menu::{Menu, MenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder};
use crate::VERSION;

pub fn create(icon: tray_icon::Icon) -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let mac = cfg!(target_os = "macos");
    let hk = if mac { "Option+Q" } else { "Alt+Q" };
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("capture", format!("截屏识别 ({hk})").as_str(), true, None))?;
    menu.append(&MenuItem::with_id("open", "打开主窗口", true, None))?;
    menu.append(&MenuItem::with_id("about", format!("关于 QrSnap v{VERSION}").as_str(), true, None))?;
    menu.append(&MenuItem::with_id("quit", "退出", true, None))?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(format!("QrSnap v{VERSION} — 按 {hk} 截屏识别二维码").as_str())
        .with_icon(icon)
        .build()?;
    Ok(tray)
}
