# Shasha — mechanics sheet

Read from the original program (mpc-hc64.exe, sha256 7530d5c8…) with Ghidra pseudocode.
Shasha's own code was written from this sheet; no decompiled code was copied.

## Settings defaults — settings loader `0x14004a710`

| Setting | Default | Field | Shasha |
|---|---|---|---|
| Volume | 100 | +0x3e0 | `DEFAULT_VOLUME` |
| Mute | off | +0x3e4 | default |
| Loop / LoopNum | off / 1 | +0x3f0 / +0x3ec | repeat off at start |
| VolumeStep | 5 | +0x420 | `VOLUME_STEP` |
| SpeedStep | 0 (automatic), values above 75 are cut to 75 | +0x424 | `SPEED_STEP` |
| JumpDistS / M / L | 1000 / 5000 / 20000 ms | +0xce0 / +0xce4 / +0xce8 | `JUMP_SMALL/MEDIUM/LARGE` |
| FastSeek | on | +0xcec | jumps use keyframe (fast) seeking |
| AllowInaccurateFastseek | off | +0x42e | — |
| HideFullscreenControls / Policy / Delay | on / 1 / 0 ms | +0x51a / +0x51c / +0x520 | controls hide in fullscreen |
| RememberPosition (Favorites) | on | — | resume where you left off |
| KeepHistory | on | — | recent files list |
| ShowOSD | on | — | on-screen messages |

## Faster / slower — `0x140112cd0` (commands 0x37f faster, 0x37e slower)

- step = SpeedStep / 100 (divisor 100.0 at 0x140ab5230).
- SpeedStep = 0 (default, automatic): faster → rate × 2, slower → rate × 0.5 (0x140ab4e08);
  the result is never below **0.0625×** (0x140ab4c88). No upper limit in this function.
- SpeedStep > 0: faster → rate + step, slower → rate − step, never below **0.05×** (0x140ab4c68).
- Implemented in `controls::next_speed`.

## Set rate — `0x140112ad0`

- Asks the decoder for the new rate; only when it accepts is the rate stored (+0xde8).
- Shows the rate on screen for **5000 ms**. Implemented: `engine.set_rate` returns whether it
  was accepted; `SPEED_OSD_SECS = 5.0`.
- Status bar (`0x1400f6fd0`) shows the rate as `%.2lfx` when it isn't 1.0 (Shasha shows `1.00×` style always).

## Jumps — `0x1401124d0` (commands 899/900 small, 0x385/0x386 medium, 0x387/0x388 large)

- target = position ± JumpDist × 10000 (ms → 100 ns units), never below 0.
- With FastSeek on, the target is moved to a nearby keyframe searched within 30 % of the jump
  (at most 10 s). Shasha uses Media Foundation's approximate (keyframe) seek for jumps — close, not identical.

## Volume — `0x1402816d0` (up), `0x140281770` (down), `0x140281630` (set)

- up: position + (step − position mod step) → the next multiple of the step.
- down: position − (position mod step, or a whole step when already on a multiple).
- The volume slider's step ("page size") is set with TBM_SETPAGESIZE at `0x14014db80`; its value
  is VolumeStep (inferred: that call's argument wasn't traced). Range 0–100.
- Implemented in `controls::step_volume`.

## Window size for a new video — settings loader `0x14004a710`, options page `0x1402166a0`

- AutoZoom = on, Zoom = 1 (100%), AutoFitFactorMin = 40%, AutoFitFactorMax = 80% (the page limits min to 25–max, max to min–100).
- Shasha: when a video opens, the window is sized so the picture shows at 100% (one video
  pixel per screen pixel) plus the menu and control bars; if that's bigger than 80% of the screen
  it is shrunk, keeping the shape. Never smaller than 420×300. Skipped in fullscreen or maximized.
  (`controls::fit_window`). The exact function that applies the zoom in the original wasn't traced,
  so how it treats the bars in the 80% limit is inferred.

## Still estimated

- Keyboard shortcuts (the default key table wasn't decoded): Space, ←/→, Shift/Ctrl, [ ], , . etc.
- Fullscreen controls hide after 2 s of no mouse movement (original's extra delay is 0 ms; the idle time itself wasn't found).
- Other on-screen messages stay 1.6 s.
- Speed menu presets (a Shasha addition).
