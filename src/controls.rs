//! Player rules: values from the original's settings defaults (see MECHANICS.md).

/// Volume step per key press / wheel notch, in percent. (VolumeStep default, 0x14004ab12)
pub const VOLUME_STEP: i32 = 5;
/// Starting volume in percent. (Volume default, 0x14004a9c7)
pub const DEFAULT_VOLUME: i32 = 100;
/// Seek jump distances in seconds. (JumpDistS/M/L defaults, 0x14004d804..0x14004d850)
pub const JUMP_SMALL: f64 = 1.0;
pub const JUMP_MEDIUM: f64 = 5.0;
pub const JUMP_LARGE: f64 = 20.0;
/// SpeedStep default: 0 = automatic (double / halve). (0x14004ab38, capped at 75 by 0x14004ab58)
pub const SPEED_STEP: u32 = 0;
/// Lowest rate in automatic mode (0x140ab4c88) and with a fixed step (0x140ab4c68).
pub const MIN_RATE_AUTO: f64 = 0.0625;
pub const MIN_RATE_STEPPED: f64 = 0.05;
/// How long the speed message stays on screen, seconds. (5000 ms, 0x140112ad0)
pub const SPEED_OSD_SECS: f64 = 5.0;
/// The original opens videos at Zoom 100% with AutoZoom on (settings loader 0x14004a710) and
/// limits auto-fit to AutoFitFactorMax = 80% of the screen (same loader; page 0x1402166a0).
pub const AUTO_FIT_MAX: f32 = 0.80;
pub const MIN_WINDOW: [f32; 2] = [420.0, 300.0];

/// Window size (points) that shows a `video`-sized picture at 100%, plus the menu and control
/// bars (`chrome`), shrunk to fit AUTO_FIT_MAX of the `screen` when it would be bigger.
pub fn fit_window(video: [f32; 2], chrome: [f32; 2], screen: Option<[f32; 2]>) -> [f32; 2] {
    let scale = screen.map_or(1.0, |s| {
        let room = [s[0] * AUTO_FIT_MAX - chrome[0], s[1] * AUTO_FIT_MAX - chrome[1]];
        (room[0] / video[0]).min(room[1] / video[1]).clamp(0.05, 1.0)
    });
    [
        (video[0] * scale + chrome[0]).max(MIN_WINDOW[0]),
        (video[1] * scale + chrome[1]).max(MIN_WINDOW[1]),
    ]
}

/// How long other on-screen messages stay, seconds. Estimated.
pub const OSD_SECS: f64 = 1.6;
/// Presets offered in the speed menu (a UI addition; the rule above drives the keys and buttons).
pub const SPEEDS: [f64; 8] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 4.0];
/// Seconds without mouse movement before fullscreen controls hide. Estimated: the original's
/// extra HideFullscreenControlsDelay is 0 ms (0x14004a710), the idle time itself wasn't found.
pub const HIDE_CONTROLS_AFTER: f64 = 2.0;
/// Files kept in the recent list and in the resume list.
pub const RECENT_MAX: usize = 10;
pub const RESUME_MAX: usize = 50;

pub const MEDIA_EXTENSIONS: [&str; 22] = [
    "mp4", "m4v", "mkv", "avi", "wmv", "mov", "webm", "mpg", "mpeg", "ts", "m2ts", "3gp", "flv",
    "mp3", "m4a", "aac", "wav", "flac", "wma", "ogg", "opus", "asf",
];

/// Faster/slower rule of the original (0x140112cd0): automatic doubles or halves (floor 1/16×);
/// a fixed step adds or subtracts step/100 (floor 0.05×).
pub fn next_speed(current: f64, faster: bool) -> f64 {
    if SPEED_STEP == 0 {
        (if faster { current * 2.0 } else { current * 0.5 }).max(MIN_RATE_AUTO)
    } else {
        let step = SPEED_STEP as f64 / 100.0;
        (if faster { current + step } else { current - step }).max(MIN_RATE_STEPPED)
    }
}

/// Volume up/down of the original (0x1402816d0 / 0x140281770): snap to the next / previous
/// multiple of the step, inside 0..100.
pub fn step_volume(volume: i32, up: bool) -> i32 {
    let rem = volume.rem_euclid(VOLUME_STEP);
    let next = if up { volume + VOLUME_STEP - rem } else { volume - if rem == 0 { VOLUME_STEP } else { rem } };
    next.clamp(0, 100)
}

/// "1:05", "12:00", "1:02:03"
pub fn format_time(secs: f64) -> String {
    let t = if secs.is_finite() { secs.max(0.0) as u64 } else { 0 };
    let (h, m, s) = (t / 3600, (t / 60) % 60, t % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

pub fn is_media(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| MEDIA_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// The media file before/after `current` in its folder, by name.
pub fn sibling(current: &std::path::Path, forward: bool) -> Option<std::path::PathBuf> {
    let dir = current.parent()?;
    let mut files: Vec<_> = std::fs::read_dir(dir).ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && is_media(p))
        .collect();
    files.sort_by_key(|p| p.file_name().map(|n| n.to_ascii_lowercase()));
    let i = files.iter().position(|p| p == current)?;
    if forward { files.get(i + 1).cloned() } else { i.checked_sub(1).and_then(|j| files.get(j).cloned()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_doubles_and_halves() {
        assert_eq!(next_speed(1.0, true), 2.0);
        assert_eq!(next_speed(1.0, false), 0.5);
        assert_eq!(next_speed(0.0625, false), 0.0625);
        assert_eq!(next_speed(0.1, false), 0.0625);
    }

    #[test]
    fn volume_snaps_to_step() {
        assert_eq!(step_volume(100, true), 100);
        assert_eq!(step_volume(3, false), 0);
        assert_eq!(step_volume(50, true), 55);
        assert_eq!(step_volume(52, true), 55);
        assert_eq!(step_volume(52, false), 50);
        assert_eq!(step_volume(50, false), 45);
    }

    #[test]
    fn window_fits_video() {
        // Small video: 100%, plus 90 px of bars.
        assert_eq!(fit_window([640.0, 360.0], [0.0, 90.0], Some([1920.0, 1080.0])), [640.0, 450.0]);
        // 4K video on a 1080p screen: shrunk so the whole window is 80% of the screen height.
        let w = fit_window([3840.0, 2160.0], [0.0, 90.0], Some([1920.0, 1080.0]));
        assert!((w[1] - 1080.0 * 0.8).abs() < 0.5 && w[0] < 1920.0 * 0.8 + 0.5);
        // Tiny video: never smaller than the minimum window.
        assert_eq!(fit_window([160.0, 120.0], [0.0, 90.0], None), [420.0, 300.0]);
    }

    #[test]
    fn times() {
        assert_eq!(format_time(65.4), "1:05");
        assert_eq!(format_time(3723.0), "1:02:03");
        assert_eq!(format_time(f64::NAN), "0:00");
    }

    #[test]
    fn media_extensions() {
        assert!(is_media(std::path::Path::new("a/B.MKV")));
        assert!(!is_media(std::path::Path::new("a/b.txt")));
    }
}
