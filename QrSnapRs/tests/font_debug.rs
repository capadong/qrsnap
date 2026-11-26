//! 文字绘制隔离测试
use tiny_skia::{Color, Pixmap};
use qrsnap_rs::ui::{self, Fonts};

#[test]
fn draw_text_visual() {
    let fonts = Fonts::load();
    let mut pm = Pixmap::new(300, 120).unwrap();
    ui::fill_rect(&mut pm, 0.0, 0.0, 300.0, 120.0, Color::from_rgba8(24, 26, 34, 255));
    // 模拟胶囊上的文字（与 overlay 相同参数）
    fonts.draw(&mut pm, "双击 / 回车识别", 10.0, 10.0, 18.0, Color::from_rgba8(235, 238, 245, 255));
    fonts.draw(&mut pm, "380 × 380", 10.0, 60.0, 18.0, Color::WHITE);
    let w = fonts.width("双击 / 回车识别", 18.0);
    println!("hint width @18px = {w}");
    pm.save_png("C:/Users/capad/WorkBuddy/2026-11-01-16-13-12/screenshots/rs-text-test.png").unwrap();
}
