//! QrSnap — Rust 版入口：事件循环、托盘、热键、窗口编排
#![windows_subsystem = "windows"]

use qrsnap_rs::{content, mainwin, overlay, qrdecode, resultwin, tray, ui};

use softbuffer::Context as SoftContext;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle};
use winit::window::{CursorIcon, WindowId};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use global_hotkey::hotkey::{Code as HotKeyCode, HotKey, Modifiers};
use tray_icon::TrayIcon;

/// 文件日志（调试用）
pub fn trace(msg: &str) {
    use std::io::Write;
    let path = "C:\\Users\\capad\\WorkBuddy\\2026-11-01-16-13-12\\QrSnapRs\\trace.log";
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{}] {}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0), msg);
    }
}

/// softbuffer 需要 D: HasDisplayHandle；用裸句柄包装
struct RawDisplay(RawDisplayHandle);

impl HasDisplayHandle for RawDisplay {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        // SAFETY: 句柄来自事件循环，进程存活期间有效
        Ok(unsafe { DisplayHandle::borrow_raw(self.0) })
    }
}

struct App {
    sb: Option<SoftContext<RawDisplay>>,
    fonts: ui::Fonts,
    hotkey: Option<GlobalHotKeyManager>,
    tray: Option<TrayIcon>,
    main: Option<mainwin::MainWin>,
    overlay: Option<overlay::Overlay>,
    result: Option<resultwin::ResultWin>,
}

impl App {
    fn init(&mut self, el: &ActiveEventLoop) {
        let icon_dyn =
            image::load_from_memory(include_bytes!("../assets/qrsnap.ico")).expect("图标解析失败");
        let rgba = icon_dyn.to_rgba8();
        let (iw, ih) = rgba.dimensions();
        let raw = rgba.into_raw();
        let wicon = winit::window::Icon::from_rgba(raw.clone(), iw, ih).ok();
        let ticon = tray_icon::Icon::from_rgba(raw, iw, ih).expect("托盘图标失败");

        match tray::create(ticon) {
            Ok(t) => self.tray = Some(t),
            Err(e) => eprintln!("托盘创建失败: {e}"),
        }

        match GlobalHotKeyManager::new() {
            Ok(hk) => {
                match hk.register(HotKey::new(Some(Modifiers::ALT), HotKeyCode::KeyQ)) {
                    Ok(_) => trace("hotkey Alt+Q registered"),
                    Err(e) => {
                        trace(&format!("hotkey register failed: {e}"));
                        eprintln!("热键 Alt+Q 注册失败: {e}");
                    }
                }
                self.hotkey = Some(hk);
            }
            Err(e) => eprintln!("热键管理器创建失败: {e}"),
        }

        match mainwin::MainWin::new(el, wicon) {
            Ok(m) => {
                trace("main window created");
                self.main = Some(m);
            }
            Err(e) => eprintln!("主窗口创建失败: {e}"),
        }
        trace("init done");
    }

    fn show_main(&mut self) {
        if let Some(m) = &self.main {
            m.window.set_visible(true);
            m.window.focus_window();
            m.window.request_redraw();
        }
    }

    fn start_capture(&mut self, el: &ActiveEventLoop) {
        if self.overlay.is_some() {
            return;
        }
        trace("start_capture: begin");
        let (base, minx, miny) = match overlay::capture_desktop() {
            Ok(v) => v,
            Err(e) => {
                trace(&format!("capture failed: {e}"));
                eprintln!("截屏失败: {e}");
                return;
            }
        };
        trace(&format!("captured {}x{} at ({minx},{miny})", base.width(), base.height()));
        match overlay::Overlay::new(el, base, minx, miny) {
            Ok(o) => {
                trace("overlay created");
                self.overlay = Some(o);
            }
            Err(e) => {
                trace(&format!("overlay create failed: {e}"));
                eprintln!("覆盖层创建失败: {e}");
            }
        }
    }

    fn cancel_overlay(&mut self) {
        self.overlay.take();
    }

    fn confirm_capture(&mut self, el: &ActiveEventLoop) {
        let Some(o) = self.overlay.take() else { return };
        let Some(sel) = o.sel.filter(|s| s.w() >= 20 && s.h() >= 20) else {
            return;
        };
        let (rgba, w, h) = o.crop_sel(sel);
        match qrdecode::decode(&rgba, w, h) {
            Some(t) => {
                let c = content::parse(&t);
                self.show_result(el, c, false);
            }
            None => self.show_result(el, content::error_content(), true),
        }
    }

    fn show_result(&mut self, el: &ActiveEventLoop, c: content::Content, error: bool) {
        self.result.take();
        match resultwin::ResultWin::new(el, c, error, &self.fonts) {
            Ok(r) => self.result = Some(r),
            Err(e) => eprintln!("结果窗创建失败: {e}"),
        }
    }

    fn main_event(&mut self, _el: &ActiveEventLoop, event: WindowEvent) {
        let (sb, fonts) = (&self.sb, &self.fonts);
        if let Some(m) = self.main.as_mut() {
            match event {
                WindowEvent::RedrawRequested => {
                    let pm = m.render(fonts);
                    ui::present(sb.as_ref().unwrap(), &m.window, &pm);
                }
                WindowEvent::CursorMoved { position, .. } => {
                    m.cursor = (position.x as i32, position.y as i32);
                    let hover = m.close_hover();
                    m.window.set_cursor(if hover { CursorIcon::Pointer } else { CursorIcon::Default });
                    m.window.request_redraw();
                }
                WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                    if m.close_hover() {
                        m.window.set_visible(false);
                    } else {
                        let _ = m.window.drag_window();
                    }
                }
                WindowEvent::CloseRequested => {
                    m.window.set_visible(false);
                }
                _ => {}
            }
        }
    }

    fn overlay_event(&mut self, el: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested => {
                let (sb, fonts) = (&self.sb, &self.fonts);
                if let Some(o) = self.overlay.as_mut() {
                    let pm = o.render(fonts);
                    if let Some(w) = &o.window { ui::present(sb.as_ref().unwrap(), w, &pm); }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(o) = self.overlay.as_mut() {
                    o.cursor = (position.x as i32, position.y as i32);
                    if o.on_move() {
                        if let Some(w) = &o.window { w.request_redraw(); }
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if let Some(o) = self.overlay.as_mut() {
                    o.btn_hover = false;
                    o.hover_handle = None;
                    if let Some(w) = &o.window { w.request_redraw(); }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let action = self
                    .overlay
                    .as_mut()
                    .map_or(overlay::Action::None, |o| o.on_press(state, button));
                self.handle_overlay_action(el, action);
            }
            WindowEvent::KeyboardInput { event: ke, .. } => {
                if ke.state == ElementState::Pressed {
                    let action = match ke.logical_key {
                        Key::Named(NamedKey::Enter) => overlay::Action::Confirm,
                        Key::Named(NamedKey::Escape) => overlay::Action::Cancel,
                        _ => overlay::Action::None,
                    };
                    self.handle_overlay_action(el, action);
                }
            }
            WindowEvent::Focused(false) => self.cancel_overlay(),
            WindowEvent::CloseRequested => self.cancel_overlay(),
            _ => {}
        }
    }

    fn handle_overlay_action(&mut self, el: &ActiveEventLoop, action: overlay::Action) {
        match action {
            overlay::Action::Confirm => self.confirm_capture(el),
            overlay::Action::Cancel => self.cancel_overlay(),
            overlay::Action::None => {
                if let Some(o) = self.overlay.as_ref() {
                    if let Some(w) = &o.window { w.request_redraw(); }
                }
            }
        }
    }

    fn result_event(&mut self, _el: &ActiveEventLoop, event: WindowEvent) {
        if let Some(r) = self.result.as_mut() {
            match event {
                WindowEvent::RedrawRequested => {
                    let sb = self.sb.as_ref().unwrap();
                    let pm = r.render(&self.fonts);
                    ui::present(sb, &r.window, &pm);
                }
                WindowEvent::CursorMoved { position, .. } => {
                    r.cursor = (position.x as i32, position.y as i32);
                    if r.on_move() {
                        r.window.request_redraw();
                    }
                }
                WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                    if r.on_click() {
                        r.window.request_redraw();
                    }
                }
                WindowEvent::Focused(false) => {
                    self.result.take();
                }
                WindowEvent::CloseRequested => {
                    self.result.take();
                }
                _ => {}
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.sb.is_none() {
            let display = el
                .display_handle()
                .expect("display handle")
                .as_raw();
            self.sb = Some(SoftContext::new(RawDisplay(display)).expect("softbuffer context"));
        }
        if self.main.is_none() {
            self.init(el);
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            trace(&format!("hotkey event: {ev:?}"));
            if ev.state == HotKeyState::Pressed {
                self.start_capture(el);
            }
        }
        while let Ok(ev) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            match ev.id().as_ref() {
                "capture" => self.start_capture(el),
                "open" => self.show_main(),
                "quit" => el.exit(),
                _ => {}
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let is_main = self.main.as_ref().map_or(false, |w| w.window.id() == id);
        let is_overlay = self.overlay.as_ref().map_or(false, |w| w.window.as_ref().map_or(false, |win| win.id() == id));
        let is_result = self.result.as_ref().map_or(false, |w| w.window.id() == id);
        if is_main {
            self.main_event(el, event);
        } else if is_overlay {
            self.overlay_event(el, event);
        } else if is_result {
            self.result_event(el, event);
        }
    }
}

fn main() {
    let event_loop = EventLoop::builder().build().expect("事件循环创建失败");
    let mut app = App {
        sb: None,
        fonts: ui::Fonts::load(),
        hotkey: None,
        tray: None,
        main: None,
        overlay: None,
        result: None,
    };
    event_loop.run_app(&mut app).expect("应用运行失败");
}
