//! 🍎️ The macOS backend: one FSEvents stream on the canonical root, delivered on a private dispatch queue into a queue the daemon drains; trees the layout leaves out are excluded at the stream and the rest is filtered by the layout.
//! @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamsetexclusionpaths

use super::{Backend, Kind, Message};
use semio_framework_watch_policy::roots::Layout;
use std::{ffi::{c_char, c_void, CString}, fs, path::{Path, PathBuf}, sync::{Arc, Mutex}};

type Stream = *mut c_void;
type Callback = extern "C" fn(Stream, *mut c_void, usize, *mut c_void, *const u32, *const u64);

#[repr(C)]
struct Context { version: isize, info: *mut c_void, retain: *const c_void, release: *const c_void, describe: *const c_void }

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn FSEventStreamCreate(allocator: *const c_void, callback: Callback, context: *const Context, paths: *const c_void, since: u64, latency: f64, flags: u32) -> Stream;
    fn FSEventStreamSetExclusionPaths(stream: Stream, paths: *const c_void) -> u8;
    fn FSEventStreamSetDispatchQueue(stream: Stream, queue: *mut c_void);
    fn FSEventStreamStart(stream: Stream) -> u8;
    fn FSEventStreamStop(stream: Stream);
    fn FSEventStreamInvalidate(stream: Stream);
    fn FSEventStreamRelease(stream: Stream);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeArrayCallBacks: c_void;
    fn CFStringCreateWithCString(allocator: *const c_void, text: *const c_char, encoding: u32) -> *const c_void;
    fn CFArrayCreate(allocator: *const c_void, values: *const *const c_void, count: isize, callbacks: *const c_void) -> *const c_void;
    fn CFRelease(value: *const c_void);
}

unsafe extern "C" {
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> *mut c_void;
    fn dispatch_release(object: *mut c_void);
    fn dispatch_sync_f(queue: *mut c_void, context: *mut c_void, work: extern "C" fn(*mut c_void));
}

extern "C" fn nothing(_: *mut c_void) {}

const UTF8: u32 = 0x0800_0100;
const NO_DEFER: u32 = 0x2;
const WATCH_ROOT: u32 = 0x4;
const FILE_EVENTS: u32 = 0x10;
const MUST_SCAN: u32 = 0x1;
const USER_DROPPED: u32 = 0x2;
const KERNEL_DROPPED: u32 = 0x4;
const ROOT_CHANGED: u32 = 0x20;
const CREATED: u32 = 0x100;
const REMOVED: u32 = 0x200;
const RENAMED: u32 = 0x800;
const SINCE_NOW: u64 = u64::MAX;
const EXCLUSIONS: usize = 8;

/// 🔬️ What a test sees of the deliveries of one stream: how long each one is held, how many started and how many run.
#[cfg(test)]
#[derive(Default)]
pub struct Probe { pub hold_ms: std::sync::atomic::AtomicU64, pub started: std::sync::atomic::AtomicUsize, pub running: std::sync::atomic::AtomicUsize }

struct Shared { root: PathBuf, layout: Layout, queue: Mutex<Vec<Message>>, #[cfg(test)] probe: Arc<Probe> }

#[cfg(test)]
impl FsEvents {
    /// 🔬️ The probe of the deliveries, which outlives the stream.
    pub fn probe(&self) -> Arc<Probe> { unsafe { (*self.shared).probe.clone() } }
}

/// 🍎️ The FSEvents backend.
pub struct FsEvents { stream: Stream, queue: *mut c_void, shared: *const Shared }

unsafe impl Send for FsEvents {}

extern "C" fn deliver(_: Stream, info: *mut c_void, count: usize, paths: *mut c_void, flags: *const u32, _: *const u64) {
    let shared = unsafe { &*(info as *const Shared) };
    #[cfg(test)]
    let probe = shared.probe.clone();
    #[cfg(test)]
    {
        use std::sync::atomic::Ordering::SeqCst;
        probe.running.fetch_add(1, SeqCst);
        probe.started.fetch_add(1, SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(probe.hold_ms.load(SeqCst)));
    }
    let mut out = Vec::new();
    for index in 0..count {
        let (pointer, flag) = unsafe { (*(paths as *const *const c_char).add(index), *flags.add(index)) };
        if flag & (MUST_SCAN | USER_DROPPED | KERNEL_DROPPED | ROOT_CHANGED) != 0 { out.push(Message::Overflow); continue; }
        let text = unsafe { std::ffi::CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
        let Some(path) = super::relative(&shared.root, Path::new(&text)) else { continue };
        if !shared.layout.accepts(&path) { continue; }
        out.push(Message::Event { kind: if flag & (CREATED | REMOVED | RENAMED) != 0 { Kind::Rename } else { Kind::Change }, path });
    }
    if !out.is_empty() { if let Ok(mut queue) = shared.queue.lock() { queue.extend(out); } }
    #[cfg(test)]
    probe.running.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
}

fn strings(values: &[String]) -> *const c_void {
    unsafe {
        let items: Vec<*const c_void> = values.iter().map(|value| { let text = CString::new(value.as_str()).unwrap_or_default(); CFStringCreateWithCString(std::ptr::null(), text.as_ptr(), UTF8) }).collect();
        let array = CFArrayCreate(std::ptr::null(), items.as_ptr(), items.len() as isize, &raw const kCFTypeArrayCallBacks);
        for item in items { CFRelease(item); }
        array
    }
}

/// 🔓️ Opens and starts the stream on the canonical root.
pub fn open(root: &Path, layout: &Layout) -> Result<FsEvents, String> {
    let root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    let shared = Arc::into_raw(Arc::new(Shared { root: root.clone(), layout: layout.clone(), queue: Mutex::new(Vec::new()), #[cfg(test)] probe: Arc::default() }));
    let excluded: Vec<String> = layout.excluded.iter().map(|name| root.join(name)).filter(|path| path.is_dir()).take(EXCLUSIONS).map(|path| path.to_string_lossy().into_owned()).collect();
    unsafe {
        let roots = strings(&[root.to_string_lossy().into_owned()]);
        let context = Context { version: 0, info: shared as *mut c_void, retain: std::ptr::null(), release: std::ptr::null(), describe: std::ptr::null() };
        let stream = FSEventStreamCreate(std::ptr::null(), deliver, &context, roots, SINCE_NOW, 0.05, FILE_EVENTS | NO_DEFER | WATCH_ROOT);
        CFRelease(roots);
        if stream.is_null() { drop(Arc::from_raw(shared)); return Err("the event stream cannot be created".to_owned()); }
        if !excluded.is_empty() { let list = strings(&excluded); FSEventStreamSetExclusionPaths(stream, list); CFRelease(list); }
        let queue = dispatch_queue_create(c"semio.replica.watcher".as_ptr(), std::ptr::null());
        FSEventStreamSetDispatchQueue(stream, queue);
        if FSEventStreamStart(stream) == 0 { FSEventStreamInvalidate(stream); FSEventStreamRelease(stream); dispatch_release(queue); drop(Arc::from_raw(shared)); return Err("the event stream cannot be started".to_owned()); }
        Ok(FsEvents { stream, queue, shared })
    }
}

impl Backend for FsEvents {
    fn name(&self) -> &'static str { "fsevents" }
    fn drain(&mut self) -> Vec<Message> { unsafe { (*self.shared).queue.lock().map(|mut queue| std::mem::take(&mut *queue)).unwrap_or_default() } }
}

/// 🔒️ Closes the stream. Invalidating it starts no further delivery but does not wait for one that runs, so an empty turn of the serial queue is awaited before the memory of the deliveries is freed.
impl Drop for FsEvents {
    fn drop(&mut self) {
        unsafe {
            FSEventStreamStop(self.stream);
            FSEventStreamInvalidate(self.stream);
            dispatch_sync_f(self.queue, std::ptr::null_mut(), nothing);
            FSEventStreamRelease(self.stream);
            dispatch_release(self.queue);
            drop(Arc::from_raw(self.shared));
        }
    }
}
