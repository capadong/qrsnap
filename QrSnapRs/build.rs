//! 构建脚本
//! Windows 平台把预编译的 qrsnap.res（含应用图标，由 Windows SDK 的 rc.exe
//! 从 assets/qrsnap.rc 生成）链接进 exe，资源管理器/桌面/任务栏即可显示图标。
//! 之所以不用 winresource/winres：它们定位 rc.exe 需要访问注册表，
//! 在受限环境（沙箱）下不可用；预编译 .res 方案零外部依赖。
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let res = std::path::Path::new("assets/qrsnap.res");
        println!("cargo:rerun-if-changed=assets/qrsnap.res");
        if res.exists() {
            let abs = res.canonicalize().unwrap();
            println!("cargo:rustc-link-arg-bins={}", abs.display());
        }
    }
}
