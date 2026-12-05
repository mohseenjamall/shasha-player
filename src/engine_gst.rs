//! Media playback on macOS and Linux through GStreamer's `playbin`.
//! Same interface as the Windows engine (engine.rs): the system decodes, plays the sound and
//! keeps sync; we pull the newest picture as RGBA for the UI.

use gst::prelude::*;
use gstreamer as gst;
use gstreamer_app as gst_app;
use gstreamer_video as gst_video;
use std::cell::Cell;

pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub rgba: &'a [u8],
}

pub struct Engine {
    playbin: gst::Element,
    sink: gst_app::AppSink,
    rate: Cell<f64>,
    /// A rate asked for before the file was ready; applied once it is.
    rate_pending: Cell<bool>,
    looping: Cell<bool>,
    ended: Cell<bool>,
    error: Option<u16>,
    size: [usize; 2],
    last_pts: Option<gst::ClockTime>,
    has_frame: bool,
    rgba: Vec<u8>,
}

impl Engine {
    pub fn new() -> Result<Self, String> {
        gst::init().map_err(|e| format!("GStreamer couldn't start: {e}"))?;
        let playbin = gst::ElementFactory::make("playbin")
            .build()
            .map_err(|_| "GStreamer's playbin is missing; install the GStreamer base plugins".to_string())?;
        let caps = gst_video::VideoCapsBuilder::new().format(gst_video::VideoFormat::Rgba).build();
        let sink = gst_app::AppSink::builder().caps(&caps).max_buffers(1).drop(true).build();
        playbin.set_property("video-sink", &sink);
        Ok(Self {
            playbin,
            sink,
            rate: Cell::new(1.0),
            rate_pending: Cell::new(false),
            looping: Cell::new(false),
            ended: Cell::new(false),
            error: None,
            size: [0, 0],
            last_pts: None,
            has_frame: false,
            rgba: Vec::new(),
        })
    }

    pub fn open(&mut self, path: &str, autoplay: bool) -> Result<(), String> {
        let uri = gst::glib::filename_to_uri(path, None).map_err(|e| e.to_string())?;
        let _ = self.playbin.set_state(gst::State::Null);
        self.ended.set(false);
        self.error = None;
        self.has_frame = false;
        self.last_pts = None;
        self.size = [0, 0];
        self.playbin.set_property("uri", uri.as_str());
        let target = if autoplay { gst::State::Playing } else { gst::State::Paused };
        self.playbin.set_state(target).map(|_| ()).map_err(|e| e.to_string())
    }

    /// Handles end-of-file, errors and "ready" notices from the pipeline.
    fn pump(&mut self) {
        let Some(bus) = self.playbin.bus() else { return };
        while let Some(msg) = bus.pop() {
            match msg.view() {
                gst::MessageView::Eos(_) if self.looping.get() => self.seek(0.0, true),
                gst::MessageView::Eos(_) => self.ended.set(true),
                gst::MessageView::Error(err) => self.error = Some(error_code(&err.error())),
                gst::MessageView::AsyncDone(_) if self.rate_pending.get() => {
                    self.rate_pending.set(false);
                    self.seek(self.position(), true);
                }
                _ => {}
            }
        }
    }

    pub fn play(&self) {
        if self.ended.get() {
            self.seek(0.0, true);
        }
        let _ = self.playbin.set_state(gst::State::Playing);
    }
    pub fn pause(&self) {
        let _ = self.playbin.set_state(gst::State::Paused);
    }
    pub fn is_paused(&self) -> bool {
        let (_, current, pending) = self.playbin.state(gst::ClockTime::ZERO);
        let target = if pending == gst::State::VoidPending { current } else { pending };
        target != gst::State::Playing
    }
    pub fn is_ended(&self) -> bool {
        self.ended.get()
    }
    pub fn is_ready(&self) -> bool {
        self.playbin.query_duration::<gst::ClockTime>().is_some()
    }
    pub fn has_video(&self) -> bool {
        self.playbin.property::<i32>("n-video") > 0
    }
    pub fn error(&self) -> Option<u16> {
        self.error
    }
    pub fn position(&self) -> f64 {
        self.playbin.query_position::<gst::ClockTime>().map_or(0.0, |t| t.nseconds() as f64 / 1e9)
    }
    pub fn duration(&self) -> f64 {
        self.playbin.query_duration::<gst::ClockTime>().map_or(0.0, |t| t.nseconds() as f64 / 1e9)
    }
    pub fn seek(&self, secs: f64, precise: bool) {
        let secs = secs.clamp(0.0, self.duration().max(0.0));
        let flags = if precise {
            gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE
        } else {
            gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT | gst::SeekFlags::SNAP_NEAREST
        };
        let at = gst::ClockTime::from_nseconds((secs * 1e9) as u64);
        // Every seek carries the rate, or GStreamer would fall back to normal speed.
        if self.playbin.seek(self.rate.get(), flags, gst::SeekType::Set, at, gst::SeekType::None, gst::ClockTime::NONE).is_ok() {
            self.ended.set(false);
        }
    }
    pub fn set_volume(&self, v: f64) {
        self.playbin.set_property("volume", v.clamp(0.0, 1.0));
    }
    pub fn set_muted(&self, m: bool) {
        self.playbin.set_property("mute", m);
    }
    /// Like the original, a rate the pipeline refuses is not kept.
    pub fn set_rate(&self, r: f64) -> bool {
        let old = self.rate.replace(r);
        if !self.is_ready() {
            self.rate_pending.set((r - 1.0).abs() > 1e-9);
            return true;
        }
        let at = gst::ClockTime::from_nseconds((self.position() * 1e9) as u64);
        let flags = gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE;
        let ok = self.playbin.seek(r, flags, gst::SeekType::Set, at, gst::SeekType::None, gst::ClockTime::NONE).is_ok();
        if !ok {
            self.rate.set(old);
        }
        ok
    }
    pub fn set_loop(&self, l: bool) {
        self.looping.set(l);
    }
    pub fn frame_step(&self, forward: bool) {
        self.pause();
        if forward {
            self.playbin.send_event(gst::event::Step::new(gst::format::Buffers::from_u64(1), 1.0, true, false));
        } else {
            // shortcut: steps back ~1/25 s instead of exactly one frame; GStreamer can't step backwards.
            let t = self.position() - 0.04;
            self.seek(t, true);
        }
    }

    /// Returns the newest decoded picture, or None when nothing new is ready.
    pub fn poll_frame(&mut self) -> Option<Frame<'_>> {
        self.pump();
        // While paused the picture after a seek or step arrives as the "preroll" sample.
        let sample = self.sink.try_pull_sample(gst::ClockTime::ZERO).or_else(|| self.sink.try_pull_preroll(gst::ClockTime::ZERO))?;
        let buffer = sample.buffer()?;
        if self.has_frame && buffer.pts() == self.last_pts {
            return None;
        }
        let info = gst_video::VideoInfo::from_caps(sample.caps()?).ok()?;
        let (w, h) = (info.width() as usize, info.height() as usize);
        let stride = *info.stride().first()? as usize;
        let map = buffer.map_readable().ok()?;
        if w == 0 || h == 0 || stride < w * 4 || map.len() < stride * (h - 1) + w * 4 {
            return None;
        }
        self.rgba.resize(w * h * 4, 0);
        for y in 0..h {
            self.rgba[y * w * 4..(y + 1) * w * 4].copy_from_slice(&map[y * stride..y * stride + w * 4]);
        }
        self.last_pts = buffer.pts();
        self.size = [w, h];
        self.has_frame = true;
        Some(Frame { width: w, height: h, rgba: &self.rgba })
    }

    /// The last picture shown, as tightly packed RGBA.
    pub fn last_frame(&self) -> Option<([usize; 2], &[u8])> {
        self.has_frame.then_some((self.size, &self.rgba[..]))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.playbin.set_state(gst::State::Null);
    }
}

/// Maps GStreamer errors onto the same codes the Windows engine reports (4 unsupported, 3 damaged).
fn error_code(err: &gst::glib::Error) -> u16 {
    if err.matches(gst::StreamError::CodecNotFound) || err.matches(gst::StreamError::TypeNotFound) || err.matches(gst::StreamError::WrongType) {
        4
    } else if err.matches(gst::StreamError::Decode) || err.matches(gst::StreamError::Demux) {
        3
    } else {
        1
    }
}
