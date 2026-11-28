//! 简单 UI 工具：字体渲染、圆角矩形、按钮、像素输出
use fontdue::{Font, FontSettings};
use softbuffer::{Context as SoftContext, Surface};
use std::num::NonZeroU32;
use tiny_skia::{
    Color, ColorU8, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Shader,
    Stroke, Transform,
};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};

/// 整数矩形（物理像素）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IRect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl IRect {
    pub fn w(&self) -> i32 {
        self.r - self.l
    }
    pub fn h(&self) -> i32 {
        self.b - self.t
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.l && x <= self.r && y >= self.t && y <= self.b
    }
    pub fn translate(&self, dx: i32, dy: i32) -> IRect {
        IRect { l: self.l + dx, t: self.t + dy, r: self.r + dx, b: self.b + dy }
    }
}

/// 系统字体（运行时加载，不打包字体文件）
pub struct Fonts {
    pub font: Font,
}

impl Fonts {
    pub fn load() -> Fonts {
        let candidates: &[(&str, u32)] = if cfg!(target_os = "macos") {
            // macOS：苹方（含多字重）→ 华文黑体 → Arial Unicode
            &[
                ("/System/Library/Fonts/PingFang.ttc", 0),
                ("/System/Library/Fonts/STHeiti Light.ttc", 0),
                ("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0),
            ]
        } else if cfg!(target_os = "linux") {
            &[
                ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
                ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
            ]
        } else {
            &[
                ("C:\\Windows\\Fonts\\msyh.ttc", 0),
                ("C:\\Windows\\Fonts\\simhei.ttf", 0),
                ("C:\\Windows\\Fonts\\segoeui.ttf", 0),
            ]
        };
        for &(path, idx) in candidates {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(f) = Font::from_bytes(
                    bytes,
                    FontSettings {
                        collection_index: idx,
                        scale: 40.0,
                        load_substitutions: true,
                    },
                ) {
                    return Fonts { font: f };
                }
            }
        }
        panic!("未找到系统中文字体 (PingFang.ttc / msyh.ttc / NotoSansCJK)");
    }

    pub fn width(&self, text: &str, px: f32) -> f32 {
        text.chars().map(|c| self.font.metrics(c, px).advance_width).sum()
    }

    pub fn height(&self, px: f32) -> f32 {
        px * 1.25
    }

    /// 顶部对齐绘制（y_top 为文字顶部）
    pub fn draw(&self, pm: &mut Pixmap, text: &str, x: f32, y_top: f32, px: f32, color: Color) {
        // 注意：tiny-skia 的 Color 访问器返回 0..1 浮点
        let (pr, pg, pb) =
            (color.red() * 255.0, color.green() * 255.0, color.blue() * 255.0);
        let pa = color.alpha();
        let pmw = pm.width() as i32;
        let pmh = pm.height() as i32;
        // 所有字符共享同一条基线：y_top 对齐到字体 ascent 顶部
        let ascent = self
            .font
            .horizontal_line_metrics(px)
            .map(|m| m.ascent)
            .unwrap_or(px * 0.9);
        let baseline = y_top + ascent;
        let mut pen = x;
        for ch in text.chars() {
            let (m, bitmap) = self.font.rasterize(ch, px);
            // fontdue 的 ymin 是位图底边相对基线的偏移（数学坐标向上为正），
            // 位图第 0 行对应字形顶部：gy0 = baseline - ymin - height
            let gx0 = pen as i32 + m.xmin as i32;
            let gy0 = baseline as i32 - m.ymin - m.height as i32;
            for gy in 0..m.height {
                let yy = gy0 + gy as i32;
                if yy < 0 || yy >= pmh {
                    continue;
                }
                for gx in 0..m.width {
                    let a = (bitmap[gy * m.width + gx] as f32 / 255.0) * pa;
                    if a <= 0.0 {
                        continue;
                    }
                    let xx = gx0 + gx as i32;
                    if xx < 0 || xx >= pmw {
                        continue;
                    }
                    let idx = (yy * pmw + xx) as usize;
                    let dst = pm.pixels()[idx].demultiply();
                    let inv = 1.0 - a;
                    let nr = (pr * a + dst.red() as f32 * inv) as u8;
                    let ng = (pg * a + dst.green() as f32 * inv) as u8;
                    let nb = (pb * a + dst.blue() as f32 * inv) as u8;
                    pm.pixels_mut()[idx] =
                        ColorU8::from_rgba(nr, ng, nb, 255).premultiply();
                }
            }
            pen += m.advance_width;
        }
    }

    /// 水平居中（cx 为中心 x）
    pub fn draw_centered(
        &self,
        pm: &mut Pixmap,
        text: &str,
        cx: f32,
        y_top: f32,
        px: f32,
        color: Color,
    ) {
        let w = self.width(text, px);
        self.draw(pm, text, cx - w / 2.0, y_top, px, color);
    }

    /// 在矩形内水平+垂直居中绘制
    pub fn draw_in_rect(
        &self,
        pm: &mut Pixmap,
        text: &str,
        rect: IRect,
        px: f32,
        color: Color,
    ) {
        let h = self.height(px);
        let y = rect.t as f32 + (rect.h() as f32 - h) / 2.0;
        self.draw_centered(pm, text, (rect.l + rect.r) as f32 / 2.0, y, px, color);
    }

    /// 文字折行（优先在空格断行，否则按字符）
    pub fn wrap(&self, text: &str, max_w: f32, px: f32) -> Vec<String> {
        let mut lines = Vec::new();
        for raw in text.split('\n') {
            let mut cur = String::new();
            let mut cur_w = 0.0f32;
            let mut last_space: Option<usize> = None;
            for ch in raw.chars() {
                let w = self.font.metrics(ch, px).advance_width;
                if cur_w + w > max_w && !cur.is_empty() {
                    if let Some(bi) = last_space {
                        lines.push(cur[..bi].to_string());
                        let rest = cur[bi..].trim_start().to_string();
                        cur_w = self.width(&rest, px);
                        last_space = None;
                        cur = rest;
                    } else {
                        lines.push(std::mem::take(&mut cur));
                        cur_w = 0.0;
                    }
                }
                if ch == ' ' {
                    last_space = Some(cur.len());
                }
                cur.push(ch);
                cur_w += w;
            }
            lines.push(cur);
        }
        lines
    }
}

fn paint_of(color: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.shader = Shader::SolidColor(color);
    p.anti_alias = true;
    p
}

pub fn round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish().unwrap()
}

pub fn fill_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pm.fill_rect(r, &paint_of(color), Transform::identity(), None);
    }
}

pub fn fill_round(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    pm.fill_path(&round_path(x, y, w, h, r), &paint_of(color), FillRule::Winding, Transform::identity(), None);
}

pub fn stroke_round(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    width: f32,
    color: Color,
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let st = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    pm.stroke_path(&round_path(x, y, w, h, r), &paint_of(color), &st, Transform::identity(), None);
}

pub fn stroke_line(pm: &mut Pixmap, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    if let Some(p) = pb.finish() {
        let st =
            Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &paint_of(color), &st, Transform::identity(), None);
    }
}

pub fn fill_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.push_circle(cx, cy, r);
    if let Some(p) = pb.finish() {
        pm.fill_path(&p, &paint_of(color), FillRule::Winding, Transform::identity(), None);
    }
}

/// 圆角按钮
pub fn draw_button(pm: &mut Pixmap, fonts: &Fonts, rect: IRect, text: &str, hover: bool, primary: bool) {
    let s = rect.h() as f32 / 34.0; // 相对缩放
    let color = if primary {
        if hover { Color::from_rgba8(90, 152, 250, 255) } else { Color::from_rgba8(46, 124, 246, 255) }
    } else {
        if hover { Color::from_rgba8(233, 236, 241, 255) } else { Color::from_rgba8(243, 244, 246, 255) }
    };
    fill_round(pm, rect.l as f32, rect.t as f32, rect.w() as f32, rect.h() as f32, 17.0 * s, color);
    if !primary {
        stroke_round(pm, rect.l as f32, rect.t as f32, rect.w() as f32, rect.h() as f32, 17.0 * s, 1.0, Color::from_rgba8(222, 226, 232, 255));
    }
    let text_c = if primary { Color::WHITE } else { Color::from_rgba8(55, 65, 81, 255) };
    fonts.draw_in_rect(pm, text, rect, 13.5 * s, text_c);
}

/// 把 tiny-skia 画布输出到窗口
pub fn present<D: HasDisplayHandle, W: HasWindowHandle>(
    ctx: &SoftContext<D>,
    window: W,
    pm: &Pixmap,
) {
    let w = pm.width();
    let h = pm.height();
    if w == 0 || h == 0 {
        return;
    }
    let Ok(mut surface) = Surface::new(ctx, window) else {
        return;
    };
    let Ok(()) = surface.resize(
        NonZeroU32::new(w).unwrap(),
        NonZeroU32::new(h).unwrap(),
    ) else {
        return;
    };
    let mut buf = match surface.buffer_mut() {
        Ok(b) => b,
        Err(_) => return,
    };
    for (i, p) in pm.pixels().iter().enumerate() {
        let c = p.demultiply();
        buf[i] = ((c.alpha() as u32) << 24)
            | ((c.red() as u32) << 16)
            | ((c.green() as u32) << 8)
            | (c.blue() as u32);
    }
    buf.present().ok();
}
