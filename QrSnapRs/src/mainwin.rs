//! 主窗口：介绍卡片 / 关于页（可拖拽、圆形关闭按钮）
use tiny_skia::{Color, Pixmap};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Icon, Window};
use crate::ui::{self, Fonts, IRect};
use crate::{AUTHOR, GITHUB_URL, VERSION};

const W: f32 = 400.0;
const H: f32 = 220.0;
/// 右下角文字链接（逻辑坐标）：主窗口为「关于」，关于页为「返回」
const LINK_RECT: (f32, f32, f32, f32) = (344.0, 186.0, 42.0, 24.0);
/// 关于页 GitHub 地址的可点击区域
const GITHUB_RECT: (f32, f32, f32, f32) = (18.0, 162.0, 360.0, 22.0);

pub struct MainWin {
    pub window: Window,
    pub cursor: (i32, i32),
    /// 当前是否显示「关于」页
    pub about: bool,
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
            .with_inner_size(LogicalSize::new(W as f64, H as f64))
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
        Ok(MainWin { window, cursor: (0, 0), about: false })
    }

    /// 与绘制函数一致的内容偏移：Windows 卡片在 (8,8)，macOS 铺满窗口
    fn offset(&self) -> f32 {
        let s = self.window.scale_factor() as f32;
        if Self::mac() { -8.0 * s } else { 0.0 }
    }

    fn rect(&self, r: (f32, f32, f32, f32)) -> IRect {
        let s = self.window.scale_factor() as f32;
        let d = self.offset();
        IRect {
            l: (r.0 * s + d) as i32,
            t: (r.1 * s + d) as i32,
            r: ((r.0 + r.2) * s + d) as i32,
            b: ((r.1 + r.3) * s + d) as i32,
        }
    }

    fn in_rect(&self, r: (f32, f32, f32, f32)) -> bool {
        self.rect(r).contains(self.cursor.0, self.cursor.1)
    }

    fn close_circle(&self) -> (f32, f32, f32) {
        let s = self.window.scale_factor() as f32;
        let d = self.offset();
        (374.0 * s + d, 26.0 * s + d, 9.0 * s)
    }

    pub fn close_hover(&self) -> bool {
        let (cx, cy, r) = self.close_circle();
        let dx = self.cursor.0 as f32 - cx;
        let dy = self.cursor.1 as f32 - cy;
        (dx * dx + dy * dy) <= r * r
    }

    /// 右下角链接：主窗口是「关于」，关于页是「返回」
    pub fn link_hover(&self) -> bool {
        self.in_rect(LINK_RECT)
    }

    /// 关于页里的 GitHub 地址
    pub fn github_hover(&self) -> bool {
        self.about && self.in_rect(GITHUB_RECT)
    }

    pub fn render(&self, fonts: &Fonts) -> Pixmap {
        let s = self.window.scale_factor() as f32;
        let w = (W * s) as u32;
        let h = (H * s) as u32;
        if self.about {
            render_about(fonts, self.close_hover(), self.link_hover(), self.github_hover(), s, w, h)
        } else {
            render_main(fonts, self.close_hover(), self.link_hover(), s, w, h)
        }
    }
}

/// 阴影 + 卡片底 + 描边，返回内容偏移量 d
fn card_base(pm: &mut Pixmap, s: f32, w: u32, h: u32) -> f32 {
    let mac = cfg!(target_os = "macos");
    // 卡片外边距：Windows 8px（留阴影），macOS 0（铺满窗口避免黑边）
    let m = if mac { 0.0 } else { 8.0 * s };
    let d = m - 8.0 * s;

    if !mac {
        ui::fill_round(pm, 10.0 * s, 12.0 * s, 384.0 * s, 204.0 * s, 14.0 * s,
            Color::from_rgba8(0, 0, 0, 36));
    }
    // macOS 窗口不透明，圆角四角会露出黑色背景，故用直角
    let radius = if mac { 0.0 } else { 14.0 * s };
    ui::fill_round(pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius,
        Color::from_rgba8(255, 255, 255, 255));
    ui::stroke_round(pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius, 1.0,
        Color::from_rgba8(214, 219, 226, 255));
    d
}

/// 图标块 + 标题 + 副标题（两页共用）
fn draw_brand(pm: &mut Pixmap, fonts: &Fonts, subtitle: &str, s: f32, d: f32) {
    let tile = Color::from_rgba8(34, 178, 214, 255);
    ui::fill_round(pm, 22.0 * s + d, 24.0 * s + d, 44.0 * s, 44.0 * s, 10.0 * s, tile);
    let module = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32| {
        ui::fill_round(pm, (22.0 + x) * s + d, (24.0 + y) * s + d, w * s, h * s, 1.5 * s, Color::WHITE);
    };
    // 三个定位角 + 几个数据点
    module(pm, 6.0, 6.0, 10.0, 10.0);
    module(pm, 9.0, 9.0, 4.0, 4.0);
    module(pm, 28.0, 6.0, 10.0, 10.0);
    module(pm, 31.0, 9.0, 4.0, 4.0);
    module(pm, 6.0, 28.0, 10.0, 10.0);
    module(pm, 9.0, 31.0, 4.0, 4.0);
    module(pm, 20.0, 6.0, 5.0, 5.0);
    module(pm, 20.0, 20.0, 5.0, 5.0);
    module(pm, 28.0, 20.0, 5.0, 5.0);
    module(pm, 20.0, 28.0, 5.0, 5.0);
    module(pm, 28.0, 28.0, 5.0, 10.0);
    module(pm, 6.0, 20.0, 10.0, 4.0);

    let dark = Color::from_rgba8(31, 41, 55, 255);
    let gray = Color::from_rgba8(107, 114, 128, 255);
    fonts.draw(pm, "QrSnap", 78.0 * s + d, 24.0 * s + d, 17.0 * s, dark);
    fonts.draw(pm, subtitle, 78.0 * s + d, 50.0 * s + d, 11.5 * s, gray);
}

/// 圆形关闭按钮
fn draw_close(pm: &mut Pixmap, s: f32, d: f32, hover: bool) {
    let (cx, cy, r) = (374.0 * s + d, 26.0 * s + d, 9.0 * s);
    if hover {
        ui::fill_circle(pm, cx, cy, r, Color::from_rgba8(229, 72, 77, 255));
    } else {
        ui::fill_circle(pm, cx, cy, r, Color::from_rgba8(240, 241, 243, 255));
        ui::stroke_line(pm, cx - r, cy, cx + r, cy, 1.0, Color::from_rgba8(220, 223, 228, 255));
    }
    let xc = Color::from_rgba8(120, 126, 138, 255);
    let (xr, xw) = (r * 0.45, 1.8 * s);
    ui::stroke_line(pm, cx - xr, cy - xr, cx + xr, cy + xr, xw, xc);
    ui::stroke_line(pm, cx - xr, cy + xr, cx + xr, cy - xr, xw, xc);
}

/// 纯绘制函数（不依赖真实窗口，可离屏自检）
pub fn render_main(fonts: &Fonts, close_hover: bool, link_hover: bool, s: f32, w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    let d = card_base(&mut pm, s, w, h);
    draw_brand(&mut pm, fonts, "二维码截屏识别工具", s, d);

    let body = Color::from_rgba8(55, 65, 81, 255);
    let gray = Color::from_rgba8(107, 114, 128, 255);
    let blue = Color::from_rgba8(46, 124, 246, 255);
    let hint = if MainWin::mac() { "按 Option+Q 启动截屏，拖拽框选二维码区域" } else { "按 Alt+Q 启动截屏，拖拽框选二维码区域" };
    fonts.draw(&mut pm, hint, 22.0 * s + d, 86.0 * s + d, 12.5 * s, body);
    fonts.draw(&mut pm, "自动识别网址 / Wi-Fi / 联系人 / 文本", 22.0 * s + d, 108.0 * s + d, 12.5 * s, body);
    fonts.draw(&mut pm, "识别结果支持一键打开与复制", 22.0 * s + d, 130.0 * s + d, 12.5 * s, body);
    fonts.draw(&mut pm, "关闭窗口后驻留系统托盘 · 托盘右键可退出", 22.0 * s + d, 168.0 * s + d, 10.5 * s, gray);

    // 底部：版本号 + 「关于」入口
    fonts.draw(&mut pm, &format!("v{VERSION}"), 22.0 * s + d, 192.0 * s + d, 10.5 * s, gray);
    let link_color = if link_hover { Color::from_rgba8(24, 92, 200, 255) } else { blue };
    fonts.draw(&mut pm, "关于", 352.0 * s + d, 192.0 * s + d, 11.5 * s, link_color);
    ui::stroke_line(&mut pm, 352.0 * s + d, 206.0 * s + d, 352.0 * s + d + fonts.width("关于", 11.5 * s), 206.0 * s + d, 1.0, link_color);

    draw_close(&mut pm, s, d, close_hover);
    pm
}

/// 关于页离屏绘制函数
pub fn render_about(fonts: &Fonts, close_hover: bool, back_hover: bool, github_hover: bool, s: f32, w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    let d = card_base(&mut pm, s, w, h);
    draw_brand(&mut pm, fonts, "二维码截屏识别工具", s, d);

    let body = Color::from_rgba8(55, 65, 81, 255);
    let gray = Color::from_rgba8(107, 114, 128, 255);
    let blue = Color::from_rgba8(46, 124, 246, 255);
    fonts.draw(&mut pm, "一个即按即用的桌面二维码截屏识别工具", 22.0 * s + d, 84.0 * s + d, 11.5 * s, body);
    fonts.draw(&mut pm, "全局热键唤起框选，自动识别二维码内容", 22.0 * s + d, 104.0 * s + d, 11.5 * s, body);
    fonts.draw(&mut pm, "支持网址 / Wi-Fi / 联系人 / 邮箱 / 电话 / 文本", 22.0 * s + d, 124.0 * s + d, 11.0 * s, body);
    fonts.draw(&mut pm, &format!("Windows 与 macOS 双平台支持 · 作者：{AUTHOR}"), 22.0 * s + d, 144.0 * s + d, 11.0 * s, body);

    // GitHub 地址：可点击打开
    let gh = format!("GitHub: {GITHUB_URL}");
    let gh_color = if github_hover { Color::from_rgba8(24, 92, 200, 255) } else { blue };
    fonts.draw(&mut pm, &gh, 22.0 * s + d, 166.0 * s + d, 10.5 * s, gh_color);
    ui::stroke_line(&mut pm, 22.0 * s + d, 179.0 * s + d, 22.0 * s + d + fonts.width(&gh, 10.5 * s), 179.0 * s + d, 1.0, gh_color);

    fonts.draw(&mut pm, &format!("v{VERSION}"), 22.0 * s + d, 192.0 * s + d, 10.5 * s, gray);
    let back_color = if back_hover { Color::from_rgba8(24, 92, 200, 255) } else { blue };
    fonts.draw(&mut pm, "返回", 352.0 * s + d, 192.0 * s + d, 11.5 * s, back_color);
    ui::stroke_line(&mut pm, 352.0 * s + d, 206.0 * s + d, 352.0 * s + d + fonts.width("返回", 11.5 * s), 206.0 * s + d, 1.0, back_color);

    draw_close(&mut pm, s, d, close_hover);
    pm
}
