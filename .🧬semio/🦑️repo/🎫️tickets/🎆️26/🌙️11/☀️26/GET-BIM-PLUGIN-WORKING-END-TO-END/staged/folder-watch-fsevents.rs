//! 🍎️ macOS: one FSEvents stream per subject, delivered on its own dispatch queue so no thread is parked.

use super::{unwatched, Sink, Subject};
use std::any::Any;
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::Arc;

type Object = *mut c_void;
type Callback = extern "C" fn(Object, *mut c_void, usize, *mut c_void, *const u32, *const u64);

#[repr(C)]
struct Context {
    version: isize,
    info: *mut c_void,
    retain: Option<extern "C" fn(*const c_void) -> *const c_void>,
    release: Option<extern "C" fn(*const c_void)>,
    description: *const c_void,
}

#[allow(non_upper_case_globals)]
#[link(name = "CoreServices", kind = "framework")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeArrayCallBacks: u8;
    fn CFStringCreateWithCString(allocator: Object, text: *const c_char, encoding: u32) -> Object;
    fn CFArrayCreate(allocator: Object, values: *const Object, count: isize, callbacks: *const u8) -> Object;
    fn CFRelease(value: *const c_void);
    fn FSEventStreamCreate(allocator: Object, callback: Callback, context: *const Context, paths: Object, since: u64, latency: f64, flags: u32) -> Object;
    fn FSEventStreamSetExclusionPaths(stream: Object, paths: Object) -> u8;
    fn FSEventStreamSetDispatchQueue(stream: Object, queue: Object);
    fn FSEventStreamStart(stream: Object) -> u8;
    fn FSEventStreamStop(stream: Object);
    fn FSEventStreamInvalidate(stream: Object);
    fn FSEventStreamRelease(stream: Object);
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> Object;
    fn dispatch_release(object: Object);
}

const UTF8: u32 = 0x0800_0100;
const SINCE_NOW: u64 = u64::MAX;
const LATENCY_SECONDS: f64 = 0.05;
const NO_DEFER: u32 = 0x2;
const MAXIMUM_EXCLUSIONS: usize = 8;
const CONSUMER: &str = "replica";
const FILE_EVENTS: u32 = 0x10;
const MUST_SCAN_SUBDIRECTORIES: u32 = 0x1;
const EVENTS_DROPPED: u32 = 0x2 | 0x4;

extern "C" fn retain(info: *const c_void) -> *const c_void {
    unsafe { Arc::increment_strong_count(info.cast::<Sink>()) };
    info
}

extern "C" fn release(info: *const c_void) { unsafe { Arc::decrement_strong_count(info.cast::<Sink>()) }; }

extern "C" fn deliver(_: Object, info: *mut c_void, count: usize, paths: *mut c_void, flags: *const u32, _: *const u64) {
    let sink = unsafe { &*info.cast::<Sink>() };
    let paths = paths.cast::<*const c_char>();
    for index in 0..count {
        if unsafe { *flags.add(index) } & (MUST_SCAN_SUBDIRECTORIES | EVENTS_DROPPED) != 0 { sink.everything(); continue; }
        let path = unsafe { CStr::from_ptr(*paths.add(index)) };
        sink.path(Path::new(std::ffi::OsStr::from_bytes(path.to_bytes())));
    }
}

struct Stream { stream: Object, queue: Object, info: *const Sink }

unsafe impl Send for Stream {}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            FSEventStreamStop(self.stream);
            FSEventStreamInvalidate(self.stream);
            FSEventStreamRelease(self.stream);
            dispatch_release(self.queue);
            drop(Arc::from_raw(self.info));
        }
    }
}

/// 🚫️ Tells fseventsd never to queue the events below the generated trees of the watch policy (`.cache` alone is 98 % of the events of a busy host): FSEvents filters by stream path, so a stream of the whole root would otherwise receive them all. At most eight paths, the policy order decides which.
unsafe fn exclude(stream: Object, subject: &Subject) {
    let paths: Vec<CString> = unwatched(&subject.path, CONSUMER).into_iter().take(MAXIMUM_EXCLUSIONS).filter_map(|path| CString::new(path.as_os_str().as_bytes()).ok()).collect();
    if paths.is_empty() { return; }
    let items: Vec<Object> = paths.iter().map(|path| CFStringCreateWithCString(std::ptr::null_mut(), path.as_ptr(), UTF8)).filter(|item| !item.is_null()).collect();
    let list = CFArrayCreate(std::ptr::null_mut(), items.as_ptr(), items.len() as isize, &raw const kCFTypeArrayCallBacks);
    for item in &items { CFRelease(*item); }
    if list.is_null() { return; }
    FSEventStreamSetExclusionPaths(stream, list);
    CFRelease(list);
}

pub(crate) fn start(subject: &Subject, sink: &Sink) -> Option<Box<dyn Any + Send>> {
    if !subject.path.is_dir() { return None; }
    let path = CString::new(subject.path.as_os_str().as_bytes()).ok()?;
    let label = CString::new("tech.semio.folder-watch").ok()?;
    unsafe {
        let text = CFStringCreateWithCString(std::ptr::null_mut(), path.as_ptr(), UTF8);
        if text.is_null() { return None; }
        let array = CFArrayCreate(std::ptr::null_mut(), &text, 1, &raw const kCFTypeArrayCallBacks);
        CFRelease(text);
        if array.is_null() { return None; }
        let info = Arc::into_raw(Arc::new(sink.clone()));
        let context = Context { version: 0, info: info.cast_mut().cast(), retain: Some(retain), release: Some(release), description: std::ptr::null() };
        let stream = FSEventStreamCreate(std::ptr::null_mut(), deliver, &context, array, SINCE_NOW, LATENCY_SECONDS, NO_DEFER | FILE_EVENTS);
        CFRelease(array);
        if stream.is_null() { drop(Arc::from_raw(info)); return None; }
        exclude(stream, subject);
        let queue = dispatch_queue_create(label.as_ptr(), std::ptr::null());
        FSEventStreamSetDispatchQueue(stream, queue);
        if FSEventStreamStart(stream) == 0 {
            FSEventStreamInvalidate(stream);
            FSEventStreamRelease(stream);
            dispatch_release(queue);
            drop(Arc::from_raw(info));
            return None;
        }
        Some(Box::new(Stream { stream, queue, info }))
    }
}
