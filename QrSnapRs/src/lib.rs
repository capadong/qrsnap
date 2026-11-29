//! QrSnap 库模块（供主程序与自检工具共用）

/// 版本号：与 Cargo.toml 保持单一来源，主窗口 / 托盘 / 关于页共用
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// GitHub 仓库地址（关于页可点击打开）
pub const GITHUB_URL: &str = "https://github.com/capadong/qrsnap";
/// 作者
pub const AUTHOR: &str = "capad";

pub mod content;
pub mod macos_permission;
pub mod mainwin;
pub mod overlay;
pub mod qrdecode;
pub mod resultwin;
pub mod tray;
pub mod ui;
