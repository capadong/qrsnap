//! 打印每个字符的度量值，诊断基线问题
use qrsnap_rs::ui::Fonts;

#[test]
fn print_metrics() {
    let fonts = Fonts::load();
    let px = 14.0;
    for ch in "https://pan.baidu.com/s/1y2AJ".chars() {
        let m = fonts.font.metrics(ch, px);
        println!("{:?} xmin={} ymin={} w={} h={} adv={:.2}",
            ch, m.xmin, m.ymin, m.width, m.height, m.advance_width);
    }
    let hlm = fonts.font.horizontal_line_metrics(px);
    println!("line metrics: {:?}", hlm);
}
