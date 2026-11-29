//! 主窗口：介绍卡片（可拖拽、圆形关闭按钮）
use tiny_skia::{Color, Pixmap};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Icon, Window};
use crate::ui::{self, Fonts};

pub struct MainWin {
    pub window: Window,
    pub cursor: (i32, i32),
}

impl MainWin {
    /// macOS 的 softbuffer 窗口不支持透明合成（半透明像素会渲染成黑色），
    /// 因此 macOS 上关闭透明、卡片铺满整个窗口；Windows 保持阴影+透明。
    pub fn mac() -> bool {
        cfg!(target_os = "macos")
    }

    pub fn new(el: &ActiveEventLoop, icon: Option<Icon>) -> Result<Self, String> {
        let attrs = Window::default_attributes()
            .with_title("QrSnap")
            .with_decorations(false)
            .with_transparent(!Self::mac())
            .with_resizable(false)
            .with_inner_size(LogicalSize::new(400.0f64, 220.0f64))
            .with_window_icon(icon);
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        // 启动时在主显示器居中（物理像素计算，兼容多屏与缩放）
        if let Some(mon) = window.current_monitor().or_else(|| el.primary_monitor()) {
            let ms = mon.size();
            let mp = mon.position();
            let ws = window.outer_size();
            let x = mp.x + (ms.width as i32 - ws.width as i32) / 2;
            let y = mp.y + (ms.height as i32 - ws.height as i32) / 2;
            window.set_outer_position(winit::dpi::PhysicalPosition::new(x, y));
        }
        window.focus_window();
        Ok(MainWin { window, cursor: (0, 0) })
    }

    fn close_circle(&self) -> (f32, f32, f32) {
        let s = self.window.scale_factor() as f32;
        // 卡片原点：Windows 在 (8,8)，macOS 在 (0,0)
        let d = if Self::mac() { -8.0 * s } else { 0.0 };
        (374.0 * s + d, 26.0 * s + d, 9.0 * s)
    }

    pub fn close_hover(&self) -> bool {
        let (cx, cy, r) = self.close_circle();
        let dx = self.cursor.0 as f32 - cx;
        let dy = self.cursor.1 as f32 - cy;
        (dx * dx + dy * dy) <= r * r
    }

    pub fn render(&self, fonts: &Fonts) -> Pixmap {
        let s = self.window.scale_factor() as f32;
        render_main(fonts, self.close_hover(), s, (400.0 * s) as u32, (220.0 * s) as u32)
    }
}

/// 纯绘制函数（不依赖真实窗口，可离屏自检）
pub fn render_main(fonts: &Fonts, close_hover: bool, s: f32, w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    let mac = cfg!(target_os = "macos");
    // 卡片外边距：Windows 8px（留阴影），macOS 0（铺满窗口避免黑边）
    let m = if mac { 0.0 } else { 8.0 * s };
    // 内容偏移：卡片原点从 (8,8) 变为 (m,m)
    let d = m - 8.0 * s;

    // 阴影（仅 Windows）+ 卡片 + 描边
    if !mac {
        ui::fill_round(&mut pm, 10.0 * s, 12.0 * s, 384.0 * s, 204.0 * s, 14.0 * s,
            Color::from_rgba8(0, 0, 0, 36));
    }
    // macOS 窗口不透明，圆角四角会露出黑色背景，故用直角
    let radius = if mac { 0.0 } else { 14.0 * s };
    ui::fill_round(&mut pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius,
        Color::from_rgba8(255, 255, 255, 255));
    ui::stroke_round(&mut pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius, 1.0,
        Color::from_rgba8(214, 219, 226, 255));

    // 图标块：青蓝底 + 白色二维码图案
    let tile = Color::from_rgba8(34, 178, 214, 255);
    ui::fill_round(&mut pm, 22.0 * s + d, 24.0 * s + d, 44.0 * s, 44.0 * s, 10.0 * s, tile);
    let module = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32| {
        ui::fill_round(pm, (22.0 + x) * s + d, (24.0 + y) * s + d, w * s, h * s, 1.5 * s, Color::WHITE);
    };
        // 三个定位角 + 几个数据点
        module(&mut pm, 6.0, 6.0, 10.0, 10.0);
        module(&mut pm, 9.0, 9.0, 4.0, 4.0);
        module(&mut pm, 28.0, 6.0, 10.0, 10.0);
        module(&mut pm, 31.0, 9.0, 4.0, 4.0);
        module(&mut pm, 6.0, 28.0, 10.0, 10.0);
        module(&mut pm, 9.0, 31.0, 4.0, 4.0);
        module(&mut pm, 20.0, 6.0, 5.0, 5.0);
        module(&mut pm, 20.0, 20.0, 5.0, 5.0);
        module(&mut pm, 28.0, 20.0, 5.0, 5.0);
        module(&mut pm, 20.0, 28.0, 5.0, 5.0);
        module(&mut pm, 28.0, 28.0, 5.0, 10.0);
        module(&mut pm, 6.0, 20.0, 10.0, 4.0);

        // 标题与副标题
        let dark = Color::from_rgba8(31, 41, 55, 255);
        let gray = Color::from_rgba8(107, 114, 128, 255);
        let hint = if MainWin::mac() { "按 Option+Q 启动截屏，拖拽框选二维码区域" } else { "按 Alt+Q 启动截屏，拖拽框选二维码区域" };
        fonts.draw(&mut pm, "QrSnap", 78.0 * s + d, 24.0 * s + d, 17.0 * s, dark);
        fonts.draw(&mut pm, "二维码截屏识别工具", 78.0 * s + d, 50.0 * s + d, 11.5 * s, gray);

        let body = Color::from_rgba8(55, 65, 81, 255);
        fonts.draw(&mut pm, hint, 22.0 * s + d, 86.0 * s + d, 12.5 * s, body);
        fonts.draw(&mut pm, "自动识别网址 / Wi-Fi / 联系人 / 文本", 22.0 * s + d, 108.0 * s + d, 12.5 * s, body);
        fonts.draw(&mut pm, "识别结果支持一键打开与复制", 22.0 * s + d, 130.0 * s + d, 12.5 * s, body);
        fonts.draw(&mut pm, "关闭窗口后驻留系统托盘 · 托盘右键可退出", 22.0 * s + d, 168.0 * s + d, 10.5 * s, gray);

        // 圆形关闭按钮
        let (cx, cy, r) = (374.0 * s + d, 26.0 * s + d, 9.0 * s);
        if close_hover {
            ui::fill_circle(&mut pm, cx, cy, r, Color::from_rgba8(229, 72, 77, 255));
        } else {
            ui::fill_circle(&mut pm, cx, cy, r, Color::from_rgba8(240, 241, 243, 255));
            ui::stroke_line(&mut pm, cx - r, cy, cx + r, cy, 1.0, Color::from_rgba8(220, 223, 228, 255));
        }
        let xc = Color::from_rgba8(120, 126, 138, 255);
        let (xr, xw) = (r * 0.45, 1.8 * s);
        ui::stroke_line(&mut pm, cx - xr, cy - xr, cx + xr, cy + xr, xw, xc);
        ui::stroke_line(&mut pm, cx - xr, cy + xr, cx + xr, cy - xr, xw, xc);

        pm
}
