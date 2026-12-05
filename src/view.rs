//! Everything the person sees: menu, video area, seek bar, control bar, About window.

use crate::app::PlayerApp;
use crate::controls::*;
use crate::icons::{self, Icon};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Context, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Rect,
    Response, Sense, Stroke, Ui,
};
use std::path::PathBuf;

pub const ACCENT: Color32 = Color32::from_rgb(255, 168, 62);
const BG: Color32 = Color32::from_rgb(10, 10, 12);
const BAR: Color32 = Color32::from_rgb(22, 22, 27);
const TEXT: Color32 = Color32::from_rgb(225, 225, 230);
const DIM: Color32 = Color32::from_rgb(140, 140, 150);

pub fn apply_theme(ctx: &Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BAR;
    v.window_fill = Color32::from_rgb(28, 28, 34);
    v.extreme_bg_color = Color32::from_rgb(40, 40, 48);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.6);
    v.widgets.inactive.corner_radius = CornerRadius::same(6);
    v.widgets.hovered.corner_radius = CornerRadius::same(6);
    v.widgets.active.corner_radius = CornerRadius::same(6);
    v.slider_trailing_fill = true;
    ctx.set_visuals(v);
}

pub fn draw(app: &mut PlayerApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let idle = now - app.last_activity > HIDE_CONTROLS_AFTER;
    let paused = app.engine.as_ref().is_none_or(|e| e.is_paused());
    let show_overlay_controls = !idle || paused || app.current.is_none();

    if !app.fullscreen {
        egui::Panel::top("menu").frame(Frame::new().fill(BAR).inner_margin(Margin::symmetric(8, 3))).show(ui, |ui| menu(app, ui));
        egui::Panel::bottom("controls")
            .frame(Frame::new().fill(BAR).inner_margin(Margin { left: 10, right: 10, top: 6, bottom: 8 }))
            .show(ui, |ui| controls(app, ui));
    }
    egui::CentralPanel::default().frame(Frame::new().fill(BG)).show(ui, |ui| {
        video_area(app, ui);
        osd(app, ui, now);
    });
    if app.fullscreen {
        if show_overlay_controls {
            let rect = ctx.content_rect();
            egui::Area::new(egui::Id::NULL.with("fs_controls"))
                .fixed_pos(pos2(rect.left(), rect.bottom() - 74.0))
                .show(&ctx, |ui| {
                    ui.set_width(rect.width());
                    Frame::new().fill(BAR.gamma_multiply(0.92)).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| controls(app, ui));
                });
        } else {
            ctx.set_cursor_icon(CursorIcon::None);
        }
    }
    about_window(app, &ctx);
    keys_window(app, &ctx);
}

fn menu(app: &mut PlayerApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Open file…          Ctrl+O").clicked() { app.open_dialog(&ctx); }
            ui.menu_button("Recent files", |ui| {
                if app.settings.recent.is_empty() { ui.label("Nothing yet"); }
                for p in app.settings.recent.clone() {
                    if ui.button(short_name(&p)).on_hover_text(&p).clicked() { app.open(&ctx, &PathBuf::from(&p)); }
                }
                if !app.settings.recent.is_empty() && ui.button("Clear list").clicked() { app.settings.recent.clear(); }
            });
            if ui.add_enabled(app.current.is_some(), egui::Button::new("Save image…          Alt+I")).clicked() { app.save_image(&ctx); }
            ui.separator();
            if ui.button("Exit").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
        });
        ui.menu_button("View", |ui| {
            if ui.button("Fullscreen          F").clicked() { app.toggle_fullscreen(&ctx); }
            let mut on_top = app.settings.on_top;
            if ui.checkbox(&mut on_top, "Always on top     Ctrl+T").clicked() { app.toggle_on_top(&ctx); }
        });
        ui.menu_button("Play", |ui| {
            if ui.button("Play / Pause        Space").clicked() { app.toggle_play(&ctx); }
            if ui.button("Stop                     S").clicked() { app.stop(&ctx); }
            ui.separator();
            if ui.button("Faster                   ]").clicked() { app.set_rate(&ctx, next_speed(app.rate, true)); }
            if ui.button("Slower                   [").clicked() { app.set_rate(&ctx, next_speed(app.rate, false)); }
            if ui.button("Normal speed     Backspace").clicked() { app.set_rate(&ctx, 1.0); }
            ui.separator();
            let mut looping = app.settings.looping;
            if ui.checkbox(&mut looping, "Repeat file          L").clicked() { app.toggle_loop(&ctx); }
            ui.menu_button("A-B repeat", |ui| {
                if ui.button("Mark A (start here)").clicked() { app.mark_ab(&ctx, 'A'); }
                if ui.button("Mark B (end here)").clicked() { app.mark_ab(&ctx, 'B'); }
                if ui.add_enabled(app.ab != (None, None), egui::Button::new("Reset")).clicked() { app.reset_ab(&ctx); }
            });
            let mut play_next = app.settings.play_next;
            if ui.checkbox(&mut play_next, "When a file ends, play the next one in the folder").clicked() { app.toggle_play_next(&ctx); }
            if ui.button("Mute                    M").clicked() { app.toggle_mute(&ctx); }
        });
        ui.menu_button("Navigate", |ui| {
            if ui.button("Previous file in folder   PgUp").clicked() { app.open_sibling(&ctx, false); }
            if ui.button("Next file in folder       PgDn").clicked() { app.open_sibling(&ctx, true); }
            ui.separator();
            if ui.button("Next frame          .").clicked() { app.frame_step(&ctx, true); }
            if ui.button("Previous frame      ,").clicked() { app.frame_step(&ctx, false); }
        });
        ui.menu_button("Favorites", |ui| {
            if ui.add_enabled(app.current.is_some(), egui::Button::new("Add current moment")).clicked() { app.add_favorite(&ctx); }
            ui.separator();
            if app.settings.favorites.is_empty() { ui.label("No favorites yet"); }
            let mut remove = None;
            for (i, (p, at)) in app.settings.favorites.clone().into_iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button(format!("{}  ·  {}", short_name(&p), format_time(at))).on_hover_text(&p).clicked() { app.open_favorite(&ctx, &p, at); }
                    if ui.small_button("×").on_hover_text("Remove").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { app.settings.favorites.remove(i); }
        });
        ui.menu_button("Help", |ui| {
            if ui.button("Keyboard shortcuts").clicked() { app.show_keys = true; }
            if ui.button("About & licence").clicked() { app.show_about = true; }
        });
    });
}

fn video_area(app: &mut PlayerApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let rect = ui.max_rect();
    app.video_area = rect.size();
    let resp = ui.allocate_rect(rect, Sense::click());
    let has_video = app.engine.as_ref().is_some_and(|e| e.has_video());
    match (&app.texture, app.current.is_some() && has_video) {
        (Some(tex), true) if app.video_size[1] > 0 => {
            let aspect = app.video_size[0] as f32 / app.video_size[1] as f32;
            let mut size = vec2(rect.width(), rect.width() / aspect);
            if size.y > rect.height() { size = vec2(rect.height() * aspect, rect.height()); }
            let r = Rect::from_center_size(rect.center(), size);
            ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        _ => idle_screen(app, ui, rect),
    }
    if resp.double_clicked() {
        app.toggle_fullscreen(&ctx);
    } else if resp.clicked() && app.current.is_some() {
        app.toggle_play(&ctx);
    }
    if resp.hovered() {
        let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
        if wheel.abs() > 0.5 {
            let up = wheel > 0.0;
            app.set_volume(&ctx, step_volume(app.settings.volume, up));
            ctx.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
        }
    }
}

/// Shown when no video is on screen: a logo of glowing bars, plus open and recent shortcuts.
fn idle_screen(app: &mut PlayerApp, ui: &mut Ui, rect: Rect) {
    let ctx = ui.ctx().clone();
    let p = ui.painter_at(rect);
    let t = ctx.input(|i| i.time) as f32;
    let playing_audio = app.current.is_some() && app.engine.as_ref().is_some_and(|e| !e.is_paused());
    let heights = [0.45, 0.62, 0.78, 0.78, 0.5, 1.0, 0.88, 0.66];
    let unit = (rect.height() * 0.32).min(rect.width() * 0.4).clamp(30.0, 220.0);
    let bw = unit * 0.13;
    let gap = unit * 0.05;
    let total = heights.len() as f32 * (bw + gap) - gap;
    // Fit the whole block (logo, text, open button, as many recent files as there's room for)
    // into the window and centre it vertically.
    let show_open = app.current.is_none() && app.engine.is_some();
    let text_h = unit * 0.22 + 54.0;
    let open_h = if show_open { 84.0 } else { 0.0 };
    let spare = rect.height() - unit - text_h - open_h - 16.0;
    let recent_n = if show_open { ((spare / 22.0).floor().max(0.0) as usize).min(4) } else { 0 };
    let block_h = unit + text_h + open_h + recent_n as f32 * 22.0;
    let base_y = (rect.center().y - block_h / 2.0).max(rect.top() + 8.0) + unit;
    let x0 = rect.center().x - total / 2.0;
    for (i, h) in heights.iter().enumerate() {
        let wobble = if playing_audio { 0.15 * (t * 3.0 + i as f32 * 1.3).sin() } else { 0.0 };
        let hh = unit * (h + wobble).clamp(0.2, 1.1);
        let x = x0 + i as f32 * (bw + gap);
        let shade = 0.55 + 0.45 * h;
        let col = Color32::from_rgb((255.0 * shade) as u8, (168.0 * shade) as u8, (62.0 * shade * 0.9) as u8);
        p.rect_filled(Rect::from_min_max(pos2(x, base_y - hh), pos2(x + bw, base_y)), 3.0, col);
        p.rect_filled(Rect::from_min_max(pos2(x, base_y + 3.0), pos2(x + bw, base_y + 3.0 + hh * 0.35)), 3.0, col.gamma_multiply(0.12));
    }
    let title = match &app.current {
        Some(c) => c.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        None => "Shasha".to_string(),
    };
    let title_size = if rect.width() < 520.0 { 19.0 } else { 24.0 };
    p.text(pos2(rect.center().x, base_y + unit * 0.22), Align2::CENTER_TOP, title, FontId::proportional(title_size), TEXT);
    let hint = match (&app.engine_error, &app.current) {
        (Some(err), _) => err.clone(),
        (None, Some(_)) => "Audio only".to_string(),
        (None, None) => "Drop a video or song here, or press Ctrl+O".to_string(),
    };
    p.text(pos2(rect.center().x, base_y + unit * 0.22 + 34.0), Align2::CENTER_TOP, hint, FontId::proportional(14.0), DIM);

    if show_open {
        let area = Rect::from_min_size(
            pos2(rect.center().x - (rect.width() * 0.45).min(160.0), base_y + text_h + 10.0),
            vec2((rect.width() * 0.9).min(320.0), 40.0),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Center)));
        let open = egui::Button::new(egui::RichText::new("  Open file…  ").size(15.0).color(Color32::BLACK)).fill(ACCENT).corner_radius(8);
        if child.add(open).clicked() { app.open_dialog(&ctx); }
        for p in app.settings.recent.clone().into_iter().take(recent_n) {
            let item = egui::Button::new(egui::RichText::new(short_name(&p)).color(DIM)).frame(false).wrap_mode(egui::TextWrapMode::Truncate);
            if child.add(item).on_hover_text(&p).clicked() {
                app.open(&ctx, &PathBuf::from(&p));
            }
        }
    }
}

fn osd(app: &mut PlayerApp, ui: &mut Ui, now: f64) {
    let Some((text, at, life)) = &app.osd else { return };
    let (age, life) = (now - at, *life);
    if age > life {
        app.osd = None;
        return;
    }
    let alpha = if age > life - 0.4 { ((life - age) / 0.4) as f32 } else { 1.0 };
    let r = ui.max_rect();
    let galley = ui.painter().layout_no_wrap(text.clone(), FontId::proportional(17.0), TEXT.gamma_multiply(alpha));
    let box_rect = Rect::from_min_size(r.min + vec2(16.0, 14.0), galley.size() + vec2(20.0, 12.0));
    ui.painter().rect_filled(box_rect, 8.0, Color32::from_black_alpha((170.0 * alpha) as u8));
    ui.painter().galley(box_rect.min + vec2(10.0, 6.0), galley, TEXT);
}

fn controls(app: &mut PlayerApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let (pos, dur) = app.engine.as_ref().filter(|_| app.loaded()).map_or((0.0, 0.0), |e| (e.position(), e.duration()));
    seek_bar(app, ui, pos, dur);
    ui.add_space(4.0);
    // Responsive, by priority: the original's transport buttons stay from 500 px of room (they
    // need ~480); the volume slider joins from 600 px; repeat and the speed menu from 700 px.
    // Below that only play, stop, time, mute and fullscreen remain (the rest is in menus and keys).
    let width = ui.available_width();
    let wide = width >= 700.0;
    let roomy = width >= 600.0;
    let medium = width >= 500.0;
    let btn = if medium { 30.0 } else { 28.0 };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let paused = app.engine.as_ref().is_none_or(|e| e.is_paused() || e.is_ended()) || app.current.is_none();
        let (play_icon, play_label) = if paused { (Icon::Play, "Play") } else { (Icon::Pause, "Pause") };
        if icon_button(ui, play_icon, play_label, "Play / Pause (Space)", btn + 6.0, false).clicked() { app.toggle_play(&ctx); }
        if icon_button(ui, Icon::Stop, "Stop", "Stop (S)", btn, false).clicked() { app.stop(&ctx); }
        if medium {
            ui.add_space(8.0);
            if icon_button(ui, Icon::Prev, "Skip back", "Previous file in folder (PgUp)", btn, false).clicked() { app.open_sibling(&ctx, false); }
            if icon_button(ui, Icon::JumpBack, "Back by large amount", "Back 5 s (←)  ·  Shift 1 s  ·  Ctrl 20 s", btn, false).clicked() { app.jump(&ctx, -JUMP_MEDIUM); }
        }
        if medium {
            if icon_button(ui, Icon::StepBack, "Decrease speed", "Slower ( [ )", btn, false).clicked() { app.set_rate(&ctx, next_speed(app.rate, false)); }
            if icon_button(ui, Icon::StepFwd, "Increase speed", "Faster ( ] )", btn, false).clicked() { app.set_rate(&ctx, next_speed(app.rate, true)); }
        }
        if medium {
            if icon_button(ui, Icon::JumpFwd, "Forward by large amount", "Forward 5 s (→)  ·  Shift 1 s  ·  Ctrl 20 s", btn, false).clicked() { app.jump(&ctx, JUMP_MEDIUM); }
            if icon_button(ui, Icon::Next, "Skip forward", "Next file in folder (PgDn)", btn, false).clicked() { app.open_sibling(&ctx, true); }
        }
        if medium && icon_button(ui, Icon::Step, "Step", "Next frame ( . )", btn, false).clicked() { app.frame_step(&ctx, true); }
        ui.add_space(if medium { 10.0 } else { 6.0 });
        ui.add(egui::Label::new(egui::RichText::new(format!("{} / {}", format_time(pos), format_time(dur))).color(TEXT).monospace()).wrap_mode(egui::TextWrapMode::Extend));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Icon::Fullscreen, "Fullscreen", "Fullscreen (F)", btn, false).clicked() { app.toggle_fullscreen(&ctx); }
            if roomy {
                let mut vol = app.settings.volume;
                let slider = ui.add_sized([if wide { 90.0 } else { 64.0 }, 20.0], egui::Slider::new(&mut vol, 0..=100).show_value(false));
                if slider.changed() { app.set_volume(&ctx, vol); }
                slider.on_hover_text(format!("Volume {}% (↑/↓, mouse wheel)", app.settings.volume));
            }
            let vicon = if app.settings.muted { Icon::Muted } else { Icon::Volume(app.settings.volume as f32 / 100.0) };
            if icon_button(ui, vicon, "Mute", &format!("Mute (M) · volume {}%", app.settings.volume), btn, app.settings.muted).clicked() { app.toggle_mute(&ctx); }
            if !wide {
                return;
            }
            ui.add_space(6.0);
            if icon_button(ui, Icon::Loop, "Repeat", "Repeat file (L)", btn, app.settings.looping).clicked() { app.toggle_loop(&ctx); }
            let mut chosen = None;
            ui.menu_button(egui::RichText::new(format!("{:.2}×", app.rate)).color(if app.rate != 1.0 { ACCENT } else { TEXT }), |ui| {
                for s in SPEEDS.iter().rev() {
                    if ui.selectable_label((app.rate - s).abs() < 1e-6, format!("{s}×")).clicked() { chosen = Some(*s); }
                }
            }).response.on_hover_text("Playback speed ( [ and ] )");
            if let Some(s) = chosen { app.set_rate(&ctx, s); }
        });
    });
}

fn seek_bar(app: &mut PlayerApp, ui: &mut Ui, pos: f64, dur: f64) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 16.0), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::slider(true, if dur > 0.0 { pos / dur } else { 0.0 }, "Position"));
    let active = resp.hovered() || resp.dragged();
    let track = Rect::from_center_size(rect.center(), vec2(rect.width(), if active { 6.0 } else { 4.0 }));
    let p = ui.painter();
    p.rect_filled(track, 3.0, Color32::from_rgb(55, 55, 64));
    let frac_at = |x: f32| ((x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
    let shown = app.seek_drag.unwrap_or(if dur > 0.0 { pos / dur } else { 0.0 });
    let fill = Rect::from_min_max(track.min, pos2(track.left() + track.width() * shown as f32, track.bottom()));
    p.rect_filled(fill, 3.0, ACCENT);
    if dur <= 0.0 {
        return;
    }
    // A-B repeat marks: a light band between them and a tick at each.
    let x_at = |t: f64| track.left() + track.width() * (t / dur).clamp(0.0, 1.0) as f32;
    if let (Some(a), Some(b)) = app.ab {
        p.rect_filled(Rect::from_min_max(pos2(x_at(a), track.top()), pos2(x_at(b), track.bottom())), 0.0, Color32::from_white_alpha(60));
    }
    for t in [app.ab.0, app.ab.1].into_iter().flatten() {
        p.line_segment([pos2(x_at(t), rect.top()), pos2(x_at(t), rect.bottom())], Stroke::new(2.0, Color32::WHITE));
    }
    if active {
        p.circle_filled(pos2(fill.right(), track.center().y), 7.0, ACCENT);
        p.circle_stroke(pos2(fill.right(), track.center().y), 7.0, Stroke::new(2.0, BAR));
    }
    if let Some(hover) = resp.hover_pos() {
        let t = frac_at(hover.x) * dur;
        p.line_segment([pos2(hover.x, track.top() - 2.0), pos2(hover.x, track.bottom() + 2.0)], Stroke::new(1.0, TEXT));
        resp.clone().on_hover_text_at_pointer(format_time(t));
    }
    let Some(e) = app.engine.as_ref() else { return };
    if resp.dragged() {
        if let Some(pp) = resp.interact_pointer_pos() {
            let f = frac_at(pp.x);
            if app.seek_drag != Some(f) { e.seek(f * dur, false); }
            app.seek_drag = Some(f);
        }
    }
    if resp.drag_stopped() || resp.clicked() {
        if let Some(pp) = resp.interact_pointer_pos() { e.seek(frac_at(pp.x) * dur, true); }
        app.seek_drag = None;
    }
}

fn icon_button(ui: &mut Ui, icon: Icon, label: &str, tip: &str, size: f32, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, Color32::from_rgb(45, 45, 54));
    }
    let col = if on { ACCENT } else if resp.hovered() { Color32::WHITE } else { TEXT };
    icons::paint(ui.painter(), rect.shrink(size * 0.2), icon, col);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

/// A centred dialog that never grows past the app window; its content scrolls when needed.
fn fitted_window<'a>(title: &'a str, ctx: &Context, open: &'a mut bool) -> egui::Window<'a> {
    let room = ctx.content_rect().size() - vec2(32.0, 64.0);
    egui::Window::new(title)
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .max_width(room.x.clamp(200.0, 440.0))
        .max_height(room.y.max(120.0))
        .vscroll(true)
}

fn about_window(app: &mut PlayerApp, ctx: &Context) {
    let mut open = app.show_about;
    fitted_window("About Shasha", ctx, &mut open).show(ctx, |ui| {
        ui.heading("Shasha 1.0");
        ui.label("A fast, clean media player.");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Licensed to:");
            ui.add(egui::TextEdit::singleline(&mut app.settings.owner).hint_text("Your name or company").desired_width(200.0_f32.min(ui.available_width())));
        });
        ui.add_space(6.0);
        let owner = if app.settings.owner.trim().is_empty() { "the owner" } else { app.settings.owner.trim() };
        ui.label(egui::RichText::new(format!("MIT License — Copyright © 2026 {owner}")).strong());
        ui.label(egui::RichText::new(
            "Permission is granted, free of charge, to use, copy, modify, merge, publish, distribute, sublicense and/or sell copies of this software, provided the copyright notice and this permission notice are included. The software is provided \"as is\", without warranty of any kind.",
        ).small().color(DIM));
    });
    app.show_about = open;
}

fn keys_window(app: &mut PlayerApp, ctx: &Context) {
    let mut open = app.show_keys;
    fitted_window("Keyboard shortcuts", ctx, &mut open).show(ctx, |ui| {
        egui::Grid::new("keys").striped(true).spacing([24.0, 4.0]).show(ui, |ui| {
            for (k, what) in [
                ("Space / click video", "Play or pause"),
                ("S", "Stop"),
                ("← / →", "Back / forward 5 s"),
                ("Shift + ← / →", "Back / forward 1 s"),
                ("Ctrl + ← / →", "Back / forward 20 s"),
                (", / .", "Previous / next frame"),
                ("↑ / ↓, mouse wheel", "Volume in 5% steps"),
                ("M", "Mute"),
                ("[ / ]  or Ctrl + ↓ / ↑", "Half / double speed"),
                ("Backspace", "Normal speed"),
                ("L", "Repeat file"),
                ("PgUp / PgDn", "Previous / next file in folder"),
                ("F, F11, Alt+Enter, double-click", "Fullscreen"),
                ("Esc", "Leave fullscreen"),
                ("Ctrl + O", "Open a file"),
                ("Alt + I", "Save the picture on screen"),
                ("Ctrl + T", "Always on top"),
            ] {
                ui.label(egui::RichText::new(k).color(ACCENT));
                ui.label(what);
                ui.end_row();
            }
        });
    });
    app.show_keys = open;
}

fn short_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or(path.to_string(), |n| n.to_string_lossy().to_string())
}
