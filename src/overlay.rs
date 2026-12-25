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
    if config.duration.is_zero() { return Ok(()); }
    imp::run(config)
}
#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::ptr::null;
    use std::time::Instant;
    #[link(name="user32")]
    extern "system" {
        fn GetSystemMetrics(index:i32)->i32;
        fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:isize,menu:isize,instance:isize,param:*const u8)->isize;
        fn RegisterClassW(class:*const WndClass)->u16;
        fn DefWindowProcW(hwnd:isize,msg:u32,w:usize,l:isize)->isize;
        fn DestroyWindow(hwnd:isize)->i32;
        fn ShowWindow(hwnd:isize,cmd:i32)->i32;
        fn SetLayeredWindowAttributes(hwnd:isize,key:u32,alpha:u8,flags:u32)->i32;
        fn GetAsyncKeyState(key:i32)->i16;
        fn PeekMessageW(msg:*mut Msg,hwnd:isize,min:u32,max:u32,remove:u32)->i32;
        fn TranslateMessage(msg:*const Msg)->i32;
        fn DispatchMessageW(msg:*const Msg)->isize;
    }
    #[link(name="kernel32")]
    extern "system" { fn GetModuleHandleW(name:*const u16)->isize; }
    #[repr(C)] struct WndClass { style:u32,proc:unsafe extern "system" fn(isize,u32,usize,isize)->isize,extra:i32,window_extra:i32,instance:isize,icon:isize,cursor:isize,brush:isize,menu:*const u16,name:*const u16 }
    #[repr(C)] struct Msg { hwnd:isize,message:u32,w:usize,l:isize,time:u32,x:i32,y:i32 }
    unsafe extern "system" fn proc(hwnd:isize,msg:u32,w:usize,l:isize)->isize {
        if msg==0x0100 && w==27 { DestroyWindow(hwnd); return 0; }
        DefWindowProcW(hwnd,msg,w,l)
    }
    fn wide(s:&str)->Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
    pub fn run(c:&OverlayConfig)->io::Result<()> {
        unsafe {
            let instance=GetModuleHandleW(null());
            let name=wide("JustDamnOverlayWindow");
            let title=wide("just-damn");
            let class=WndClass {style:0,proc,extra:0,window_extra:0,instance,icon:0,cursor:0,brush:0,menu:null(),name:name.as_ptr()};
            if RegisterClassW(&class)==0 {return Err(io::Error::last_os_error());}
            let mut ex=0x00080008|0x00000080;
            if c.click_through {ex|=0x00000020|0x08000000;}
            let hwnd=CreateWindowExW(ex,name.as_ptr(),title.as_ptr(),0x80000000u32,0,0,GetSystemMetrics(0),GetSystemMetrics(1),0,0,instance,null());
            if hwnd==0 {return Err(io::Error::last_os_error());}
            if c.opaque {SetLayeredWindowAttributes(hwnd,0,255,2);} else {SetLayeredWindowAttributes(hwnd,0x010101,0,1);}
            if c.esc_to_exit {GetAsyncKeyState(27);}
            ShowWindow(hwnd,if c.click_through {4} else {5});
            let start=Instant::now();
            let mut msg:Msg=std::mem::zeroed();
            while start.elapsed()<c.duration {
                while PeekMessageW(&mut msg,0,0,0,1)!=0 {TranslateMessage(&msg);DispatchMessageW(&msg);}
                if c.esc_to_exit && GetAsyncKeyState(27)<0 {break;}
                std::thread::sleep(Duration::from_millis(33));
            }
            DestroyWindow(hwnd);
        }
        Ok(())
    }
}
#[cfg(all(unix,not(target_os="macos")))]
mod imp {
    use super::*;
    use std::env;
    use std::process::Command;
    pub fn run(c:&OverlayConfig)->io::Result<()> {
        if env::var_os("DISPLAY").is_none() && env::var_os("WAYLAND_DISPLAY").is_none() {
            return Err(io::Error::other("no graphical display found; use --text"));
        }
        let script=r#"
import os,sys,time,random
try:
 import gi
 gi.require_version("Gtk","3.0")
 from gi.repository import Gtk,GLib
 gi.require_foreign("cairo")
 import cairo
except (ImportError,ValueError) as e:
 sys.stderr.write("GTK3 unavailable: %s; install python3-gi and gir1.2-gtk-3.0\n"%e)
 sys.exit(1)
w=Gtk.Window()
w.set_decorated(False)
w.set_keep_above(True)
w.set_app_paintable(True)
w.set_default_size(w.get_screen().get_width(),w.get_screen().get_height())
w.move(0,0)
if os.environ.get("JD_CLICK")=="1":
 w.set_type_hint(__import__("gi").repository.Gdk.WindowTypeHint.NOTIFICATION)
 w.set_accept_focus(False)
 w.set_focus_on_map(False)
def shape(*args):
 if os.environ.get("JD_CLICK")=="1":
  w.input_shape_combine_region(cairo.Region())
  if w.get_window(): w.get_window().set_pass_through(True)
w.connect("realize",shape)
w.connect("map-event",lambda *a:(shape(),False)[1])
w.connect("destroy",Gtk.main_quit)
area=Gtk.DrawingArea()
w.add(area)
start=time.monotonic()
hits=[]
def draw(widget,cr):
 cr.set_operator(cairo.OPERATOR_SOURCE)
 cr.set_source_rgba(0.035,0.035,0.043,1 if os.environ.get("JD_OPAQUE")=="1" else 0)
 cr.paint()
 cr.set_operator(cairo.OPERATOR_OVER)
 for x,y,size,word in hits:
  cr.set_source_rgb(1,0.18,0.09)
  cr.select_font_face("Sans",0,1)
  cr.set_font_size(size)
  cr.move_to(x,y)
  cr.show_text(word)
 return False
area.connect("draw",draw)
def tick():
 if time.monotonic()-start>=float(os.environ["JD_DURATION"]): Gtk.main_quit();return False
 alloc=area.get_allocation()
 hits.append((random.randint(0,max(1,alloc.width)),random.randint(0,max(1,alloc.height)),random.randint(32,100),"DAMN"))
 del hits[:-int(os.environ["JD_HITS"])]
 area.queue_draw()
 return True
w.show_all()
shape()
GLib.timeout_add(int(os.environ["JD_INTERVAL"]),tick)
Gtk.main()
"#;
        let status=Command::new("python3").args(["-c",script])
            .env("JD_DURATION",c.duration.as_secs_f64().to_string())
            .env("JD_INTERVAL",c.interval.as_millis().max(30).to_string())
            .env("JD_HITS",c.max_hits.max(1).to_string())
            .env("JD_CLICK",if c.click_through {"1"} else {"0"})
            .env("JD_OPAQUE",if c.opaque {"1"} else {"0"}).status()?;
        if status.success(){Ok(())}else{Err(io::Error::other(format!("GTK overlay exited with {status}")))}
    }
}
#[cfg(target_os="macos")]
mod imp {
    use super::*;
    use std::process::Command;
    pub fn run(c:&OverlayConfig)->io::Result<()> {
        let script=r#"ObjC.import("AppKit");
function run(argv) {
 var app=$.NSApplication.sharedApplication;
 app.setActivationPolicy($.NSApplicationActivationPolicyAccessory);
 var wins=[];
 var screens=ObjC.unwrap($.NSScreen.screens)||[];
 for(var i=0;i<screens.length;i++){
  var frame=screens[i].frame;
  var w=$.NSWindow.alloc.initWithContentRectStyleMaskBackingDefer(frame,$.NSWindowStyleMaskBorderless,$.NSBackingStoreBuffered,false);
  w.setLevel($.NSScreenSaverWindowLevel);
  w.setOpaque(false);
  w.setBackgroundColor($.NSColor.clearColor);
  w.setIgnoresMouseEvents(argv[1]==="1");
  w.setCollectionBehavior($.NSWindowCollectionBehaviorCanJoinAllSpaces|$.NSWindowCollectionBehaviorFullScreenAuxiliary);
  w.orderFrontRegardless();
  wins.push(w);
 }
 var start=Date.now(),duration=Number(argv[0]);
 if(!Number.isFinite(duration)||duration<=0)return;
 while(Date.now()-start<duration){
  if($.CGEventSourceKeyState($.kCGEventSourceStateCombinedSessionState,53))break;
  $.NSRunLoop.currentRunLoop.runUntilDate($.NSDate.dateWithTimeIntervalSinceNow(0.033));
 }
 for(var j=0;j<wins.length;j++)wins[j].orderOut(null);
}"#;
        let status=Command::new("osascript").args(["-l","JavaScript","-e",script,"--",&c.duration.as_millis().to_string(),if c.click_through {"1"}else{"0"}]).status()?;
        if status.success(){Ok(())}else{Err(io::Error::other(format!("osascript exited with {status}")))}
    }
}
#[cfg(not(any(unix,target_os="windows")))]
mod imp {
    use super::*;
    pub fn run(_: &OverlayConfig)->io::Result<()> {Err(io::Error::other("unsupported platform"))}
}
