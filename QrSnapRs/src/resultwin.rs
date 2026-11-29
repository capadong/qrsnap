//! 结果卡片窗口：分类图标 + 内容 + 打开/复制按钮，失焦自动关闭
use tiny_skia::{Color, Pixmap};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorIcon, Window};
use crate::content::{Content, Kind};
use crate::ui::{self, Fonts, IRect};

pub struct ResultWin {
    pub window: Window,
    pub content: Content,
    pub error: bool,
    pub lines: Vec<String>,
    pub open_rect: Option<IRect>,
    pub copy_rect: Option<IRect>,
    pub open_hover: bool,
    pub copy_hover: bool,
    pub copied: bool,
    pub cursor: (i32, i32),
    /// 曾真正获得过焦点；后台启动时未激活就收到 Focused(false) 不应关闭卡片。
    pub focused_once: bool,
}

impl ResultWin {
    pub fn new(
        el: &ActiveEventLoop,
        content: Content,
        error: bool,
        fonts: &Fonts,
    ) -> Result<Self, String> {
        // 先按逻辑像素折行（380 逻辑宽 / 14px），据此确定高度
        let text = content.lines.join("\n");
        let lines = if error {
            content.lines.clone()
        } else {
            fonts.wrap(&text, 380.0, 14.0)
        };
        let n = lines.len() as f64;
        let lh = 64.0 + n * 22.0 + 62.0;
        let attrs = Window::default_attributes()
            .with_title("QrSnap 结果")
            .with_decorations(false)
            // macOS softbuffer 不支持透明合成，关闭透明避免黑边
            .with_transparent(!crate::mainwin::MainWin::mac())
            .with_resizable(false)
            .with_inner_size(LogicalSize::new(420.0f64, lh));
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        window.focus_window();

        let sf = window.scale_factor() as f32;
        // 重新按物理像素折行
        let fpx = 14.0 * sf;
        let lines = if error { lines } else { fonts.wrap(&text, 380.0 * sf, fpx) };

        let n = lines.len() as f32;
        let ph = (64.0 + n * 22.0 + 62.0) * sf;
        let by = ph - 44.0 * sf;
        let mut open_rect = None;
        let mut copy_rect = None;
        if !error {
            let copy_l = ((420.0 - 20.0 - 70.0) * sf) as i32;
            let copy_r = ((420.0 - 20.0) * sf) as i32;
            if content.kind != Kind::Permission {
                copy_rect = Some(IRect {
                    l: copy_l,
                    t: by as i32,
                    r: copy_r,
                    b: (by + 34.0 * sf) as i32,
                });
            }
            if content.url.is_some() {
                open_rect = Some(IRect {
                    l: copy_l - (80.0 * sf) as i32,
                    t: by as i32,
                    r: copy_l,
                    b: (by + 34.0 * sf) as i32,
                });
            }
        }

        Ok(ResultWin {
            window,
            content,
            error,
            lines,
            open_rect,
            copy_rect,
            open_hover: false,
            copy_hover: false,
            copied: false,
            cursor: (0, 0),
            focused_once: false,
        })
    }

    fn scale(&self) -> f32 {
        self.window.scale_factor() as f32
    }

    pub fn render(&self, fonts: &Fonts) -> Pixmap {
        let s = self.scale();
        let w = (420.0 * s) as u32;
        let h = self.window.inner_size().height;
        render_card(fonts, &self.content, self.error, &self.lines, s, w, h,
            self.copied, self.open_hover, self.copy_hover)
    }

    pub fn on_move(&mut self) -> bool {
        let (x, y) = self.cursor;
        let oh = self.open_rect.map_or(false, |r| r.contains(x, y));
        let ch = self.copy_rect.map_or(false, |r| r.contains(x, y));
        let mut redraw = false;
        if oh != self.open_hover {
            self.open_hover = oh;
            redraw = true;
        }
        if ch != self.copy_hover {
            self.copy_hover = ch;
            redraw = true;
        }
        let icon = if oh || ch { CursorIcon::Pointer } else { CursorIcon::Default };
        self.window.set_cursor(icon);
        redraw
    }

    pub fn on_click(&mut self) -> bool {
        let (x, y) = self.cursor;
        let mut redraw = false;
        if let Some(r) = self.copy_rect {
            if r.contains(x, y) {
                if !self.content.raw.is_empty() {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(&self.content.raw);
                        self.copied = true;
                        redraw = true;
                    }
                }
            }
        }
        if let Some(r) = self.open_rect {
            if r.contains(x, y) {
                if let Some(url) = &self.content.url {
                    let _ = open::that(url);
                }
            }
        }
        redraw
    }
}

/// 纯绘制函数（不依赖真实窗口，可离屏自检）
#[allow(clippy::too_many_arguments)]
pub fn render_card(
    fonts: &Fonts,
    content: &Content,
    error: bool,
    lines: &[String],
    s: f32,
    w: u32,
    h: u32,
    copied: bool,
    open_hover: bool,
    copy_hover: bool,
) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    let mac = crate::mainwin::MainWin::mac();
    // 卡片外边距：Windows 4px（留阴影），macOS 0（铺满窗口避免黑边）
    let m = if mac { 0.0 } else { 4.0 * s };
    // 内容偏移：卡片原点从 (4,4) 变为 (m,m)
    let d = m - 4.0 * s;

    // 阴影（仅 Windows）+ 卡片 + 描边
    if !mac {
        ui::fill_round(&mut pm, 6.0 * s, 10.0 * s, 408.0 * s, h as f32 - 14.0 * s, 14.0 * s,
            Color::from_rgba8(0, 0, 0, 40));
    }
    // macOS 窗口不透明，圆角四角会露出黑色背景，故用直角
    let radius = if mac { 0.0 } else { 14.0 * s };
    ui::fill_round(&mut pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius,
        Color::from_rgba8(255, 255, 255, 255));
    ui::stroke_round(&mut pm, m, m, w as f32 - 2.0 * m, h as f32 - 2.0 * m, radius, 1.0,
        Color::from_rgba8(214, 219, 226, 255));

    // 分类圆形图标
    let (r0, g0, b0) = if error { (229, 72, 77) } else { content.kind.color() };
    let icx = 38.0 * s + d;
    let icy = 36.0 * s + d;
    ui::fill_circle(&mut pm, icx, icy, 18.0 * s,
        Color::from_rgba8(r0, g0, b0, 255));
    let letter = if error { "!" } else { content.kind.letter() };
    let lpx = (15.0 * s).max(15.0);
    fonts.draw_centered(&mut pm, letter, icx,
        icy - fonts.height(lpx) / 2.0, lpx, Color::WHITE);

    // 标题
    let title = if error { "识别失败" } else { content.kind.title() };
    fonts.draw(&mut pm, title, 66.0 * s + d, 24.0 * s + d, 13.5 * s, Color::from_rgba8(107, 114, 128, 255));

    // 内容行
    let body = if error {
        Color::from_rgba8(163, 45, 45, 255)
    } else {
        Color::from_rgba8(31, 41, 55, 255)
    };
    let fpx = 14.0 * s;
    let mut y = 64.0 * s + d;
    for line in lines {
        fonts.draw(&mut pm, line, 20.0 * s + d, y, fpx, body);
        y += 22.0 * s;
        if y > h as f32 {
            break;
        }
    }

    // 按钮（位置与 ResultWin::new 保持一致）
    if !error {
        let ph = h as f32;
        let by = ph - 44.0 * s;
        let copy_l = ((420.0 - 20.0 - 70.0) * s) as i32;
        let copy_r = ((420.0 - 20.0) * s) as i32;
        if content.kind != Kind::Permission {
            let cr = IRect {
                l: copy_l,
                t: by as i32,
                r: copy_r,
                b: (by + 34.0 * s) as i32,
            };
            ui::draw_button(&mut pm, fonts, cr, if copied { "已复制" } else { "复制" }, copy_hover, false);
        }
        if content.url.is_some() {
            let or_ = IRect { l: copy_l - (80.0 * s) as i32, t: by as i32, r: copy_l, b: (by + 34.0 * s) as i32 };
            let label = if content.kind == Kind::Permission { "打开设置" } else { "打开" };
            ui::draw_button(&mut pm, fonts, or_, label, open_hover, true);
        }
    }

    pm
}
