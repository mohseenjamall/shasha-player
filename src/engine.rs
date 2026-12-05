//! Media playback on top of the Windows Media Foundation media engine.
//! Decoding (hardware accelerated where available), audio output and A/V sync are done by
//! the system; we pull each new video frame into a reusable RGBA buffer for the UI.

use windows::core::{implement, Interface, BSTR};
use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};

/// The engine requires a callback object; we poll state instead of reacting to events.
#[implement(IMFMediaEngineNotify)]
struct Notify;

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, _event: u32, _p1: usize, _p2: u32) -> windows::core::Result<()> {
        Ok(())
    }
}

pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub rgba: &'a [u8],
}

pub struct Engine {
    engine: IMFMediaEngine,
    engine_ex: Option<IMFMediaEngineEx>,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    target: Option<(ID3D11Texture2D, ID3D11Texture2D, u32, u32)>,
    last_pts: i64,
    rgba: Vec<u8>,
}

impl Engine {
    pub fn new() -> windows::core::Result<Self> {
        unsafe {
            // S_FALSE / RPC_E_CHANGED_MODE just mean COM is already set up on this thread.
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;

            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device = device.expect("D3D11 device");
            let context = context.expect("D3D11 context");
            // The media engine uses the device from its own threads.
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);

            let mut token = 0u32;
            let mut manager = None;
            MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
            let manager = manager.expect("DXGI device manager");
            manager.ResetDevice(&device, token)?;

            let mut attrs = None;
            MFCreateAttributes(&mut attrs, 3)?;
            let attrs = attrs.expect("attributes");
            let notify: IMFMediaEngineNotify = Notify.into();
            attrs.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            attrs.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
            attrs.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;

            let factory: IMFMediaEngineClassFactory =
                CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine = factory.CreateInstance(0, &attrs)?;
            let engine_ex = engine.cast::<IMFMediaEngineEx>().ok();
            Ok(Self { engine, engine_ex, device, context, target: None, last_pts: -1, rgba: Vec::new() })
        }
    }

    pub fn open(&mut self, path: &str, autoplay: bool) -> windows::core::Result<()> {
        self.target = None;
        self.last_pts = -1;
        unsafe {
            self.engine.SetAutoPlay(autoplay)?;
            self.engine.SetSource(&BSTR::from(path))
        }
    }

    pub fn play(&self) {
        unsafe {
            if self.engine.IsEnded().as_bool() {
                let _ = self.engine.SetCurrentTime(0.0);
            }
            let _ = self.engine.Play();
        }
    }
    pub fn pause(&self) {
        unsafe { let _ = self.engine.Pause(); }
    }
    pub fn is_paused(&self) -> bool {
        unsafe { self.engine.IsPaused().as_bool() }
    }
    pub fn is_ended(&self) -> bool {
        unsafe { self.engine.IsEnded().as_bool() }
    }
    /// HAVE_METADATA (1) or better: duration and size are known.
    pub fn is_ready(&self) -> bool {
        unsafe { self.engine.GetReadyState() >= 1 }
    }
    pub fn has_video(&self) -> bool {
        unsafe { self.engine.HasVideo().as_bool() }
    }
    pub fn error(&self) -> Option<u16> {
        unsafe { self.engine.GetError().ok().map(|e| e.GetErrorCode()) }
    }
    pub fn position(&self) -> f64 {
        unsafe { self.engine.GetCurrentTime() }
    }
    pub fn duration(&self) -> f64 {
        let d = unsafe { self.engine.GetDuration() };
        if d.is_finite() { d } else { 0.0 }
    }
    pub fn seek(&self, secs: f64, precise: bool) {
        let secs = secs.clamp(0.0, self.duration().max(0.0));
        unsafe {
            match (&self.engine_ex, precise) {
                (Some(ex), false) => { let _ = ex.SetCurrentTimeEx(secs, MF_MEDIA_ENGINE_SEEK_MODE_APPROXIMATE); }
                _ => { let _ = self.engine.SetCurrentTime(secs); }
            }
        }
    }
    pub fn set_volume(&self, v: f64) {
        unsafe { let _ = self.engine.SetVolume(v.clamp(0.0, 1.0)); }
    }
    pub fn set_muted(&self, m: bool) {
        unsafe { let _ = self.engine.SetMuted(m); }
    }
    /// Like the original, a rate the decoder refuses is not kept.
    pub fn set_rate(&self, r: f64) -> bool {
        unsafe { self.engine.SetPlaybackRate(r).is_ok() && self.engine.SetDefaultPlaybackRate(r).is_ok() }
    }
    pub fn set_loop(&self, l: bool) {
        unsafe { let _ = self.engine.SetLoop(l); }
    }
    pub fn frame_step(&self, forward: bool) {
        if let Some(ex) = &self.engine_ex {
            unsafe {
                let _ = self.engine.Pause();
                let _ = ex.FrameStep(forward);
            }
        }
    }

    /// Returns the newest decoded frame, or None when nothing new is ready.
    pub fn poll_frame(&mut self) -> Option<Frame<'_>> {
        unsafe {
            if !self.engine.HasVideo().as_bool() {
                return None;
            }
            let pts = self.engine.OnVideoStreamTick().ok()?;
            if pts == self.last_pts {
                return None;
            }
            let (mut w, mut h) = (0u32, 0u32);
            self.engine.GetNativeVideoSize(Some(&mut w), Some(&mut h)).ok()?;
            if w == 0 || h == 0 {
                return None;
            }
            if !matches!(self.target, Some((_, _, tw, th)) if tw == w && th == h) {
                self.target = Some(self.make_targets(w, h).ok()?);
            }
            let (render, staging, _, _) = self.target.as_ref()?;
            let rect = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
            self.engine.TransferVideoFrame(render, None, &rect, None).ok()?;
            self.last_pts = pts;
            self.context.CopyResource(staging, render);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).ok()?;
            let (wu, hu) = (w as usize, h as usize);
            self.rgba.resize(wu * hu * 4, 0);
            let src = std::slice::from_raw_parts(mapped.pData as *const u8, mapped.RowPitch as usize * hu);
            bgra_rows_to_rgba(src, mapped.RowPitch as usize, wu, hu, &mut self.rgba);
            self.context.Unmap(staging, 0);
            Some(Frame { width: wu, height: hu, rgba: &self.rgba })
        }
    }

    /// The last picture shown, as tightly packed RGBA.
    pub fn last_frame(&self) -> Option<([usize; 2], &[u8])> {
        let (_, _, w, h) = self.target.as_ref()?;
        let size = [*w as usize, *h as usize];
        (self.rgba.len() == size[0] * size[1] * 4 && self.last_pts >= 0).then_some((size, &self.rgba[..]))
    }

    fn make_targets(&self, w: u32, h: u32) -> windows::core::Result<(ID3D11Texture2D, ID3D11Texture2D, u32, u32)> {
        let mut desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        unsafe {
            let mut render = None;
            self.device.CreateTexture2D(&desc, None, Some(&mut render))?;
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            self.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            Ok((render.expect("render texture"), staging.expect("staging texture"), w, h))
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { let _ = self.engine.Shutdown(); }
    }
}

/// Copies BGRA rows (with a row pitch) into tightly packed opaque RGBA.
pub fn bgra_rows_to_rgba(src: &[u8], pitch: usize, w: usize, h: usize, dst: &mut [u8]) {
    for y in 0..h {
        let row = &src[y * pitch..y * pitch + w * 4];
        let out = &mut dst[y * w * 4..(y + 1) * w * 4];
        for (o, i) in out.chunks_exact_mut(4).zip(row.chunks_exact(4)) {
            o[0] = i[2];
            o[1] = i[1];
            o[2] = i[0];
            o[3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn swizzles_and_skips_padding() {
        // 1x2 image, pitch 8 (4 bytes padding per row)
        let src = [1, 2, 3, 0, 9, 9, 9, 9, 4, 5, 6, 0, 9, 9, 9, 9];
        let mut dst = [0u8; 8];
        super::bgra_rows_to_rgba(&src, 8, 1, 2, &mut dst);
        assert_eq!(dst, [3, 2, 1, 255, 6, 5, 4, 255]);
    }
}
