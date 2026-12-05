//! Mouse and keyboard as the stand-in gamepad, from Darner's `mnk.rs` (its
//! bindings-file path; the native 1:1 mouse hook is not here).
//!
//! `bindings.ini` in the data folder names the keys and mouse buttons of
//! each gamepad control. While it is on (`Enabled = 1`, the default the file
//! is written with), [`sample`] is the stand-in pad of every poll: the keys
//! and buttons held, and the mouse's motion as the right stick (the cursor
//! is put back in the middle of the window after each read, and hidden over
//! it). The key prompts name the same keys ([`prompt_keys`]).

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};
use larp_core::pad::PadControl;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging as wm},
};

/// The file a first run writes: Darner's default keys.
const DEFAULT_FILE: &str = include_str!("bindings.ini");

/// Where the bindings are read from ([`use_file`]).
static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Names the bindings file, before the first poll; `false` when named already.
pub(super) fn use_file(path: PathBuf) -> bool {
    FILE.set(path).is_ok()
}

/// The title window is being moved or sized by the mouse: the cursor is
/// left alone until that ends.
static DRAGGING: AtomicBool = AtomicBool::new(false);

/// Whether `vk` names a mouse button (`Mouse1`…`Mouse5` are the Windows
/// virtual-key codes 1, 2, 4, 5 and 6).
fn is_mouse_button(vk: u8) -> bool {
    matches!(vk, 1..=6)
}

/// The mouse buttons the window's message loop has seen down, one bit per
/// key code: `WM_*BUTTONDOWN` sets a bit, `WM_*BUTTONUP` clears it. Written
/// on the title's thread (the one that pumps), read by the 8 ms poll on the
/// worker: a press the poll could race with is still seen, and the release
/// is the real `WM_*BUTTONUP` rather than a queue's read progress.
static LATCHED: AtomicU32 = AtomicU32::new(0);

fn latched(vk: u8) -> bool {
    LATCHED.load(Relaxed) & (1 << vk) != 0
}

/// Forgets every button: the focus is gone, so no `WM_*BUTTONUP` is coming.
fn forget_buttons() {
    LATCHED.store(0, Relaxed);
}

/// Records a mouse message from the window's loop (`message`, `wparam` as
/// the hook takes them), for [`latched`]. Returns whether it was a button
/// message at all.
fn note_button(message: u32, wparam: usize) -> bool {
    let (vk, held) = match message {
        wm::WM_LBUTTONDOWN => (1u8, true),
        wm::WM_LBUTTONUP => (1u8, false),
        wm::WM_RBUTTONDOWN => (2, true),
        wm::WM_RBUTTONUP => (2, false),
        wm::WM_MBUTTONDOWN => (4, true),
        wm::WM_MBUTTONUP => (4, false),
        // `wparam`'s high word: XBUTTON1 is Mouse4, XBUTTON2 is Mouse5.
        wm::WM_XBUTTONDOWN | wm::WM_XBUTTONUP => {
            let which = ((wparam >> 16) & 0xffff) as u16;
            (if which == 2 { 6 } else { 5 }, message == wm::WM_XBUTTONDOWN)
        }
        _ => return false,
    };
    if held {
        LATCHED.fetch_or(1 << vk, Relaxed);
    } else {
        LATCHED.fetch_and(!(1 << vk), Relaxed);
    }
    true
}
const BUTTONS: &[(&str, u32)] = &[
    ("A", A),
    ("B", B),
    ("X", X),
    ("Y", Y),
    ("LB", LEFT_SHOULDER),
    ("RB", RIGHT_SHOULDER),
    ("LS", LEFT_STICK),
    ("RS", RIGHT_STICK),
    ("Menu", MENU),
    ("View", VIEW),
    ("DpadUp", UP),
    ("DpadDown", DOWN),
    ("DpadLeft", LEFT),
    ("DpadRight", RIGHT),
];
/// The triggers, the left stick's four ways and the right stick's (look). The look keys
/// push the right stick from keys, beside the mouse (car jack and fishing need it pushed
/// and held).
const AXES: [&str; 10] =
    ["LT", "RT", "MoveLeft", "MoveRight", "MoveDown", "MoveUp", "LookLeft", "LookRight", "LookDown", "LookUp"];

/// The mouse wheel as two pseudo virtual keys. Real keyboards have no VK 0x0E or 0x0F (both
/// unassigned, above the mouse buttons 0x01-0x06), so they cannot collide with a key.
const WHEEL_UP: u8 = 0x0E;
const WHEEL_DOWN: u8 = 0x0F;
/// One wheel notch, as `WM_MOUSEWHEEL` counts (`WHEEL_DELTA`).
const WHEEL_DELTA: i32 = 120;
/// A notch presses its pseudo key this long, then lets go for `WHEEL_GAP_MS`: a few polls of
/// a title that reads the pad once a frame, so a press is not missed, and notches queued
/// behind each other are separate presses.
const WHEEL_PULSE_MS: u64 = 70;
const WHEEL_GAP_MS: u64 = 40;
/// Notches waiting to be pressed, at most: a wild spin is not played back for seconds.
const WHEEL_QUEUE_MAX: usize = 16;

/// Turns wheel deltas into key presses. A wheel has no held state, so each whole notch is one
/// short press of its pseudo key, played one after another.
#[derive(Default)]
struct Wheel {
    /// Delta short of a whole notch (smooth-scroll wheels and touchpads send fractions).
    rest: i32,
    queue: std::collections::VecDeque<u8>,
    /// The key being pressed, and until when (ms).
    now: Option<(u8, u64)>,
    /// No new press before this time (ms).
    free_at: u64,
}

impl Wheel {
    /// Takes a wheel delta (positive: away from the user, up) and queues the notches it completes.
    /// A turn the other way drops what was left of the first.
    fn scroll(&mut self, delta: i32) {
        if delta != 0 && self.rest != 0 && (delta < 0) != (self.rest < 0) {
            self.rest = 0;
        }
        self.rest = self.rest.saturating_add(delta);
        let key = if self.rest > 0 { WHEEL_UP } else { WHEEL_DOWN };
        let n = (self.rest / WHEEL_DELTA).unsigned_abs() as usize;
        self.rest %= WHEEL_DELTA;
        for _ in 0..n {
            if self.queue.len() < WHEEL_QUEUE_MAX {
                self.queue.push_back(key);
            }
        }
    }

    /// The pseudo key pressed at time `ms` (rising), if any.
    fn poll(&mut self, ms: u64) -> Option<u8> {
        if let Some((key, until)) = self.now {
            if ms < until {
                return Some(key);
            }
            self.now = None;
            self.free_at = until + WHEEL_GAP_MS;
        }
        if ms >= self.free_at
            && let Some(key) = self.queue.pop_front()
        {
            self.now = Some((key, ms + WHEEL_PULSE_MS));
            return Some(key);
        }
        None
    }
}

fn wheel() -> std::sync::MutexGuard<'static, Wheel> {
    static WHEEL: OnceLock<Mutex<Wheel>> = OnceLock::new();
    WHEEL
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// A `WM_MOUSEWHEEL` delta from the window procedure. Only counted while mouse and keyboard
/// are on, the game window has the focus and the settings menu is closed.
fn wheel_scroll(hwnd: HWND, delta: i32) {
    if enabled() && !crate::settings::menu_open() && unsafe { wm::GetForegroundWindow() } == hwnd {
        wheel().scroll(delta);
    }
}

/// The title window's messages, before the title's own procedure sees them
/// (`lifecycle`): the mouse buttons and the wheel for the poll, the cursor
/// hidden over the picture, and the cursor left alone while the window is
/// moved. `Some` answers the message; the title is not given it.
pub(crate) fn window_message(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if !enabled() {
        return None;
    }
    match message {
        wm::WM_SETCURSOR if (lparam & 0xffff) == wm::HTCLIENT as isize && unsafe { wm::GetForegroundWindow() } == hwnd => {
            // The arrow only while the settings menu is open.
            let cursor = if crate::settings::menu_open() {
                unsafe { wm::LoadCursorW(std::ptr::null_mut(), wm::IDC_ARROW) }
            } else {
                std::ptr::null_mut()
            };
            unsafe { wm::SetCursor(cursor) };
            return Some(1);
        }
        wm::WM_MOUSEWHEEL => wheel_scroll(hwnd, ((wparam >> 16) as u16 as i16).into()),
        wm::WM_KILLFOCUS | wm::WM_NCDESTROY => {
            DRAGGING.store(false, Relaxed);
            forget_buttons();
        }
        wm::WM_ACTIVATE if wparam & 0xffff == wm::WA_INACTIVE as usize => DRAGGING.store(false, Relaxed),
        wm::WM_ENTERSIZEMOVE | wm::WM_NCLBUTTONDOWN => DRAGGING.store(true, Relaxed),
        wm::WM_EXITSIZEMOVE | wm::WM_LBUTTONDOWN => DRAGGING.store(false, Relaxed),
        _ => {}
    }
    note_button(message, wparam);
    None
}

struct Bindings {
    /// `Enabled = 0` turns mouse and keyboard off and leaves the file.
    enabled: bool,
    buttons: Vec<(u8, u32)>,
    axes: [Vec<u8>; 10],
    sensitivity: f32,
}

fn key(name: &str) -> Option<u8> {
    let name = name.trim().to_ascii_uppercase();
    if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(name.as_bytes()[0]);
    }
    if let Some(hex) = name.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16)
            .ok()
            .filter(|v| *v > 0 && *v < 255);
    }
    Some(match name.as_str() {
        "MOUSE1" => 1,
        "MOUSE2" => 2,
        "MOUSE3" => 4,
        "MOUSE4" => 5,
        "MOUSE5" => 6,
        "WHEELUP" => WHEEL_UP,
        "WHEELDOWN" => WHEEL_DOWN,
        "BACKSPACE" => 8,
        "TAB" => 9,
        "ENTER" => 13,
        "SHIFT" => 16,
        "CTRL" => 17,
        "ALT" => 18,
        "ESC" => 27,
        "SPACE" => 32,
        "LEFT" => 37,
        "UP" => 38,
        "RIGHT" => 39,
        "DOWN" => 40,
        _ => return None,
    })
}

fn parse(file: &str) -> Result<Bindings, String> {
    let mut b = Bindings {
        enabled: true,
        buttons: Vec::new(),
        axes: Default::default(),
        sensitivity: 0.045,
    };
    for (i, line) in file.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = || format!("Invalid binding on line {}: {}", i + 1, line);
        let (out, input) = line.split_once('=').ok_or_else(err)?;
        let out = out.trim();
        if out.eq_ignore_ascii_case("Enabled") {
            b.enabled = match input.trim() {
                "1" => true,
                "0" => false,
                _ => return Err(err()),
            };
            continue;
        }
        if out.eq_ignore_ascii_case("Sensitivity") {
            b.sensitivity = input
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|s| s.is_finite() && *s > 0.0)
                .ok_or_else(err)?;
            continue;
        }
        let keys = input
            .split(',')
            .map(|k| key(k).ok_or_else(err))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some((_, bit)) = BUTTONS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(out))
        {
            b.buttons.extend(keys.into_iter().map(|k| (k, *bit)));
        } else {
            let index = AXES
                .iter()
                .position(|s| s.eq_ignore_ascii_case(out))
                .ok_or_else(err)?;
            b.axes[index].extend(keys);
        }
    }
    Ok(b)
}

/// The file's bindings; `None` when no file was named, it says `Enabled = 0`
/// or it does not read (said once). A file that is not there is written
/// with the default keys first.
fn load() -> Option<Bindings> {
    let path = FILE.get()?;
    if !path.exists() {
        match std::fs::write(path, DEFAULT_FILE) {
            Ok(()) => tracing::info!("mouse and keyboard: wrote the default keys to {}", path.display()),
            Err(e) => tracing::warn!("mouse and keyboard: {} could not be written: {e}", path.display()),
        }
    }
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| DEFAULT_FILE.to_owned());
    match parse(&text) {
        Ok(b) if b.enabled => {
            tracing::info!("mouse and keyboard: on, keys from {}", path.display());
            Some(b)
        }
        Ok(_) => {
            tracing::info!("mouse and keyboard: off (Enabled = 0 in {})", path.display());
            None
        }
        Err(e) => {
            tracing::warn!("mouse and keyboard: off, {}: {e}", path.display());
            None
        }
    }
}

/// The keys bound to each gamepad control, first choice first, for the keyboard prompts
/// (`larp_game::prompts::use_bound_keys`); `None` while mouse and keyboard is off. The right
/// stick is the mouse, so it has none.
pub(super) fn prompt_keys() -> Option<Vec<(PadControl, Vec<u8>)>> {
    config().map(|b| bound_controls(&b))
}

/// [`prompt_keys`] for one set of bindings.
fn bound_controls(b: &Bindings) -> Vec<(PadControl, Vec<u8>)> {
    const BUTTON_CONTROLS: [(u32, PadControl); 14] = [
        (A, PadControl::A),
        (B, PadControl::B),
        (X, PadControl::X),
        (Y, PadControl::Y),
        (LEFT_SHOULDER, PadControl::LeftShoulder),
        (RIGHT_SHOULDER, PadControl::RightShoulder),
        (LEFT_STICK, PadControl::LeftStick),
        (RIGHT_STICK, PadControl::RightStick),
        (MENU, PadControl::Menu),
        (VIEW, PadControl::View),
        (UP, PadControl::Up),
        (DOWN, PadControl::Down),
        (LEFT, PadControl::Left),
        (RIGHT, PadControl::Right),
    ];
    // In `AXES`' order.
    const AXIS_CONTROLS: [PadControl; 10] = [
        PadControl::LeftTrigger,
        PadControl::RightTrigger,
        PadControl::LeftStickLeft,
        PadControl::LeftStickRight,
        PadControl::LeftStickDown,
        PadControl::LeftStickUp,
        PadControl::RightStickLeft,
        PadControl::RightStickRight,
        PadControl::RightStickDown,
        PadControl::RightStickUp,
    ];
    let buttons = BUTTON_CONTROLS.iter().map(|&(bit, control)| {
        let keys = b.buttons.iter().filter(|&&(_, on)| on == bit).map(|&(key, _)| key);
        (control, keys.collect())
    });
    // A look way with no key stays the mouse's in the prompts, as before the look keys.
    let axes = AXIS_CONTROLS
        .iter()
        .zip(&b.axes)
        .enumerate()
        .filter(|(i, (_, keys))| *i < 6 || !keys.is_empty())
        .map(|(_, (&control, keys))| (control, keys.clone()));
    buttons.chain(axes).collect()
}

/// The bindings, read once, at the first call after the file was named: a call before
/// that (`use_file`) answers off and settles nothing.
fn config() -> Option<Arc<Bindings>> {
    FILE.get()?;
    static CONFIG: OnceLock<Option<Arc<Bindings>>> = OnceLock::new();
    CONFIG.get_or_init(|| load().map(Arc::new)).clone()
}

/// Whether mouse and keyboard is on.
pub(crate) fn enabled() -> bool {
    config().is_some()
}

#[derive(Default)]
struct Mouse {
    window: usize,
    velocity: [f32; 2],
    stick: [f32; 2],
    last: Option<Instant>,
    last_motion: Option<Instant>,
    centered: bool,
}
fn mouse() -> std::sync::MutexGuard<'static, Mouse> {
    static STATE: OnceLock<Mutex<Mouse>> = OnceLock::new();
    STATE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

// Sample cursor displacement on the input polling thread, independently of frame delivery.
fn recenter(hwnd: HWND, centered: bool) -> Option<[i32; 2]> {
    if DRAGGING.load(Relaxed) {
        return None;
    }
    let mut rect = RECT::default();
    let mut cursor = POINT::default();
    unsafe {
        if wm::GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return None;
        }
        let mut top_left = POINT { x: 0, y: 0 };
        let mut bottom_right = POINT {
            x: rect.right,
            y: rect.bottom,
        };
        if windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut top_left) == 0
            || windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut bottom_right) == 0
            || wm::GetCursorPos(&mut cursor) == 0
            || wm::GetForegroundWindow() != hwnd
        {
            return None;
        }
        // Do not pull the cursor from the title bar or outside the client area
        // before mouse look is already centered.
        if !centered
            && (cursor.x < top_left.x
                || cursor.x >= bottom_right.x
                || cursor.y < top_left.y
                || cursor.y >= bottom_right.y)
        {
            return None;
        }
        let center = POINT {
            x: top_left.x + (bottom_right.x - top_left.x) / 2,
            y: top_left.y + (bottom_right.y - top_left.y) / 2,
        };
        let delta = [cursor.x - center.x, cursor.y - center.y];
        if delta != [0, 0] && wm::SetCursorPos(center.x, center.y) == 0 {
            return None;
        }
        Some(delta)
    }
}

impl Mouse {
    fn update_look(&mut self, delta: [i32; 2], now: Instant, elapsed: Duration, sensitivity: f32) {
        if delta != [0, 0] {
            self.last_motion = Some(now);
        }
        if self
            .last_motion
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(40))
        {
            self.velocity = [0.0; 2];
            self.stick = [0.0; 2];
            return;
        }
        let seconds = elapsed.as_secs_f32();
        let weight = 1.0 - (-seconds / 0.020).exp();
        // Filter velocity before limiting it. Clamping bursts first loses motion at low FPS.
        for (v, d) in self
            .velocity
            .iter_mut()
            .zip([delta[0] as f32, -(delta[1] as f32)])
        {
            let target = d * sensitivity * 0.008 / seconds;
            *v += weight * (target - *v);
        }
        let length = self.velocity[0].hypot(self.velocity[1]);
        if length <= 0.001 {
            self.stick = [0.0; 2];
        } else {
            // Map small movements beyond the controller dead zone, retaining direction.
            let gain = (0.24 + 0.76 * length.min(1.0)) / length;
            self.stick = self.velocity.map(|v| v * gain);
        }
    }
}
/// The stand-in pad now: the file's keys and the mouse, with Darner's built-in keys beside
/// them ([`built_in_pad`]); `driving` as in [`file_pad`]. `None` while mouse and keyboard is off.
pub(super) fn sample(driving: bool) -> Option<PadState> {
    let b = config()?;
    let mut m = mouse();
    // The settings menu open or the window being moved: leave the cursor free.
    if crate::settings::menu_open() || DRAGGING.load(Relaxed) {
        *m = Mouse::default();
        *wheel() = Wheel::default();
        return Some(PadState::default());
    }
    let hwnd = unsafe { wm::GetForegroundWindow() };
    let mut pid = 0;
    unsafe { wm::GetWindowThreadProcessId(hwnd, &mut pid) };
    if hwnd.is_null() || pid != std::process::id() {
        *m = Mouse::default();
        *wheel() = Wheel::default();
        return Some(PadState::default());
    }
    if m.window != hwnd as usize {
        *m = Mouse {
            window: hwnd as usize,
            ..Default::default()
        };
    }
    let now = Instant::now();
    let elapsed = m
        .last
        .map_or(Duration::from_millis(8), |last| now.duration_since(last));
    if elapsed >= Duration::from_millis(8) {
        let displacement = recenter(hwnd, m.centered);
        let delta = if m.centered {
            displacement.unwrap_or_default()
        } else {
            [0, 0]
        };
        m.centered = displacement.is_some();
        m.update_look(delta, now, elapsed, b.sensitivity);
        m.last = Some(now);
    }
    static START: OnceLock<Instant> = OnceLock::new();
    let ms = now.duration_since(*START.get_or_init(|| now)).as_millis() as u64;
    let wheel_key = wheel().poll(ms);
    // Mouse buttons: the message pump's own record of them, beside the
    // asynchronous read. The poll runs on a worker that reads no messages,
    // so a queue-based read there proves nothing; the pump runs on the
    // title's thread and sees every down and up, so a press the 8 ms poll
    // races with is not lost and two triggers can be held at once.
    // Keyboard bindings keep the single read they had.
    // The letters the stand-in pad reads by their place (`larp_core::pad::LETTER_POSITIONS`)
    // count by their place here too, in the game window's layout: with the letter as the
    // layout prints it, forward on AZERTY was the key marked W, in the bottom row.
    let layout = {
        let thread = unsafe { wm::GetWindowThreadProcessId(hwnd, std::ptr::null_mut()) };
        unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout(thread) }
    };
    let held = |vk: u8| match vk {
        WHEEL_UP | WHEEL_DOWN => wheel_key == Some(vk),
        _ => {
            let vk = larp_core::pad::letter_in_layout(vk, |scan| unsafe {
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VSC_TO_VK, MapVirtualKeyExW};
                MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK, layout)
            });
            let down = (unsafe { GetAsyncKeyState(vk.into()) }) < 0;
            if is_mouse_button(vk) { down || latched(vk) } else { down }
        }
    };
    let file = file_pad(&b, &held, m.stick, driving);
    Some(super::with_keys(built_in_pad(&b, &held, driving), &file))
}

/// The pad the file's keys make of what is `held`, with the mouse's look (`stick`).
///
/// `driving` (the player in a vehicle's driver seat, [`super::seat`]) is Darner's rule for the
/// seat: forward and back are the right and left triggers (accelerate, brake) and push no
/// stick, and the mouse buttons the file has on the triggers are the shoulders instead, the
/// left button the right shoulder and the right button the left one.
fn file_pad(b: &Bindings, held: impl Fn(u8) -> bool, stick: [f32; 2], driving: bool) -> PadState {
    const LEFT_BUTTON: u8 = 1;
    const RIGHT_BUTTON: u8 = 2;
    let on = |keys: &[u8]| u8::from(keys.iter().copied().any(&held)) as f32;
    let axes = b.axes.each_ref().map(|keys| on(keys));
    let mut buttons = b.buttons.iter().filter(|(vk, _)| held(*vk)).fold(0, |v, (_, bit)| v | bit);
    let (mut left_trigger, mut right_trigger, mut left_y) = (axes[0], axes[1], axes[5] - axes[4]);
    if driving {
        let on_a_trigger = |vk: u8| b.axes[0].contains(&vk) || b.axes[1].contains(&vk);
        if on_a_trigger(RIGHT_BUTTON) && held(RIGHT_BUTTON) {
            buttons |= LEFT_SHOULDER;
        }
        if on_a_trigger(LEFT_BUTTON) && held(LEFT_BUTTON) {
            buttons |= RIGHT_SHOULDER;
        }
        let keys_on = |i: usize| {
            u8::from(b.axes[i].iter().copied().any(|vk| !matches!(vk, LEFT_BUTTON | RIGHT_BUTTON) && held(vk))) as f32
        };
        left_trigger = keys_on(0).max(axes[4]);
        right_trigger = keys_on(1).max(axes[5]);
        left_y = 0.0;
    }
    PadState {
        buttons,
        left_trigger,
        right_trigger,
        left_x: axes[3] - axes[2],
        left_y,
        // The look keys over the mouse while one is held.
        right_x: look(axes[7] - axes[6], stick[0]),
        right_y: look(axes[9] - axes[8], stick[1]),
    }
}

/// Darner's built-in keys, which stay beside the file's while mouse and keyboard is on
/// (Darner's `FALLBACK_BUTTONS` and `fallback_key`): a key the file binds does only what the
/// file says, every other key here keeps its button.
const BUILT_IN_BUTTONS: [(u8, u32); 20] = [
    (0x1B, MENU), // Esc
    (0x09, VIEW), // Tab
    (0x0D, A),    // Enter
    (0x08, B),    // Backspace
    (b'X', X),
    (b'Y', Y),
    (0x26, UP), // arrows
    (0x28, DOWN),
    (0x25, LEFT),
    (0x27, RIGHT),
    (b'Q', LEFT_SHOULDER),
    (b'E', RIGHT_SHOULDER),
    (b'F', LEFT_STICK),
    (b'H', RIGHT_STICK),
    (0x20, A),           // Space
    (b'R', B),           // reload, back
    (0xA0, LEFT_STICK),  // left Shift
    (0xA1, LEFT_STICK),  // right Shift
    (0xA2, RIGHT_STICK), // left Ctrl
    (0xA3, RIGHT_STICK), // right Ctrl
];

/// Whether a held key `held` is the key a binding names (`bound`): the same key, or the left
/// or right one of a binding to plain Shift, Ctrl or Alt (the keyboard is read by its left
/// and right keys).
fn same_key(bound: u8, held: u8) -> bool {
    bound == held || matches!((bound, held), (0x10, 0xA0 | 0xA1) | (0x11, 0xA2 | 0xA3) | (0x12, 0xA4 | 0xA5))
}

/// The pad Darner's built-in keys make of the keys that are `down` (by virtual key, left and
/// right modifiers apart), leaving out every key the file binds. `driving`: W and S are the
/// triggers, left Shift and left Ctrl push the left stick up and down, and Shift and Ctrl
/// press no stick.
fn built_in_pad(b: &Bindings, down: impl Fn(u8) -> bool, driving: bool) -> PadState {
    let bound = |vk: u8| {
        b.buttons.iter().any(|&(key, _)| same_key(key, vk)) || b.axes.iter().flatten().any(|&key| same_key(key, vk))
    };
    let raw = |vk: u8| u8::from(down(vk)) as f32;
    let on = |vk: u8| if bound(vk) { 0.0 } else { raw(vk) };
    let buttons = BUILT_IN_BUTTONS
        .iter()
        .filter(|&&(vk, _)| !(driving && matches!(vk, 0xA0..=0xA3)) && !bound(vk) && down(vk))
        .fold(0, |all, (_, bit)| all | bit);
    let (left_trigger, right_trigger, left_y) = if driving {
        (on(b'Z').max(on(b'S')), on(b'C').max(on(b'W')), raw(0xA0) - raw(0xA2))
    } else {
        (on(b'Z'), on(b'C'), on(b'W') - on(b'S'))
    };
    PadState {
        buttons,
        left_trigger,
        right_trigger,
        left_x: on(b'D') - on(b'A'),
        left_y,
        right_x: on(b'L') - on(b'J'),
        right_y: on(b'I') - on(b'K'),
    }
}


/// The right stick from the look keys (`keys`, -1 to 1) and the mouse: the keys while one is
/// held, the mouse otherwise.
fn look(keys: f32, mouse: f32) -> f32 {
    if keys != 0.0 { keys } else { mouse }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A pad of the default file and the keys in `down`.
    fn pads(down: &[u8], driving: bool) -> (PadState, PadState) {
        let b = parse(include_str!("bindings.ini")).unwrap();
        let held = |vk: u8| down.contains(&vk);
        (file_pad(&b, held, [0.0; 2], driving), built_in_pad(&b, held, driving))
    }
    #[test]
    fn built_in_keys_stay_beside_the_file() {
        let file = "A = Enter
Y = F
B = Ctrl
RT = Mouse1
LT = Mouse2
MoveUp = W
MoveDown = S
MoveLeft = A
MoveRight = D";
        let b = parse(file).unwrap();
        let pad = |down: &[u8], driving| built_in_pad(&b, |vk| down.contains(&vk), driving);
        // Keys the file leaves alone keep Darner's buttons.
        let on_foot = pad(&[b'E', 0xA0, b'Z', b'L', 0x20], false);
        assert_eq!(on_foot.buttons, RIGHT_SHOULDER | LEFT_STICK | A);
        assert_eq!((on_foot.left_trigger, on_foot.right_x), (1.0, 1.0));
        // Keys the file binds do only what the file says: F is Y, not the left stick's press;
        // Ctrl is B, by its left and right keys too; W, A, S, D push nothing here.
        let bound = pad(&[b'F', 0xA2, 0xA3, b'W', b'A'], false);
        assert_eq!(bound.buttons, 0);
        assert_eq!((bound.left_x, bound.left_y), (0.0, 0.0));
        // The driver's seat: Shift and Ctrl press no stick; left Shift and left Ctrl lean.
        let seat = pad(&[0xA0, 0xA1], true);
        assert_eq!(seat.buttons, 0);
        assert_eq!(seat.left_y, 1.0);
        assert_eq!(pad(&[0xA2], true).left_y, -1.0);
        // With no file key on forward and back, W and S are the triggers there.
        let bare = parse("A = Enter").unwrap();
        let driven = built_in_pad(&bare, |vk| vk == b'W', true);
        assert_eq!((driven.right_trigger, driven.left_trigger, driven.left_y), (1.0, 0.0, 0.0));
        let braked = built_in_pad(&bare, |vk| vk == b'S', true);
        assert_eq!((braked.right_trigger, braked.left_trigger), (0.0, 1.0));
        let walked = built_in_pad(&bare, |vk| vk == b'W', false);
        assert_eq!((walked.right_trigger, walked.left_y), (0.0, 1.0));
    }
    #[test]
    fn driving_keys_are_the_triggers_and_the_shoulders() {
        let b = parse("RT = Mouse1
LT = Mouse2, G
MoveUp = W
MoveDown = S
MoveLeft = A
MoveRight = D").unwrap();
        let pad = |down: &[u8], driving| file_pad(&b, |vk| down.contains(&vk), [0.5, 0.0], driving);
        let walk = pad(&[b'W', b'D', 1], false);
        assert_eq!((walk.left_x, walk.left_y, walk.right_trigger, walk.left_trigger), (1.0, 1.0, 1.0, 0.0));
        assert_eq!(walk.buttons, 0);
        // Forward accelerates, back brakes, steering stays on the stick, the mouse still looks.
        let drive = pad(&[b'W', b'D'], true);
        assert_eq!((drive.left_x, drive.left_y, drive.right_trigger, drive.left_trigger), (1.0, 0.0, 1.0, 0.0));
        assert_eq!(drive.right_x, 0.5);
        let brake = pad(&[b'S'], true);
        assert_eq!((brake.left_y, brake.right_trigger, brake.left_trigger), (0.0, 0.0, 1.0));
        // The mouse buttons are the shoulders there and pull no trigger; a key on a trigger still does.
        let shoot = pad(&[1, 2], true);
        assert_eq!(shoot.buttons, LEFT_SHOULDER | RIGHT_SHOULDER);
        assert_eq!((shoot.left_trigger, shoot.right_trigger), (0.0, 0.0));
        assert_eq!(pad(&[b'G'], true).left_trigger, 1.0);
        assert_eq!(pad(&[1], true).buttons, RIGHT_SHOULDER);
    }
    #[test]
    fn the_default_file_drives_as_darner_does() {
        let (file, built_in) = pads(&[b'W'], true);
        let pad = super::super::with_keys(built_in, &file);
        assert_eq!((pad.right_trigger, pad.left_y), (1.0, 0.0));
        let (file, built_in) = pads(&[b'W'], false);
        let pad = super::super::with_keys(built_in, &file);
        assert_eq!((pad.right_trigger, pad.left_y), (0.0, 1.0));
    }
    #[test]
    fn a_plain_modifier_binding_is_its_left_and_right_keys() {
        assert!(same_key(0x10, 0xA0) && same_key(0x10, 0xA1) && same_key(0x11, 0xA3) && same_key(0x12, 0xA4));
        assert!(same_key(b'E', b'E') && !same_key(0x10, 0xA2) && !same_key(0xA0, 0xA1));
    }
    #[test]
    fn prompts_name_the_bound_keys() {
        let b = parse("A = Shift, Enter\nRT = Mouse1\nMoveUp = W").unwrap();
        let keys = bound_controls(&b);
        let of = |control| keys.iter().find(|(c, _)| *c == control).map(|(_, k)| k.clone());
        assert_eq!(of(PadControl::A), Some(vec![16, 13]));
        assert_eq!(of(PadControl::RightTrigger), Some(vec![1]));
        assert_eq!(of(PadControl::LeftStickUp), Some(vec![b'W']));
        assert_eq!(of(PadControl::B), Some(vec![]));
        assert_eq!(of(PadControl::RightStickUp), None, "the mouse");
        let b = parse("LookUp = I").unwrap();
        let keys = bound_controls(&b);
        assert_eq!(keys.iter().find(|(c, _)| *c == PadControl::RightStickUp).map(|(_, k)| k.clone()), Some(vec![b'I']));
        assert_eq!(b.axes[9], [b'I']);
    }
    #[test]
    fn continuous_motion_and_release() {
        let mut m = Mouse::default();
        let start = Instant::now();
        let dt = Duration::from_millis(8);
        m.update_look([1, 0], start, dt, 0.135);
        assert!(m.stick[0] > 0.24);
        for i in 1..12 {
            m.update_look([20, -20], start + dt * i, dt, 0.135);
        }
        assert!((m.stick[0] - m.stick[1]).abs() < 0.001);
        assert!((m.stick[0].hypot(m.stick[1]) - 1.0).abs() < 0.001);
        m.update_look([0, 0], start + dt * 12, dt, 0.135);
        assert!(m.stick[0] > 0.0);
        m.update_look([0, 0], start + dt * 17, dt, 0.135);
        assert_eq!(m.stick, [0.0; 2]);
    }

    #[test]
    fn shipped_profile_maps_triggers_and_vehicle() {
        let b = parse(DEFAULT_FILE).unwrap();
        assert_eq!(b.axes[1], [1]);
        assert_eq!(b.axes[0], [2]);
        assert!(b.buttons.contains(&(b'F', Y)));
        assert!(parse("RT=NotAKey").is_err());
    }

    #[test]
    fn wheel_names_parse_and_bind() {
        let b = parse(
            "DpadUp = Up, WheelUp
DpadDown = wheeldown",
        )
        .unwrap();
        assert!(b.buttons.contains(&(WHEEL_UP, UP)));
        assert!(b.buttons.contains(&(WHEEL_DOWN, DOWN)));
        assert!(b.buttons.contains(&(38, UP)));
        // No real key is 0x0E or 0x0F.
        assert!(key("0x0E").is_some_and(|v| v == WHEEL_UP));
    }

    #[test]
    fn wheel_notch_is_one_pulse_then_gap() {
        let mut w = Wheel::default();
        w.scroll(120);
        assert_eq!(w.poll(1000), Some(WHEEL_UP));
        assert_eq!(w.poll(1069), Some(WHEEL_UP));
        assert_eq!(w.poll(1070), None);
        w.scroll(-240);
        // Two queued notches are two presses, with a gap between.
        assert_eq!(w.poll(1080), None);
        assert_eq!(w.poll(1110), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1179), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1180), None);
        assert_eq!(w.poll(1219), None);
        assert_eq!(w.poll(1220), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1290), None);
        assert_eq!(w.poll(2000), None);
    }

    #[test]
    fn wheel_fractions_add_up_and_reversal_drops_them() {
        let mut w = Wheel::default();
        w.scroll(60);
        assert_eq!(w.poll(0), None);
        w.scroll(60);
        assert_eq!(w.poll(0), Some(WHEEL_UP));
        let mut w = Wheel::default();
        w.scroll(100);
        w.scroll(-100);
        assert_eq!(w.poll(0), None);
        let mut w = Wheel::default();
        w.scroll(120 * 100);
        assert_eq!(w.queue.len(), WHEEL_QUEUE_MAX);
    }
}
