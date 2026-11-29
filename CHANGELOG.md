# QrSnap 更新日志

版本号取自 `QrSnapRs/Cargo.toml`，主窗口、托盘提示、关于页与安装包标签共用同一来源。

## v0.3.0 — 2026-11-30

### 新增
- 主窗口底部显示版本号，并提供「关于」入口；托盘右键菜单新增「关于 QrSnap v0.3.0」。
- 关于页：软件简介、作者 **capad**、GitHub 地址 `https://github.com/capadong/qrsnap`（可点击打开）。
- macOS 屏幕录制权限预检与引导卡片：自动打开系统设置、识别终端/IDE 责任进程、提示重启与旧授权条目处理。
- macOS 打包的 `Info.plist` 增加 `NSScreenCaptureUsageDescription` 权限声明。

### 修复
- macOS 上覆盖层创建后收到 `Focused(false)` 就被立即取消，表现为「按快捷键没反应」；改为获得过焦点后失焦才关闭。
- Retina 屏坐标不一致：xcap 返回屏幕点坐标，winit 使用物理像素，现按 `scale_factor` 换算，选区覆盖完整屏幕。
- 覆盖层创建后显式显示并请求重绘。

> 本版本提交：版本号与关于页（本次提交）、macOS 权限与覆盖层修复（工作区改动）。

## v0.2.1 — 2026-11-29

- `84ee71e` macOS 修复：卡片改直角消除四角黑边；`⌥` 符号缺字形改为 `Option+Q` 文字。

## v0.2.0 — 2026-11-29

- `a77921b` macOS 适配：窗口不透明化消除黑边；热键提示按平台显示 `⌥Q` / `Alt+Q`；新增 .NET 版 macOS 构建任务。

## v0.1.0 — 2026-11-29

- `58b2a31` 修复 release 工作流：Windows 打包改用 `Compress-Archive`。
- `283500e` 新增 tag 触发的 Release 工作流：Rust Windows exe + .NET zip + macOS DMG 自动发布。
- `b0dc57f` exe 内嵌应用图标（rc.exe 预编译 `.res`）；macOS 工作流增加 icns 图标与 DMG 打包。
- `de2ec2c` macOS 支持准备：按平台加载系统字体；新增 GitHub Actions macOS 构建工作流。
- `7ed6d4d` 主窗体启动后居中显示。
- `fd86a71` Rust 版本（winit + softbuffer + tiny-skia + xcap + rqrr）。

## v0.1 — 2026-11-06

- `a91fffd` / `447d61b` 截图与 README 更新。
- `816554a` / `0f7cbbc` / `7fb1c53` C++ 版界面截图、LICENSE、README。
- `f44432c` 修复鼠标选区遮罩闪烁与提示文字溢出。
- `98a97ab` / `9b0103a` / `c132d30` 提示语样式、最小化与关闭按钮、初始项目文件。

## 完整提交记录

```text
84ee71e 2026-11-29 macOS 修复：卡片改直角消除四角黑边；⌥ 符号缺字形改为 Option+Q 文字
a77921b 2026-11-29 macOS 适配：窗口不透明化消除黑边；热键提示按平台显示 ⌥Q/Alt+Q；新增 .NET 版 macOS 构建任务
58b2a31 2026-11-29 修复 release 工作流：Windows 打包改用 Compress-Archive
283500e 2026-11-29 新增 tag 触发的 Release 工作流：Rust Windows exe + .NET zip + macOS DMG 自动发布
b0dc57f 2026-11-28 exe 内嵌应用图标（rc.exe 预编译 .res 方案）；macOS 工作流增加 icns 图标与 DMG 打包
de2ec2c 2026-11-28 macOS 支持准备：按平台加载系统字体；新增 GitHub Actions macOS 构建工作流
7ed6d4d 2026-11-28 主窗体启动后居中显示
fd86a71 2026-11-26 rust 版本
a91fffd 2026-11-06 screenshots
447d61b 2026-11-06 update readme.md
ddde1f2 2026-11-06 Merge branch 'dev' of https://gitee.com/capad/qrsnap into dev
98d03d4 2026-11-06 update gitingore
816554a 2026-11-06 添加 README 引用的 C++ 版界面截图
0f7cbbc 2026-11-06 add LICENSE.
7fb1c53 2026-11-06 c++ version 添加 readme
f44432c 2026-11-06 修改鼠标选区时遮罩闪烁的问题 修改提示文字超出背景区域的问题
fa1d3d5 2026-11-06 c++ version
98a97ab 2026-11-01 重绘选取完成后提示语样式，更醒目
9b0103a 2026-11-01 增加最小化和关闭按钮 修改软件icon（程序生成）
c132d30 2026-11-01 Add project files.
```
