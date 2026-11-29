//! macOS 屏幕录制权限检测与引导。
//!
//! xcap 在 macOS 上使用 CoreGraphics 截屏接口，未获授权时不会报错，
//! 只会返回壁纸/黑屏，且 TCC 权限按「责任进程」记录：从终端或 IDE 启动时，
//! 需要授权的是终端/IDE 而不是 QrSnap 本身。这里提供预检、请求与设置页入口。

#[cfg(target_os = "macos")]
mod imp {
    use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

    /// macOS「屏幕录制」设置页（隐私与安全性）
    pub const SETTINGS_URL: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

    /// 当前责任进程是否已获得屏幕录制权限。
    pub fn granted() -> bool {
        CGPreflightScreenCaptureAccess()
    }

    /// 触发系统授权弹窗；返回调用后是否已获授权。
    /// 若之前已拒绝，系统不会再弹窗，需引导用户到设置页手动开启并重启 App。
    pub fn request() -> bool {
        CGRequestScreenCaptureAccess()
    }

    /// 打开「屏幕录制」设置页。
    pub fn open_settings() {
        let _ = open::that(SETTINGS_URL);
    }

    /// 推断是谁启动了本进程：TCC 权限归责任进程所有，
    /// 从终端/IDE 启动时，给 QrSnap 本身授权往往无效。
    pub fn launch_hint() -> Option<String> {
        let out = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg("ps -o comm= -p $(ps -o ppid= -p $$)")
            .output()
            .ok()?;
        let full = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if full.is_empty() {
            return None;
        }
        let name = full.rsplit('/').next().unwrap_or(&full);
        if name.eq_ignore_ascii_case("QrSnap") || name.eq_ignore_ascii_case("launchd") {
            return None;
        }
        Some(format!("检测到由 {name} 启动，请同时给 {name} 授予屏幕录制权限。"))
    }
}

#[cfg(target_os = "macos")]
pub use imp::{SETTINGS_URL, granted, launch_hint, open_settings, request};

#[cfg(not(target_os = "macos"))]
pub const SETTINGS_URL: &str = "";

#[cfg(not(target_os = "macos"))]
pub fn granted() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
pub fn request() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
pub fn open_settings() {}

#[cfg(not(target_os = "macos"))]
pub fn launch_hint() -> Option<String> {
    None
}
