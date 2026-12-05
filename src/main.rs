#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod controls;
#[cfg(windows)]
mod engine;
#[cfg(not(windows))]
#[path = "engine_gst.rs"]
mod engine;
mod icons;
mod view;

use eframe::egui;
use std::path::{Path, PathBuf};

pub fn save_png(path: &Path, img: &egui::ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
    save_rgba_png(path, img.size[0], img.size[1], &rgba)
}

pub fn save_rgba_png(path: &Path, w: usize, h: usize, rgba: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(file, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    Ok(())
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let (mut screenshot, mut file, mut size) = (None, None, [960.0f32, 600.0]);
    while let Some(a) = args.next() {
        if a == "--screenshot" {
            screenshot = args.next().map(PathBuf::from);
        } else if a == "--size" {
            // "--size 480x320": start at this window size (handy for checking small layouts).
            if let Some((w, h)) = args.next().as_deref().and_then(|s| s.split_once('x')) {
                if let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>()) {
                    size = [w.max(420.0), h.max(300.0)];
                }
            }
        } else if !a.starts_with("--") {
            file = Some(PathBuf::from(a));
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Shasha")
        .with_inner_size(size)
        .with_min_inner_size([420.0, 300.0])
        .with_drag_and_drop(true);
    if screenshot.is_some() {
        // Checks must never steal focus or cover what the person is doing.
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    // Checks start at a known size instead of the last session's window.
    let persist_window = screenshot.is_none();
    let mut options = eframe::NativeOptions { viewport, run_and_return: false, persist_window, ..Default::default() };
    // Vulkan swapchains on Windows lag behind a drag-resize and flash white strips at the edge;
    // Direct3D 12 resizes cleanly (and every Windows 10/11 GPU driver supports it).
    #[cfg(windows)]
    {
        let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
        setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12;
        options.wgpu_options.wgpu_setup = eframe::egui_wgpu::WgpuSetup::CreateNew(setup);
    }
    // Separate storage for checks, so a person's saved window size never leaks into them.
    // The key keeps the app's first name so saved recents, favourites and resume points survive the rename.
    let storage_name = if persist_window { "Reel Player" } else { "Reel Player (check)" };
    eframe::run_native(storage_name, options, Box::new(move |cc| Ok(Box::new(app::PlayerApp::new(cc, file, screenshot)))))
}
