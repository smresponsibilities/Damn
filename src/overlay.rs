use crate::DamnVariant;
use std::io;
use std::time::Duration;

/// Configuration for the native full-screen storm.
#[derive(Debug, Clone)]
pub struct OverlayConfig {
    pub duration: Duration,
    pub interval: Duration,
    pub variant: DamnVariant,
    pub loud: Option<bool>,
    pub min_font_size: u32,
    pub max_font_size: u32,
    pub max_hits: usize,
    pub opaque: bool,
    pub click_through: bool,
    pub esc_to_exit: bool,
}
impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            duration: Duration::from_secs(10),
            interval: Duration::from_millis(300),
            variant: DamnVariant::Random,
            loud: None,
            min_font_size: 32,
            max_font_size: 170,
            max_hits: 48,
            opaque: false,
            click_through: true,
            esc_to_exit: true,
        }
    }
}
pub fn run_overlay(config: &OverlayConfig) -> io::Result<()> {
    if config.duration.is_zero() {
        return Ok(());
    }
    imp::run(config)
}
#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::cell::RefCell;
    use std::ptr::null;
    use std::time::Instant;
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
        fn CreateWindowExW(
            ex: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: isize,
            menu: isize,
            instance: isize,
            param: *const u8,
        ) -> isize;
        fn RegisterClassW(class: *const WndClass) -> u16;
        fn DefWindowProcW(hwnd: isize, msg: u32, w: usize, l: isize) -> isize;
        fn DestroyWindow(hwnd: isize) -> i32;
        fn PostQuitMessage(code: i32);
        fn InvalidateRect(hwnd: isize, rect: *const Rect, erase: i32) -> i32;
        fn UpdateWindow(hwnd: isize) -> i32;
        fn SetWindowPos(
            hwnd: isize,
            after: isize,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
        fn BeginPaint(hwnd: isize, ps: *mut PaintStruct) -> isize;
        fn EndPaint(hwnd: isize, ps: *const PaintStruct) -> i32;
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn SetLayeredWindowAttributes(hwnd: isize, key: u32, alpha: u8, flags: u32) -> i32;
        fn GetAsyncKeyState(key: i32) -> i16;
        fn PeekMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32, remove: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> isize;
        fn CreateCompatibleDC(hdc: isize) -> isize;
        fn DeleteDC(hdc: isize) -> i32;
        fn CreateCompatibleBitmap(hdc: isize, width: i32, height: i32) -> isize;
        fn BitBlt(
            dest: isize,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            src: isize,
            sx: i32,
            sy: i32,
            rop: u32,
        ) -> i32;
        fn DeleteObject(object: isize) -> i32;
        fn CreatePen(style: i32, width: i32, color: u32) -> isize;
        fn Ellipse(dc: isize, left: i32, top: i32, right: i32, bottom: i32) -> i32;
        fn GetStockObject(index: i32) -> isize;
        fn SetTextColor(dc: isize, color: u32) -> u32;
        fn SetBkMode(dc: isize, mode: i32) -> i32;
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike: u32,
            charset: u32,
            output: u32,
            clip: u32,
            quality: u32,
            pitch: u32,
            face: *const u16,
        ) -> isize;
        fn SelectObject(dc: isize, object: isize) -> isize;
        fn TextOutW(dc: isize, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn FillRect(dc: isize, rect: *const Rect, brush: isize) -> i32;
    }
    #[repr(C)]
    #[allow(dead_code)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    #[allow(dead_code)]
    struct PaintStruct {
        hdc: isize,
        erase: i32,
        rect: Rect,
        restore: i32,
        update: i32,
        reserved: [u8; 32],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }
    #[repr(C)]
    #[allow(dead_code)]
    struct WndClass {
        style: u32,
        proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
        extra: i32,
        window_extra: i32,
        instance: isize,
        icon: isize,
        cursor: isize,
        brush: isize,
        menu: *const u16,
        name: *const u16,
    }
    #[repr(C)]
    #[allow(dead_code)]
    struct Msg {
        hwnd: isize,
        message: u32,
        w: usize,
        l: isize,
        time: u32,
        x: i32,
        y: i32,
    }
    const COLOR_KEY: u32 = 0x00030102;
    const INK: u32 = 0x00ecf2f4;
    const RED: u32 = 0x00172eff;
    const ACID: u32 = 0x003dffe5;
    struct Hit {
        word: Vec<u16>,
        x: i32,
        y: i32,
        size: i32,
        rotation: i32,
        color: u32,
        stamp: bool,
        born: Instant,
    }
    struct OverlayState {
        hits: Vec<Hit>,
        config: OverlayConfig,
        last_spawn: Instant,
        width: i32,
        height: i32,
        sequence: usize,
    }
    thread_local! {
        static STATE: RefCell<Option<OverlayState>> = const { RefCell::new(None) };
    }
    fn spawn_hit(state: &mut OverlayState) {
        let n = state.sequence;
        let span = state
            .config
            .max_font_size
            .max(state.config.min_font_size)
            .max(12)
            - state
                .config
                .min_font_size
                .min(state.config.max_font_size)
                .max(12);
        let min = state
            .config
            .min_font_size
            .min(state.config.max_font_size)
            .max(12);
        let size = (min + ((n as u32).wrapping_mul(37) % (span + 1))) as i32;
        let word = crate::damn_variant(state.config.variant, state.config.loud.unwrap_or(true));
        let color = match n % 5 {
            0 => RED,
            1 => INK,
            2 => ACID,
            3 => INK,
            _ => RED,
        };
        let x = 24
            + ((n as i32).wrapping_mul(239).wrapping_add(71))
                .rem_euclid((state.width - 180).max(1));
        let y = 24
            + ((n as i32).wrapping_mul(151).wrapping_add(49))
                .rem_euclid((state.height - 150).max(1));
        state.hits.push(Hit {
            word: word.encode_utf16().collect(),
            x,
            y,
            size,
            rotation: ((n as i32 * 17) % 35 - 17) * 10,
            color,
            stamp: n % 7 == 2,
            born: Instant::now(),
        });
        let max_hits = state.config.max_hits.max(1);
        if state.hits.len() > max_hits {
            state.hits.drain(..state.hits.len() - max_hits);
        }
        state.sequence += 1;
        state.last_spawn = Instant::now();
    }
    unsafe fn paint_overlay(hwnd: isize) {
        let mut ps: PaintStruct = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        if dc == 0 {
            return;
        }
        STATE.with(|cell| {
            let borrowed = cell.borrow();
            if let Some(state) = borrowed.as_ref() {
                let mem = CreateCompatibleDC(dc);
                if mem != 0 {
                    let bitmap = CreateCompatibleBitmap(dc, state.width, state.height);
                    if bitmap != 0 {
                        let old_bitmap = SelectObject(mem, bitmap);
                        if old_bitmap != 0 {
                            let bg = CreateSolidBrush(if state.config.opaque {
                                0x000b0909
                            } else {
                                COLOR_KEY
                            });
                            if bg != 0 {
                                FillRect(
                                    mem,
                                    &Rect {
                                        left: 0,
                                        top: 0,
                                        right: state.width,
                                        bottom: state.height,
                                    },
                                    bg,
                                );
                                DeleteObject(bg);
                            }
                            SetBkMode(mem, 1);
                            let face = wide("Impact");
                            for hit in &state.hits {
                                let font = CreateFontW(
                                    -hit.size,
                                    0,
                                    hit.rotation,
                                    hit.rotation,
                                    900,
                                    0,
                                    0,
                                    0,
                                    1,
                                    0,
                                    0,
                                    if state.config.opaque { 4 } else { 3 },
                                    0,
                                    face.as_ptr(),
                                );
                                if font == 0 {
                                    continue;
                                }
                                let old_font = SelectObject(mem, font);
                                if old_font != 0 {
                                    if hit.stamp {
                                        let stamp = CreateSolidBrush(ACID);
                                        if stamp != 0 {
                                            FillRect(
                                                mem,
                                                &Rect {
                                                    left: hit.x - 6,
                                                    top: hit.y - 6,
                                                    right: hit.x + hit.size * 3,
                                                    bottom: hit.y + hit.size + 6,
                                                },
                                                stamp,
                                            );
                                            DeleteObject(stamp);
                                        }
                                        SetTextColor(mem, 0x000b0909);
                                    } else {
                                        SetTextColor(mem, hit.color);
                                    }
                                    TextOutW(
                                        mem,
                                        hit.x,
                                        hit.y,
                                        hit.word.as_ptr(),
                                        hit.word.len() as i32,
                                    );
                                    SelectObject(mem, old_font);
                                }
                                DeleteObject(font);
                                let elapsed = hit.born.elapsed().as_millis() as i32;
                                if elapsed < 320 {
                                    let radius = 12 + elapsed * 2 / 3;
                                    let pen = CreatePen(0, 3, hit.color);
                                    if pen != 0 {
                                        let old_pen = SelectObject(mem, pen);
                                        let hollow = GetStockObject(5);
                                        let old_brush = if hollow != 0 {
                                            SelectObject(mem, hollow)
                                        } else {
                                            0
                                        };
                                        Ellipse(
                                            mem,
                                            hit.x - radius,
                                            hit.y - radius,
                                            hit.x + radius,
                                            hit.y + radius,
                                        );
                                        if old_brush != 0 {
                                            SelectObject(mem, old_brush);
                                        }
                                        if old_pen != 0 {
                                            SelectObject(mem, old_pen);
                                        }
                                        DeleteObject(pen);
                                    }
                                }
                            }
                            BitBlt(dc, 0, 0, state.width, state.height, mem, 0, 0, 0x00cc0020);
                            SelectObject(mem, old_bitmap);
                        }
                        DeleteObject(bitmap);
                    }
                    DeleteDC(mem);
                }
            }
        });
        EndPaint(hwnd, &ps);
    }
    unsafe extern "system" fn proc(hwnd: isize, msg: u32, w: usize, l: isize) -> isize {
        match msg {
            0x000f => {
                paint_overlay(hwnd);
                0
            }
            0x0010 => {
                DestroyWindow(hwnd);
                0
            }
            0x0002 => {
                PostQuitMessage(0);
                0
            }
            0x0100 if w == 27 => {
                DestroyWindow(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    pub fn run(c: &OverlayConfig) -> io::Result<()> {
        unsafe {
            let instance = GetModuleHandleW(null());
            let name = wide("JustDamnOverlayWindow");
            let title = wide("just-damn");
            let class = WndClass {
                style: 0,
                proc,
                extra: 0,
                window_extra: 0,
                instance,
                icon: 0,
                cursor: 0,
                brush: 0,
                menu: null(),
                name: name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut ex = 0x00080008 | 0x00000080;
            if c.click_through {
                ex |= 0x00000020 | 0x08000000;
            }
            let width = GetSystemMetrics(0).max(1);
            let height = GetSystemMetrics(1).max(1);
            let hwnd = CreateWindowExW(
                ex,
                name.as_ptr(),
                title.as_ptr(),
                0x80000000,
                0,
                0,
                width,
                height,
                0,
                0,
                instance,
                null(),
            );
            if hwnd == 0 {
                return Err(io::Error::last_os_error());
            }
            let ok = if c.opaque {
                SetLayeredWindowAttributes(hwnd, 0, 255, 2)
            } else {
                SetLayeredWindowAttributes(hwnd, COLOR_KEY, 0, 1)
            };
            if ok == 0 {
                let err = io::Error::last_os_error();
                DestroyWindow(hwnd);
                return Err(err);
            }
            let started = Instant::now();
            STATE.with(|cell| {
                let mut state = OverlayState {
                    hits: Vec::new(),
                    config: c.clone(),
                    last_spawn: started,
                    width,
                    height,
                    sequence: 0,
                };
                spawn_hit(&mut state);
                *cell.borrow_mut() = Some(state);
            });
            SetWindowPos(
                hwnd,
                -1,
                0,
                0,
                width,
                height,
                0x0040 | if c.click_through { 0x0010 } else { 0 },
            );
            ShowWindow(hwnd, if c.click_through { 4 } else { 5 });
            InvalidateRect(hwnd, null(), 0);
            UpdateWindow(hwnd);
            let mut msg: Msg = std::mem::zeroed();
            while started.elapsed() < c.duration {
                while PeekMessageW(&mut msg, 0, 0, 0, 1) != 0 {
                    if msg.message == 0x0012 {
                        STATE.with(|cell| *cell.borrow_mut() = None);
                        return Ok(());
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                if c.esc_to_exit && GetAsyncKeyState(27) < 0 {
                    break;
                }
                let changed = STATE.with(|cell| {
                    let mut borrowed = cell.borrow_mut();
                    if let Some(state) = borrowed.as_mut() {
                        if state.last_spawn.elapsed() >= c.interval.max(Duration::from_millis(20)) {
                            spawn_hit(state);
                            return true;
                        }
                        return state
                            .hits
                            .iter()
                            .any(|h| h.born.elapsed() < Duration::from_millis(320));
                    }
                    false
                });
                if changed {
                    InvalidateRect(hwnd, null(), 0);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            DestroyWindow(hwnd);
            STATE.with(|cell| *cell.borrow_mut() = None);
        }
        Ok(())
    }
}
#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::*;
    use std::env;
    use std::io::{self, Write};
    use std::process::{Command, Stdio};

    const LINUX_OVERLAY_PY: &str = r###"
import ctypes, math, os, random, signal, sys, time
words = [line.strip() for line in sys.stdin if line.strip()] or ["DAMN"]
duration_ms = int(os.environ.get("JD_DURATION_MS", "10000"))
interval_ms = max(20, int(os.environ.get("JD_INTERVAL_MS", "300")))
min_size = max(12, int(os.environ.get("JD_MIN_SIZE", "32")))
max_size = max(min_size, int(os.environ.get("JD_MAX_SIZE", "170")))
max_hits = max(1, int(os.environ.get("JD_MAX_HITS", "48")))
opaque = os.environ.get("JD_OPAQUE", "0") == "1"
click_through = os.environ.get("JD_CLICK_THROUGH", "1") == "1"
esc_exit = os.environ.get("JD_ESC_EXIT", "1") == "1"
if duration_ms <= 0:
    sys.exit(0)

class X11EscPoller:
    def __init__(self):
        self.lib = None
        self.dpy = None
        self.keycode = 0
        self.buf = (ctypes.c_ubyte * 32)()
        if not esc_exit:
            return
        try:
            lib = ctypes.cdll.LoadLibrary("libX11.so.6")
            lib.XOpenDisplay.argtypes = [ctypes.c_char_p]
            lib.XOpenDisplay.restype = ctypes.c_void_p
            lib.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
            lib.XKeysymToKeycode.restype = ctypes.c_ubyte
            lib.XQueryKeymap.argtypes = [ctypes.c_void_p, ctypes.c_ubyte * 32]
            lib.XCloseDisplay.argtypes = [ctypes.c_void_p]
            dpy = lib.XOpenDisplay(None)
            if dpy:
                kc = lib.XKeysymToKeycode(dpy, 0xFF1B)
                if kc:
                    self.lib, self.dpy, self.keycode = lib, dpy, int(kc)
                else:
                    lib.XCloseDisplay(dpy)
        except OSError:
            pass

    def is_pressed(self):
        if not self.dpy:
            return False
        self.lib.XQueryKeymap(self.dpy, self.buf)
        return bool(self.buf[self.keycode >> 3] & (1 << (self.keycode & 7)))

    def close(self):
        if self.dpy:
            self.lib.XCloseDisplay(self.dpy)
            self.dpy = None

def load_gtk():
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_foreign("cairo")
    from gi.repository import Gtk, Gdk, GLib
    import cairo
    return Gtk, Gdk, GLib, cairo

def run_gtk(Gtk, Gdk, GLib, cairo):
    signal.signal(signal.SIGINT, lambda *_: Gtk.main_quit())
    signal.signal(signal.SIGTERM, lambda *_: Gtk.main_quit())
    win = Gtk.Window(type=Gtk.WindowType.TOPLEVEL)
    win.set_decorated(False)
    win.set_keep_above(True)
    win.set_skip_taskbar_hint(True)
    win.set_skip_pager_hint(True)
    win.set_app_paintable(True)
    if click_through:
        win.set_type_hint(Gdk.WindowTypeHint.NOTIFICATION)
        win.set_accept_focus(False)
        win.set_focus_on_map(False)
    screen = win.get_screen()
    visual = screen.get_rgba_visual()
    if visual and screen.is_composited():
        win.set_visual(visual)
    elif not opaque:
        sys.stderr.write("just-damn: display not composited; backdrop may be opaque\n")
    area = Gtk.DrawingArea()
    win.add(area)
    poller = X11EscPoller()
    hits = []
    start = time.monotonic()
    last_spawn = [0.0]
    index = [0]

    def apply_click_through(*_):
        if click_through:
            region = cairo.Region()
            win.input_shape_combine_region(region)
            gdk_win = win.get_window()
            if gdk_win is not None:
                gdk_win.input_shape_combine_region(region, 0, 0)
                if hasattr(gdk_win, "set_pass_through"):
                    gdk_win.set_pass_through(True)

    def on_draw(_widget, cr):
        cr.set_operator(cairo.OPERATOR_SOURCE)
        cr.set_source_rgba(0.035, 0.035, 0.043, 1.0 if opaque else 0.0)
        cr.paint()
        cr.set_operator(cairo.OPERATOR_OVER)
        now = time.monotonic()
        for word, x, y, size, angle, born in hits:
            age = now - born
            if age < 0.34:
                t = age / 0.34
                r = size * (0.28 + t * 1.15)
                cr.set_source_rgba(1.0, 0.18, 0.09, 0.85 * (1.0 - t))
                cr.set_line_width(max(1.5, 4.0 * (1.0 - t)))
                cr.arc(x, y, r, 0, math.tau)
                cr.stroke()
            cr.save()
            cr.translate(x, y)
            cr.rotate(angle)
            cr.select_font_face("Sans", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
            cr.set_font_size(size)
            ext = cr.text_extents(word)
            cr.set_source_rgba(1.0, 0.18, 0.09, 0.98)
            cr.move_to(-ext.width / 2 - ext.x_bearing, -ext.height / 2 - ext.y_bearing)
            cr.show_text(word)
            cr.restore()
        return False

    def tick():
        now = time.monotonic()
        if (now - start) * 1000 >= duration_ms or (esc_exit and poller.is_pressed()):
            Gtk.main_quit()
            return False
        alloc = area.get_allocation()
        if alloc.width > 0 and (not hits or (now - last_spawn[0]) * 1000 >= interval_ms):
            word = words[index[0] % len(words)]
            index[0] += 1
            cap = int(max(320, alloc.width) * 0.82 / max(3.6, len(word) * 0.48))
            size = random.randint(min_size, max(min_size, min(max_size, cap)))
            x = random.randint(0, max(1, alloc.width))
            y = random.randint(0, max(1, alloc.height))
            hits.append((word, x, y, size, math.radians(random.randint(-18, 18)), now))
            del hits[:-max_hits]
            last_spawn[0] = now
        area.queue_draw()
        return True

    area.connect("draw", on_draw)
    win.connect("realize", apply_click_through)
    win.connect("map-event", lambda *_: (apply_click_through(), False)[1])
    win.connect("key-press-event", lambda _w, ev: Gtk.main_quit() if esc_exit and ev.keyval == Gdk.KEY_Escape else None)
    win.connect("destroy", Gtk.main_quit)
    width, height = screen.get_width(), screen.get_height()
    if width > 0 and height > 0:
        win.set_default_size(width, height)
        win.resize(width, height)
        win.move(0, 0)
    else:
        win.fullscreen()
    win.show_all()
    apply_click_through()
    GLib.timeout_add(33, tick)
    try:
        Gtk.main()
    finally:
        poller.close()

def run_tk():
    import tkinter as tk
    sys.stderr.write("just-damn: GTK3 unavailable; Tk fallback blocks clicks and lacks per-pixel transparency\n")
    root = tk.Tk()
    root.attributes("-fullscreen", True)
    root.attributes("-topmost", True)
    root.configure(bg="#09090b")
    if not opaque:
        try:
            root.attributes("-alpha", 0.88)
        except tk.TclError:
            pass
    canvas = tk.Canvas(root, bg="#09090b", highlightthickness=0)
    canvas.pack(fill="both", expand=True)
    items = []
    index = [0]
    def spawn():
        word = words[index[0] % len(words)]
        index[0] += 1
        w, h = root.winfo_screenwidth(), root.winfo_screenheight()
        size = random.randint(min_size, max(min_size, min(max_size, int(w * 0.82 / max(3.6, len(word) * 0.55)))))
        item = canvas.create_text(random.randint(0, w), random.randint(0, h), text=word, fill="#ff2e17", font=("Sans", size, "bold"))
        items.append(item)
        if len(items) > max_hits:
            canvas.delete(items.pop(0))
        root.after(interval_ms, spawn)
    if esc_exit:
        root.bind("<Escape>", lambda _ev: root.destroy())
    signal.signal(signal.SIGINT, lambda *_: root.destroy())
    signal.signal(signal.SIGTERM, lambda *_: root.destroy())
    root.after(10, spawn)
    root.after(duration_ms, root.destroy)
    root.mainloop()

gtk_mods = None
gtk_init_err = None
try:
    gtk_mods = load_gtk()
except (ImportError, ValueError) as err:
    gtk_init_err = err
if gtk_mods is not None:
    run_gtk(*gtk_mods)
elif click_through:
    sys.stderr.write(
        f"just-damn: GTK3/Cairo overlay dependencies unavailable ({gtk_init_err}). "
        "Click-through overlays on Linux require python3-gi, python3-gi-cairo, and gir1.2-gtk-3.0 "
        "(Tkinter cannot provide click-through). Install those packages or rerun with --block-clicks.\n"
    )
    sys.exit(1)
else:
    run_tk()
"###;

    pub fn run(config: &OverlayConfig) -> io::Result<()> {
        if config.duration.is_zero() {
            return Ok(());
        }
        if env::var_os("DISPLAY").is_none() && env::var_os("WAYLAND_DISPLAY").is_none() {
            return Err(io::Error::other("no graphical display found; use --text"));
        }
        let words: String = (0..config.max_hits.max(32).min(600))
            .map(|_| crate::damn_variant(config.variant, config.loud.unwrap_or(true)))
            .collect::<Vec<_>>()
            .join("\n");
        let mut child = Command::new("python3")
            .args(["-c", LINUX_OVERLAY_PY])
            .env("JD_DURATION_MS", config.duration.as_millis().to_string())
            .env(
                "JD_INTERVAL_MS",
                config
                    .interval
                    .max(Duration::from_millis(20))
                    .as_millis()
                    .to_string(),
            )
            .env(
                "JD_MIN_SIZE",
                config
                    .min_font_size
                    .min(config.max_font_size)
                    .max(12)
                    .to_string(),
            )
            .env(
                "JD_MAX_SIZE",
                config
                    .min_font_size
                    .max(config.max_font_size)
                    .max(12)
                    .to_string(),
            )
            .env("JD_MAX_HITS", config.max_hits.max(1).to_string())
            .env("JD_OPAQUE", if config.opaque { "1" } else { "0" })
            .env(
                "JD_CLICK_THROUGH",
                if config.click_through { "1" } else { "0" },
            )
            .env("JD_ESC_EXIT", if config.esc_to_exit { "1" } else { "0" })
            .stdin(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(words.as_bytes());
        }
        let status = child.wait()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "Linux overlay exited with {status}"
            )))
        }
    }
}
#[cfg(target_os = "macos")]
mod imp {
    use super::OverlayConfig;
    use std::io;

    pub fn run(_: &OverlayConfig) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "full-screen overlay is not yet verified on macOS; use --text or --popup",
        ))
    }
}
#[cfg(not(any(unix, target_os = "windows")))]
mod imp {
    use super::*;
    pub fn run(_: &OverlayConfig) -> io::Result<()> {
        Err(io::Error::other("unsupported platform"))
    }
}
