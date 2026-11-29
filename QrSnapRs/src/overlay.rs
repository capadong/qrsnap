//! 全屏框选覆盖层：截屏冻结 + 暗遮罩 + 选区交互 + 解码确认
use std::time::{Duration, Instant};
use tiny_skia::{Color, IntSize, Pixmap, PixmapPaint, Transform};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton};
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorIcon, Window, WindowLevel};
use crate::ui::{self, Fonts, IRect};

const HANDLE_CURSORS: [CursorIcon; 8] = [
    CursorIcon::NwResize,
    CursorIcon::NResize,
    CursorIcon::NeResize,
    CursorIcon::EResize,
    CursorIcon::SeResize,
    CursorIcon::SResize,
    CursorIcon::SwResize,
    CursorIcon::WResize,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Idle,
    New { ax: i32, ay: i32 },
    Move { dx: i32, dy: i32 },
    Resize { h: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    None,
    Confirm,
    Cancel,
}

/// 截取整个虚拟桌面（多显示器拼接），返回 (画布, 原点x, 原点y)
pub fn capture_desktop() -> Result<(Pixmap, i32, i32), String> {
    let monitors = xcap::Monitor::all().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("未检测到显示器".into());
    }
    let mut minx = i32::MAX;
    let mut miny = i32::MAX;
    let mut maxx = i32::MIN;
    let mut maxy = i32::MIN;
    let mut geo = Vec::new();
    for m in &monitors {
        // xcap 在 macOS 返回的是屏幕「点」坐标；winit 窗口与鼠标事件用物理像素。
        // Retina 上必须乘 scale_factor，否则覆盖层只有 1/4 大小且位置错位。
        let sf = m.scale_factor().unwrap_or(1.0).max(1.0);
        let x = ((m.x().map_err(|e| e.to_string())? as f32) * sf).round() as i32;
        let y = ((m.y().map_err(|e| e.to_string())? as f32) * sf).round() as i32;
        let w = ((m.width().map_err(|e| e.to_string())? as f32) * sf).round() as u32;
        let h = ((m.height().map_err(|e| e.to_string())? as f32) * sf).round() as u32;
        geo.push((x, y, w, h));
        minx = minx.min(x);
        miny = miny.min(y);
        maxx = maxx.max(x + w as i32);
        maxy = maxy.max(y + h as i32);
    }
    let cw = (maxx - minx) as u32;
    let ch = (maxy - miny) as u32;
    let mut pm = Pixmap::new(cw, ch).ok_or("画布创建失败")?;
    for (m, (x, y, w, h)) in monitors.into_iter().zip(geo) {
        let mut img = m.capture_image().map_err(|e| e.to_string())?;
        if img.dimensions() != (w, h) {
            img = image::imageops::resize(&img, w, h, image::imageops::FilterType::Nearest);
        }
        let sub = Pixmap::from_vec(
            img.into_raw(),
            IntSize::from_wh(w, h).ok_or("子图尺寸非法")?,
        )
        .ok_or("子图转换失败")?;
        pm.draw_pixmap(
            x - minx,
            y - miny,
            sub.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    Ok((pm, minx, miny))
}

pub struct Overlay {
    pub window: Option<Window>,
    pub base: Pixmap,
    pub sel: Option<IRect>,
    pub mode: Mode,
    pub cursor: (i32, i32),
    pub btn_hover: bool,
    pub hover_handle: Option<usize>,
    pub btn_rect: Option<IRect>,
    pub last_click: Option<(Instant, (i32, i32))>,
    /// 是否曾真正获得过焦点。macOS 后台启动时 focus_window() 不一定生效，
    /// 收到 Focused(false) 不能立即取消，否则刚创建就被关掉。
    pub focused_once: bool,
}

impl Overlay {
    /// 离屏构造（自检用，不建真实窗口）
    pub fn offscreen(base: Pixmap) -> Self {
        Overlay {
            window: None,
            base,
            sel: None,
            mode: Mode::Idle,
            cursor: (0, 0),
            btn_hover: false,
            hover_handle: None,
            btn_rect: None,
            last_click: None,
            focused_once: false,
        }
    }

    pub fn new(el: &ActiveEventLoop, base: Pixmap, minx: i32, miny: i32) -> Result<Self, String> {
        let (cw, ch) = (base.width(), base.height());
        let attrs = Window::default_attributes()
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(false)
            .with_inner_size(PhysicalSize::new(cw, ch))
            .with_position(PhysicalPosition::new(minx, miny))
            .with_title("QrSnap Capture");
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        window.set_window_level(WindowLevel::AlwaysOnTop);
        window.set_visible(true);
        window.focus_window();
        window.request_redraw();
        Ok(Overlay {
            window: Some(window),
            base,
            sel: None,
            mode: Mode::Idle,
            cursor: (0, 0),
            btn_hover: false,
            hover_handle: None,
            btn_rect: None,
            last_click: None,
            focused_once: false,
        })
    }

    fn scale(&self) -> f32 {
        self.window.as_ref().map_or(1.5, |w| w.scale_factor() as f32)
    }

    fn handle_pts(&self, sel: IRect) -> [(i32, i32); 8] {
        let cx = (sel.l + sel.r) / 2;
        let cy = (sel.t + sel.b) / 2;
        [
            (sel.l, sel.t),
            (cx, sel.t),
            (sel.r, sel.t),
            (sel.r, cy),
            (sel.r, sel.b),
            (cx, sel.b),
            (sel.l, sel.b),
            (sel.l, cy),
        ]
    }

    fn hit_handle(&self, sel: IRect, x: i32, y: i32) -> Option<usize> {
        for (i, (hx, hy)) in self.handle_pts(sel).into_iter().enumerate() {
            if (x - hx).abs() <= 7 && (y - hy).abs() <= 7 {
                return Some(i);
            }
        }
        None
    }

    /// 鼠标移动；返回是否需要重绘
    pub fn on_move(&mut self) -> bool {
        let (x, y) = self.cursor;
        match self.mode {
            Mode::Idle => {
                let mut redraw = false;
                let hover = self
                    .btn_rect
                    .map_or(false, |b| b.contains(x, y));
                if hover != self.btn_hover {
                    self.btn_hover = hover;
                    redraw = true;
                }
                let hh = self.sel.and_then(|s| self.hit_handle(s, x, y));
                if hh != self.hover_handle {
                    self.hover_handle = hh;
                    redraw = true;
                }
                let icon = if hover {
                    CursorIcon::Pointer
                } else if let Some(i) = hh {
                    HANDLE_CURSORS[i]
                } else if self.sel.map_or(false, |s| s.contains(x, y)) {
                    CursorIcon::Grab
                } else {
                    CursorIcon::Crosshair
                };
                if let Some(w) = &self.window { w.set_cursor(icon); }
                redraw
            }
            Mode::New { ax, ay } => {
                self.sel = Some(rect_between(ax, ay, x, y));
                true
            }
            Mode::Move { dx, dy } => {
                if let Some(s) = self.sel {
                    let ns = clamp_rect(s.translate(dx, dy), self.base.width() as i32, self.base.height() as i32);
                    if ns != s {
                        self.sel = Some(ns);
                    }
                }
                true
            }
            Mode::Resize { h } => {
                if let Some(s) = self.sel {
                    self.sel = Some(resize_rect(s, h, x, y));
                }
                true
            }
        }
    }

    /// 鼠标按键
    pub fn on_press(&mut self, state: ElementState, button: MouseButton) -> Action {
        let (x, y) = self.cursor;
        if button == MouseButton::Right {
            return if state == ElementState::Pressed { Action::Cancel } else { Action::None };
        }
        if button != MouseButton::Left {
            return Action::None;
        }
        if state == ElementState::Released {
            match self.mode {
                Mode::New { .. } | Mode::Resize { .. } => {
                    if let Some(s) = self.sel {
                        if s.w() < 20 || s.h() < 20 {
                            self.sel = None;
                            self.btn_rect = None;
                        }
                    }
                    self.mode = Mode::Idle;
                }
                Mode::Move { .. } => {
                    self.mode = Mode::Idle;
                    if let Some(w) = &self.window { w.set_cursor(CursorIcon::Grab); }
                }
                Mode::Idle => {}
            }
            return Action::None;
        }
        // 左键按下
        // 双击检测（在选区内快速两次点击）
        if let Some(sel) = self.sel {
            if sel.contains(x, y) {
                if let Some((t, (px, py))) = self.last_click {
                    if t.elapsed() < Duration::from_millis(450)
                        && (x - px).abs() < 10
                        && (y - py).abs() < 10
                    {
                        self.last_click = None;
                        return Action::Confirm;
                    }
                }
            }
        }
        self.last_click = Some((Instant::now(), (x, y)));
        if let Some(sel) = self.sel {
            if self.btn_hover && self.btn_rect.map_or(false, |b| b.contains(x, y)) {
                return Action::Confirm;
            }
            if let Some(h) = self.hit_handle(sel, x, y) {
                self.mode = Mode::Resize { h };
                return Action::None;
            }
            if sel.contains(x, y) {
                self.mode = Mode::Move { dx: x - sel.l, dy: y - sel.t };
                if let Some(w) = &self.window { w.set_cursor(CursorIcon::Grabbing); }
                return Action::None;
            }
        }
        self.mode = Mode::New { ax: x, ay: y };
        self.sel = Some(IRect { l: x, t: y, r: x, b: y });
        Action::None
    }

    pub fn render(&mut self, fonts: &Fonts) -> Pixmap {
        let mut pm = self.base.clone();
        let s = self.scale();
        let (w, h) = (pm.width() as f32, pm.height() as f32);

        if let Some(sel) = self.sel.filter(|s| s.w() >= 20 && s.h() >= 20) {
            // 四矩形暗遮罩（选区保持原亮度）
            let dim = Color::from_rgba8(0, 0, 0, 110);
            ui::fill_rect(&mut pm, 0.0, 0.0, w, sel.t as f32, dim);
            ui::fill_rect(&mut pm, 0.0, sel.b as f32, w, h - sel.b as f32, dim);
            ui::fill_rect(&mut pm, 0.0, sel.t as f32, sel.l as f32, sel.h() as f32, dim);
            ui::fill_rect(&mut pm, sel.r as f32, sel.t as f32, w - sel.r as f32, sel.h() as f32, dim);

            // 三分线
            let t3 = Color::from_rgba8(255, 255, 255, 60);
            for i in 1..3 {
                let x = sel.l as f32 + sel.w() as f32 * i as f32 / 3.0;
                ui::stroke_line(&mut pm, x, sel.t as f32, x, sel.b as f32, 1.0, t3);
                let y = sel.t as f32 + sel.h() as f32 * i as f32 / 3.0;
                ui::stroke_line(&mut pm, sel.l as f32, y, sel.r as f32, y, 1.0, t3);
            }

            // 选区边框
            ui::stroke_round(
                &mut pm,
                sel.l as f32 - 1.0,
                sel.t as f32 - 1.0,
                sel.w() as f32 + 2.0,
                sel.h() as f32 + 2.0,
                2.0,
                2.0,
                Color::from_rgba8(90, 170, 255, 255),
            );

            // 8 手柄
            let hs = (5.0 * s).max(5.0);
            for (i, (hx, hy)) in self.handle_pts(sel).into_iter().enumerate() {
                ui::fill_round(&mut pm, hx as f32 - hs, hy as f32 - hs, hs * 2.0, hs * 2.0, 2.0,
                    Color::from_rgba8(255, 255, 255, 255));
                let bc = if self.hover_handle == Some(i) {
                    Color::from_rgba8(46, 124, 246, 255)
                } else {
                    Color::from_rgba8(150, 155, 165, 255)
                };
                ui::stroke_round(&mut pm, hx as f32 - hs, hy as f32 - hs, hs * 2.0, hs * 2.0, 2.0, 1.5, bc);
            }

            // 尺寸提示（选区上方）
            let txt = format!("{} × {}", sel.w(), sel.h());
            let fpx = (12.0 * s).max(12.0);
            let tw = fonts.width(&txt, fpx);
            let cap_w = tw + 20.0 * s;
            let cap_h = 22.0 * s;
            let mut cx = (sel.l + sel.r) as f32 / 2.0 - cap_w / 2.0;
            let mut cy = sel.t as f32 - cap_h - 6.0 * s;
            if cy < 2.0 {
                cy = sel.t as f32 + 6.0 * s;
            }
            cx = cx.max(2.0).min(w - cap_w - 2.0);
            ui::fill_round(&mut pm, cx, cy, cap_w, cap_h, 11.0 * s, Color::from_rgba8(24, 26, 34, 230));
            fonts.draw(&mut pm, &txt, cx + 10.0 * s, cy + (cap_h - fonts.height(fpx)) / 2.0, fpx, Color::WHITE);

            // 提示胶囊 + “识别”按钮（选区下方，放不下则上方）
            let hint = "双击 / 回车识别";
            let hpx = (12.5 * s).max(12.5);
            let hw = fonts.width(hint, hpx);
            let btn_w = (64.0 * s).max(64.0);
            let btn_h = (30.0 * s).max(30.0);
            let gap = 8.0 * s;
            let pad = 12.0 * s;
            let pill_w = pad + hw + pad;
            let total_w = pill_w + gap + btn_w;
            let mut bx = (sel.l + sel.r) as f32 / 2.0 - total_w / 2.0;
            let mut by = sel.b as f32 + 14.0 * s;
            if by + btn_h > h - 4.0 {
                by = sel.t as f32 - btn_h - 14.0 * s;
            }
            if by < 4.0 {
                by = sel.t as f32 + 6.0 * s;
            }
            bx = bx.max(4.0).min(w - total_w - 4.0);
            ui::fill_round(&mut pm, bx, by, pill_w, btn_h, btn_h / 2.0, Color::from_rgba8(24, 26, 34, 230));
            fonts.draw(&mut pm, hint, bx + pad, by + (btn_h - fonts.height(hpx)) / 2.0, hpx,
                Color::from_rgba8(235, 238, 245, 255));
            let btnx = bx + pill_w + gap;
            let btn_c = if self.btn_hover {
                Color::from_rgba8(90, 152, 250, 255)
            } else {
                Color::from_rgba8(46, 124, 246, 255)
            };
            ui::fill_round(&mut pm, btnx, by, btn_w, btn_h, btn_h / 2.0, btn_c);
            fonts.draw_in_rect(&mut pm, "识别",
                IRect { l: btnx as i32, t: by as i32, r: (btnx + btn_w) as i32, b: (by + btn_h) as i32 },
                hpx, Color::WHITE);
            self.btn_rect = Some(IRect {
                l: btnx as i32,
                t: by as i32,
                r: (btnx + btn_w) as i32,
                b: (by + btn_h) as i32,
            });
        } else {
            // 未选区：顶部居中提示
            let hint = "拖拽框选二维码区域 · 双击或回车识别 · Esc 取消";
            let fpx = (13.0 * s).max(13.0);
            let hw = fonts.width(hint, fpx);
            let cap_w = hw + 36.0 * s;
            let cap_h = (36.0 * s).max(36.0);
            let bx = (w - cap_w) / 2.0;
            let by = (20.0 * s).max(20.0);
            ui::fill_round(&mut pm, bx, by, cap_w, cap_h, cap_h / 2.0, Color::from_rgba8(24, 26, 34, 230));
            fonts.draw(&mut pm, hint, bx + 18.0 * s, by + (cap_h - fonts.height(fpx)) / 2.0, fpx,
                Color::from_rgba8(235, 238, 245, 255));
            self.btn_rect = None;
        }
        pm
    }

    /// 裁剪选区为 RGBA
    pub fn crop_sel(&self, sel: IRect) -> (Vec<u8>, u32, u32) {
        let w = sel.w() as u32;
        let h = sel.h() as u32;
        let cw = self.base.width();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        let px = self.base.pixels();
        for y in sel.t..sel.b {
            let row = y as u32 * cw;
            for x in sel.l..sel.r {
                let c = px[(row + x as u32) as usize].demultiply();
                out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
            }
        }
        (out, w, h)
    }
}

fn rect_between(ax: i32, ay: i32, x: i32, y: i32) -> IRect {
    IRect { l: ax.min(x), t: ay.min(y), r: ax.max(x), b: ay.max(y) }
}

fn clamp_rect(r: IRect, w: i32, h: i32) -> IRect {
    let dx = if r.l < 0 { -r.l } else if r.r > w { w - r.r } else { 0 };
    let dy = if r.t < 0 { -r.t } else if r.b > h { h - r.b } else { 0 };
    r.translate(dx, dy)
}

fn resize_rect(s: IRect, h: usize, x: i32, y: i32) -> IRect {
    const MIN: i32 = 20;
    let mut r = s;
    match h {
        0 => { r.l = x.min(r.r - MIN); r.t = y.min(r.b - MIN); }
        1 => { r.t = y.min(r.b - MIN); }
        2 => { r.r = x.max(r.l + MIN); r.t = y.min(r.b - MIN); }
        3 => { r.r = x.max(r.l + MIN); }
        4 => { r.r = x.max(r.l + MIN); r.b = y.max(r.t + MIN); }
        5 => { r.b = y.max(r.t + MIN); }
        6 => { r.l = x.min(r.r - MIN); r.b = y.max(r.t + MIN); }
        _ => { r.l = x.min(r.r - MIN); }
    }
    r
}
