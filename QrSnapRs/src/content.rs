//! 二维码内容分类解析（移植自 ContentParser.cs）

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Url,
    Wifi,
    VCard,
    Email,
    Phone,
    Text,
    /// macOS 屏幕录制权限引导卡片（不是二维码识别结果）
    Permission,
}

impl Kind {
    pub fn title(&self) -> &'static str {
        match self {
            Kind::Url => "网址",
            Kind::Wifi => "Wi-Fi",
            Kind::VCard => "联系人",
            Kind::Email => "邮箱",
            Kind::Phone => "电话",
            Kind::Text => "文本",
            Kind::Permission => "需要屏幕录制权限",
        }
    }

    pub fn letter(&self) -> &'static str {
        match self {
            Kind::Url => "L",
            Kind::Wifi => "W",
            Kind::VCard => "C",
            Kind::Email => "@",
            Kind::Phone => "T",
            Kind::Text => "T",
            Kind::Permission => "!",
        }
    }

    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            Kind::Url => (46, 124, 246),
            Kind::Wifi => (0, 150, 136),
            Kind::VCard => (124, 92, 230),
            Kind::Email => (240, 145, 46),
            Kind::Phone => (56, 158, 13),
            Kind::Text => (107, 114, 128),
            Kind::Permission => (240, 145, 46),
        }
    }
}

pub struct Content {
    pub raw: String,
    pub kind: Kind,
    pub lines: Vec<String>,
    pub url: Option<String>,
}

pub fn error_content() -> Content {
    Content {
        raw: String::new(),
        kind: Kind::Text,
        lines: vec!["未能识别出二维码".to_string(), "请调整框选范围后重试".to_string()],
        url: None,
    }
}

/// macOS 屏幕录制权限引导卡片：点「打开设置」直达系统设置。
pub fn permission_content() -> Content {
    let mut lines = vec![
        "未获得屏幕录制权限，无法截取屏幕。".to_string(),
        "1. 点「打开设置」→ 隐私与安全性 → 屏幕录制。".to_string(),
        "2. 勾选 QrSnap；若从终端/IDE 启动，请勾选该终端/IDE。".to_string(),
    ];
    if let Some(hint) = crate::macos_permission::launch_hint() {
        lines.push(hint);
    }
    lines.push("3. 授权后请完全退出 QrSnap 再重新打开。".to_string());
    lines.push("4. 若列表中已授权仍失败，删除 QrSnap 条目后重新添加。".to_string());
    Content {
        raw: String::new(),
        kind: Kind::Permission,
        lines,
        url: Some(crate::macos_permission::SETTINGS_URL.to_string()),
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\\\", "\u{1}")
        .replace("\\;", ";")
        .replace("\\,", ",")
        .replace("\\:", ":")
        .replace('\u{1}', "\\")
}

fn wifi_field(t: &str, key: &str) -> Option<String> {
    for seg in t.split(';') {
        if seg.len() > key.len() && seg[..key.len()].eq_ignore_ascii_case(key) {
            return Some(unescape(&seg[key.len()..]));
        }
    }
    None
}

pub fn parse(raw: &str) -> Content {
    let t = raw.trim();
    let lower = t.to_lowercase();

    // Wi-Fi: WIFI:T:WPA;S:ssid;P:pass;H:false;;
    if lower.starts_with("wifi:") {
        let ssid = wifi_field(&lower, "s:").unwrap_or_default();
        let pass = wifi_field(&lower, "p:").unwrap_or_default();
        let mut lines = vec![format!("SSID: {ssid}")];
        if !pass.is_empty() {
            lines.push(format!("密码: {pass}"));
        }
        return Content { raw: t.to_string(), kind: Kind::Wifi, lines, url: None };
    }

    // vCard 联系人
    if lower.starts_with("begin:vcard") {
        let mut lines: Vec<String> = Vec::new();
        for l in t.lines() {
            let ll = l.to_lowercase();
            if ll.starts_with("fn:") {
                lines.push(format!("姓名: {}", &l[3..]));
            } else if ll.starts_with("tel:") && !ll.starts_with("tel;") {
                lines.push(format!("电话: {}", &l[4..]));
            } else if ll.starts_with("email:") {
                lines.push(format!("邮箱: {}", &l[6..]));
            } else if ll.starts_with("org:") {
                lines.push(format!("单位: {}", &l[4..]));
            } else if ll.starts_with("adr:") {
                lines.push(format!("地址: {}", &l[4..]));
            } else if ll.starts_with("title:") {
                lines.push(format!("职位: {}", &l[6..]));
            }
        }
        if lines.is_empty() {
            lines.push("（名片）".to_string());
        }
        return Content { raw: t.to_string(), kind: Kind::VCard, lines, url: None };
    }

    // mailto: 邮箱
    if lower.starts_with("mailto:") {
        let addr = t[7..].split('?').next().unwrap_or("").to_string();
        return Content {
            raw: t.to_string(),
            kind: Kind::Email,
            lines: vec![addr],
            url: None,
        };
    }

    // tel: 电话
    if lower.starts_with("tel:") {
        return Content { raw: t.to_string(), kind: Kind::Phone, lines: vec![t[4..].to_string()], url: None };
    }

    // 网址
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.") {
        return Content { raw: t.to_string(), kind: Kind::Url, lines: vec![t.to_string()], url: Some(t.to_string()) };
    }

    // 纯邮箱地址
    let at = t.matches('@').count();
    if at == 1 && !t.contains(' ') && !t.contains('/') {
        let (local, domain) = t.split_once('@').unwrap();
        if !local.is_empty() && domain.contains('.') {
            return Content { raw: t.to_string(), kind: Kind::Email, lines: vec![t.to_string()], url: None };
        }
    }

    Content { raw: t.to_string(), kind: Kind::Text, lines: vec![t.to_string()], url: None }
}
