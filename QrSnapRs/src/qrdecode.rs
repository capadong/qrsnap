//! 二维码解码（rqrr + 2x/3x 放大重试）
use image::{GrayImage, Luma};

fn decode_gray(gray: GrayImage) -> Option<String> {
    let mut prep = rqrr::PreparedImage::prepare(gray);
    for grid in prep.detect_grids() {
        if let Ok((_, s)) = grid.decode() {
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn to_gray(rgba: &[u8], w: u32, h: u32) -> GrayImage {
    let n = (w * h) as usize;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let r = rgba[i * 4] as u32;
        let g = rgba[i * 4 + 1] as u32;
        let b = rgba[i * 4 + 2] as u32;
        v.push(((r * 299 + g * 587 + b * 114) / 1000) as u8);
    }
    GrayImage::from_raw(w, h, v).unwrap()
}

fn resize_nearest(gray: &GrayImage, w: u32, h: u32, s: u32) -> GrayImage {
    let nw = w * s;
    let nh = h * s;
    if nw > 5000 || nh > 5000 {
        return gray.clone();
    }
    let mut v = Vec::with_capacity((nw * nh) as usize);
    for y in 0..nh {
        let sy = y / s;
        for x in 0..nw {
            let sx = x / s;
            v.push(gray.get_pixel(sx, sy).0[0]);
        }
    }
    GrayImage::from_raw(nw, nh, v).unwrap()
}

/// rgba: BGRA 不需要——按 RGBA 顺序解码选区
pub fn decode(rgba: &[u8], w: u32, h: u32) -> Option<String> {
    if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize {
        return None;
    }
    let base = to_gray(rgba, w, h);
    for s in [1u32, 2, 3] {
        let g = if s == 1 { base.clone() } else { resize_nearest(&base, w, h, s) };
        if let Some(t) = decode_gray(g) {
            return Some(t);
        }
    }
    None
}

// 避免未使用导入警告
#[allow(unused)]
fn _t(_: Luma<u8>) {}
