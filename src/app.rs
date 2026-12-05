//! Player state and actions. Drawing lives in view.rs.

use crate::controls::*;
use crate::engine::Engine;
use eframe::egui::{self, Context, Key, TextureHandle, TextureOptions};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub volume: i32,
    pub muted: bool,
    pub looping: bool,
    pub recent: Vec<String>,
    pub resume: Vec<(String, f64)>,
    pub favorites: Vec<(String, f64)>,
    pub owner: String,
    /// View → On Top (original "On &Top / &Always").
    pub on_top: bool,
    /// After playback: play the next file in the folder (one of the original's "After Playback" choices).
    pub play_next: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: DEFAULT_VOLUME,
            muted: false,
            looping: false,
            recent: vec![],
            resume: vec![],
            favorites: vec![],
            owner: String::new(),
            on_top: false,
            play_next: false,
        }
    }
}

pub struct ScreenshotJob {
    pub path: PathBuf,
    pub requested: bool,
    pub done: Arc<AtomicBool>,
}

pub struct PlayerApp {
    pub engine: Option<Engine>,
    pub engine_error: Option<String>,
    pub settings: Settings,
    pub current: Option<PathBuf>,
    pub texture: Option<TextureHandle>,
    pub video_size: [usize; 2],
    /// Size of the video area last frame (points), to work out the bars around it.
    pub video_area: egui::Vec2,
    /// A newly opened video still needs the window sized to it.
    pub fit_pending: bool,
    pub rate: f64,
    /// Message, when it appeared, how long it stays (seconds).
    pub osd: Option<(String, f64, f64)>,
    pub pending_resume: Option<f64>,
    pub last_activity: f64,
    pub fullscreen: bool,
    pub show_about: bool,
    pub show_keys: bool,
    pub seek_drag: Option<f64>,
    pub screenshot: Option<ScreenshotJob>,
    pub frames: u32,
    /// A-B repeat marks in seconds (original "A-B (Mark A / Mark B / Reset)").
    pub ab: (Option<f64>, Option<f64>),
    /// The end of the current file was already handled (play-next fires once).
    pub end_handled: bool,
}

impl PlayerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>, screenshot: Option<PathBuf>) -> Self {
        crate::view::apply_theme(&cc.egui_ctx);
        let settings = match (&screenshot, cc.storage) {
            (None, Some(s)) => eframe::get_value(s, eframe::APP_KEY).unwrap_or_default(),
            _ => Settings::default(),
        };
        let (engine, engine_error) = match Engine::new() {
            Ok(e) => (Some(e), None),
            Err(e) => (None, Some(format!("Video playback is unavailable on this PC ({e})."))),
        };
        let mut app = Self {
            engine,
            engine_error,
            settings,
            current: None,
            texture: None,
            video_size: [0, 0],
            video_area: egui::Vec2::ZERO,
            fit_pending: false,
            rate: 1.0,
            osd: None,
            pending_resume: None,
            last_activity: 0.0,
            fullscreen: false,
            show_about: false,
            show_keys: false,
            seek_drag: None,
            screenshot: screenshot.map(|path| ScreenshotJob { path, requested: false, done: Arc::new(AtomicBool::new(false)) }),
            frames: 0,
            ab: (None, None),
            end_handled: false,
        };
        app.apply_audio();
        if app.settings.on_top && app.screenshot.is_none() {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        }
        if let Some(f) = file {
            app.open(&cc.egui_ctx, &f);
        }
        app
    }

    fn apply_audio(&self) {
        if let Some(e) = &self.engine {
            e.set_volume(self.settings.volume as f64 / 100.0);
            e.set_muted(self.settings.muted);
            e.set_loop(self.settings.looping);
        }
    }

    pub fn show_osd(&mut self, ctx: &Context, text: impl Into<String>) {
        self.osd = Some((text.into(), ctx.input(|i| i.time), OSD_SECS));
    }

    pub fn loaded(&self) -> bool {
        self.current.is_some() && self.engine.as_ref().is_some_and(|e| e.is_ready())
    }

    pub fn open(&mut self, ctx: &Context, path: &Path) {
        self.remember_position();
        let Some(engine) = self.engine.as_mut() else { return };
        let path_str = path.to_string_lossy().to_string();
        if let Err(e) = engine.open(&path_str, true) {
            self.show_osd(ctx, format!("Can't open file: {e}"));
            return;
        }
        if !engine.set_rate(self.rate) {
            self.rate = 1.0;
        }
        self.current = Some(path.to_path_buf());
        self.texture = None;
        self.video_size = [0, 0];
        self.fit_pending = true;
        self.ab = (None, None);
        self.end_handled = false;
        self.pending_resume = self.settings.resume.iter().find(|(p, _)| *p == path_str).map(|(_, t)| *t);
        self.settings.recent.retain(|p| *p != path_str);
        self.settings.recent.insert(0, path_str);
        self.settings.recent.truncate(RECENT_MAX);
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!("{name} — Shasha")));
        self.show_osd(ctx, name);
    }

    /// Saves where the current file was left, so reopening it resumes there.
    fn remember_position(&mut self) {
        let (Some(path), Some(e)) = (&self.current, &self.engine) else { return };
        let key = path.to_string_lossy().to_string();
        self.settings.resume.retain(|(p, _)| *p != key);
        let (pos, dur) = (e.position(), e.duration());
        if pos > 5.0 && dur - pos > 5.0 && !e.is_ended() {
            self.settings.resume.insert(0, (key, pos));
            self.settings.resume.truncate(RESUME_MAX);
        }
    }

    pub fn open_dialog(&mut self, ctx: &Context) {
        let exts: Vec<&str> = MEDIA_EXTENSIONS.to_vec();
        if let Some(p) = rfd::FileDialog::new().add_filter("Media files", &exts).add_filter("All files", &["*"]).pick_file() {
            self.open(ctx, &p);
        }
    }

    pub fn toggle_play(&mut self, ctx: &Context) {
        let Some(e) = &self.engine else { return };
        if self.current.is_none() {
            return self.open_dialog(ctx);
        }
        if e.is_paused() || e.is_ended() {
            e.play();
            self.show_osd(ctx, "Play");
        } else {
            e.pause();
            self.show_osd(ctx, "Pause");
        }
    }

    pub fn stop(&mut self, ctx: &Context) {
        if let Some(e) = &self.engine {
            e.pause();
            e.seek(0.0, true);
            self.show_osd(ctx, "Stop");
        }
    }

    pub fn jump(&mut self, ctx: &Context, secs: f64) {
        if !self.loaded() { return; }
        let e = self.engine.as_ref().unwrap();
        e.seek(e.position() + secs, false);
        self.show_osd(ctx, format!("{}{}s", if secs >= 0.0 { "+" } else { "−" }, secs.abs()));
    }

    pub fn frame_step(&mut self, ctx: &Context, forward: bool) {
        if !self.loaded() { return; }
        self.engine.as_ref().unwrap().frame_step(forward);
        self.show_osd(ctx, if forward { "Next frame" } else { "Previous frame" });
    }

    pub fn set_volume(&mut self, ctx: &Context, v: i32) {
        self.settings.volume = v.clamp(0, 100);
        self.settings.muted = false;
        self.apply_audio();
        self.show_osd(ctx, format!("Volume {}%", self.settings.volume));
    }

    pub fn toggle_mute(&mut self, ctx: &Context) {
        self.settings.muted = !self.settings.muted;
        self.apply_audio();
        self.show_osd(ctx, if self.settings.muted { "Muted" } else { "Sound on" });
    }

    pub fn toggle_loop(&mut self, ctx: &Context) {
        self.settings.looping = !self.settings.looping;
        self.apply_audio();
        self.show_osd(ctx, if self.settings.looping { "Repeat on" } else { "Repeat off" });
    }

    pub fn set_rate(&mut self, ctx: &Context, r: f64) {
        let accepted = match &self.engine {
            Some(e) if self.current.is_some() => e.set_rate(r),
            _ => true, // nothing open: remembered and applied on open
        };
        if accepted {
            self.rate = r;
            self.osd = Some((format!("Speed {r:.2}×"), ctx.input(|i| i.time), SPEED_OSD_SECS));
        } else {
            self.show_osd(ctx, format!("Speed {r:.2}× isn't supported for this file"));
        }
    }

    pub fn toggle_fullscreen(&mut self, ctx: &Context) {
        self.fullscreen = !self.fullscreen;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
    }

    /// Resizes the window so the video shows at its own size (shrunk to fit the screen).
    fn fit_to_video(&self, ctx: &Context) {
        let (inner, screen, maximized, ppp) = ctx.input(|i| {
            let v = i.viewport();
            (v.inner_rect, v.monitor_size, v.maximized.unwrap_or(false), i.pixels_per_point)
        });
        let Some(inner) = inner else { return };
        if self.fullscreen || maximized {
            return;
        }
        let chrome = inner.size() - self.video_area;
        let video = [self.video_size[0] as f32 / ppp, self.video_size[1] as f32 / ppp];
        let size = fit_window(video, [chrome.x.max(0.0), chrome.y.max(0.0)], screen.map(|s| [s.x, s.y]));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(size[0], size[1])));
    }

    /// Bookmarks the current file at the current moment.
    pub fn add_favorite(&mut self, ctx: &Context) {
        let (Some(path), Some(e)) = (&self.current, &self.engine) else { return };
        let entry = (path.to_string_lossy().to_string(), e.position());
        self.settings.favorites.push(entry);
        self.show_osd(ctx, "Added to favorites");
    }

    pub fn toggle_on_top(&mut self, ctx: &Context) {
        self.settings.on_top = !self.settings.on_top;
        let level = if self.settings.on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        self.show_osd(ctx, if self.settings.on_top { "Always on top" } else { "Not on top" });
    }

    pub fn toggle_play_next(&mut self, ctx: &Context) {
        self.settings.play_next = !self.settings.play_next;
        self.show_osd(ctx, if self.settings.play_next { "After playback: next file in folder" } else { "After playback: stop" });
    }

    /// A-B repeat: `which` is 'A' or 'B'; marks at the current position. B before A is refused.
    pub fn mark_ab(&mut self, ctx: &Context, which: char) {
        if !self.loaded() { return; }
        let t = self.engine.as_ref().unwrap().position();
        let ok = match which {
            'A' => { self.ab.0 = Some(t); self.ab.1 = self.ab.1.filter(|b| *b > t); true }
            _ if self.ab.0.is_none_or(|a| t > a) => { self.ab.1 = Some(t); true }
            _ => false,
        };
        self.show_osd(ctx, if ok { format!("A-B: mark {which} at {}", format_time(t)) } else { "Mark B must come after A".into() });
    }

    pub fn reset_ab(&mut self, ctx: &Context) {
        self.ab = (None, None);
        self.show_osd(ctx, "A-B repeat off");
    }

    /// Saves the picture on screen as a PNG next to where the person chooses (original "Save Image...").
    pub fn save_image(&mut self, ctx: &Context) {
        let Some(e) = &self.engine else { return };
        let Some((size, rgba)) = e.last_frame() else {
            return self.show_osd(ctx, "No video picture to save");
        };
        let stem = self.current.as_deref().and_then(|p| p.file_stem()).map_or("frame".into(), |s| s.to_string_lossy().to_string());
        let name = format!("{stem}_{}.png", format_time(e.position()).replace(':', "."));
        let Some(path) = rfd::FileDialog::new().set_file_name(&name).add_filter("PNG image", &["png"]).save_file() else { return };
        let msg = match crate::save_rgba_png(&path, size[0], size[1], rgba) {
            Ok(()) => format!("Saved {}", path.file_name().map_or(String::new(), |n| n.to_string_lossy().to_string())),
            Err(err) => format!("Couldn't save the image: {err}"),
        };
        self.show_osd(ctx, msg);
    }

    pub fn open_favorite(&mut self, ctx: &Context, path: &str, at: f64) {
        self.open(ctx, Path::new(path));
        self.pending_resume = Some(at);
    }

    pub fn open_sibling(&mut self, ctx: &Context, forward: bool) {
        let next = self.current.as_deref().and_then(|c| sibling(c, forward));
        match next {
            Some(p) => self.open(ctx, &p),
            None => self.show_osd(ctx, if forward { "No next file in this folder" } else { "No previous file in this folder" }),
        }
    }

    fn handle_keys(&mut self, ctx: &Context) {
        if ctx.egui_wants_keyboard_input() { return; }
        let pressed: Vec<(Key, egui::Modifiers)> = ctx.input(|i| {
            i.events.iter().filter_map(|e| match e {
                egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                _ => None,
            }).collect()
        });
        for (key, m) in pressed {
            match key {
                Key::Space => self.toggle_play(ctx),
                Key::O if m.command => self.open_dialog(ctx),
                Key::ArrowRight | Key::ArrowLeft => {
                    let dist = if m.ctrl { JUMP_LARGE } else if m.shift { JUMP_SMALL } else { JUMP_MEDIUM };
                    self.jump(ctx, if key == Key::ArrowRight { dist } else { -dist });
                }
                Key::ArrowUp if m.ctrl => self.set_rate(ctx, next_speed(self.rate, true)),
                Key::ArrowDown if m.ctrl => self.set_rate(ctx, next_speed(self.rate, false)),
                Key::ArrowUp => self.set_volume(ctx, step_volume(self.settings.volume, true)),
                Key::ArrowDown => self.set_volume(ctx, step_volume(self.settings.volume, false)),
                Key::CloseBracket => self.set_rate(ctx, next_speed(self.rate, true)),
                Key::OpenBracket => self.set_rate(ctx, next_speed(self.rate, false)),
                Key::Backspace => self.set_rate(ctx, 1.0),
                Key::Period => self.frame_step(ctx, true),
                Key::Comma => self.frame_step(ctx, false),
                Key::M => self.toggle_mute(ctx),
                Key::L => self.toggle_loop(ctx),
                Key::S => self.stop(ctx),
                Key::I if m.alt => self.save_image(ctx),
                Key::T if m.command => self.toggle_on_top(ctx),
                Key::PageDown => self.open_sibling(ctx, true),
                Key::PageUp => self.open_sibling(ctx, false),
                Key::F | Key::F11 => self.toggle_fullscreen(ctx),
                Key::Enter if m.alt => self.toggle_fullscreen(ctx),
                Key::Escape if self.fullscreen => self.toggle_fullscreen(ctx),
                _ => {}
            }
        }
    }

    /// Per-frame bookkeeping: input, new video frames, resume, screenshot.
    fn tick(&mut self, ctx: &Context) {
        self.frames += 1;
        let now = ctx.input(|i| i.time);
        if ctx.input(|i| i.pointer.delta().length_sq() > 0.0 || i.pointer.any_down() || !i.events.is_empty()) {
            self.last_activity = now;
        }
        self.fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(self.fullscreen));
        self.handle_keys(ctx);

        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| !p.as_os_str().is_empty())) {
            self.open(ctx, &p);
        }

        if let Some(e) = self.engine.as_mut() {
            if let Some(f) = e.poll_frame() {
                let img = egui::ColorImage::from_rgba_unmultiplied([f.width, f.height], f.rgba);
                self.video_size = [f.width, f.height];
                match &mut self.texture {
                    Some(t) => t.set(img, TextureOptions::LINEAR),
                    None => self.texture = Some(ctx.load_texture("video", img, TextureOptions::LINEAR)),
                }
            }
        }
        if self.fit_pending && self.video_size[0] > 0 && self.video_area.y > 0.0 {
            self.fit_pending = false;
            self.fit_to_video(ctx);
        }
        if self.loaded() {
            if let Some(t) = self.pending_resume.take() {
                self.engine.as_ref().unwrap().seek(t, true);
                self.show_osd(ctx, format!("Resumed at {}", format_time(t)));
            }
            let e = self.engine.as_ref().unwrap();
            if let (Some(a), Some(b)) = self.ab {
                if e.position() >= b {
                    e.seek(a, true);
                }
            }
            if e.is_ended() && !self.end_handled {
                self.end_handled = true;
                if self.settings.play_next && !self.settings.looping {
                    self.open_sibling(ctx, true);
                }
            }
        }
        if let Some(code) = self.engine.as_ref().and_then(|e| e.error()) {
            if self.current.take().is_some() {
                let why = match code { 4 => "this format isn't supported", 3 => "the file is damaged or can't be decoded", 5 => "the file is protected", _ => "an unknown error" };
                self.show_osd(ctx, format!("Can't play this file: {why}"));
            }
        }

        self.screenshot_step(ctx);
        let playing = self.engine.as_ref().is_some_and(|e| !e.is_paused() && !e.is_ended()) && self.current.is_some();
        if playing || self.screenshot.is_some() || self.osd.is_some() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    fn screenshot_step(&mut self, ctx: &Context) {
        let Some(job) = self.screenshot.as_mut() else { return };
        if job.done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !job.requested && self.frames >= 120 {
            job.requested = true;
            let (path, done, ctx2) = (job.path.clone(), job.done.clone(), ctx.clone());
            ctx.request_screenshot(move |img| {
                if let Err(e) = crate::save_png(&path, &img) {
                    eprintln!("screenshot failed: {e}");
                }
                done.store(true, Ordering::SeqCst);
                ctx2.request_repaint();
            });
        }
    }
}

impl eframe::App for PlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);
        crate::view::draw(self, ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_none() {
            self.remember_position();
            eframe::set_value(storage, eframe::APP_KEY, &self.settings);
        }
    }
}
