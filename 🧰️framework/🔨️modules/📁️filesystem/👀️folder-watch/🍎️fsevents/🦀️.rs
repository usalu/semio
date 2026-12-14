//! 🍎️ macOS: one FSEvents stream per subject, delivered on its own dispatch queue so no thread is parked.

use super::{Sink, Subject};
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
    fn FSEventStreamSetDispatchQueue(stream: Object, queue: Object);
    fn FSEventStreamStart(stream: Object) -> u8;
    fn FSEventStreamStop(stream: Object);
    fn FSEventStreamInvalidate(stream: Object);
    fn FSEventStreamRelease(stream: Object);
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> Object;
    fn dispatch_queue_set_specific(queue: Object, key: *const c_void, context: *mut c_void, destructor: Option<extern "C" fn(*mut c_void)>);
    fn dispatch_get_specific(key: *const c_void) -> *mut c_void;
    fn dispatch_sync_f(queue: Object, context: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_async_f(queue: Object, context: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_release(object: Object);
}

const UTF8: u32 = 0x0800_0100;
const SINCE_NOW: u64 = u64::MAX;
const LATENCY_SECONDS: f64 = 0.05;
const NO_DEFER: u32 = 0x2;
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
    #[cfg(test)]
    let held = crate::probe::enter((0..count).any(|index| unsafe { CStr::from_ptr(*paths.add(index)) }.to_string_lossy().contains(crate::probe::MARK)));
    for index in 0..count {
        if unsafe { *flags.add(index) } & (MUST_SCAN_SUBDIRECTORIES | EVENTS_DROPPED) != 0 { sink.everything(); continue; }
        let path = unsafe { CStr::from_ptr(*paths.add(index)) };
        sink.path(Path::new(std::ffi::OsStr::from_bytes(path.to_bytes())));
    }
    #[cfg(test)]
    crate::probe::leave(held);
}

struct Stream { stream: Object, queue: Object, info: *const Sink }

unsafe impl Send for Stream {}

struct Parts { stream: Object, queue: Object, info: *const Sink }

static OWN_QUEUE: u8 = 0;

fn own_queue_key() -> *const c_void { (&raw const OWN_QUEUE).cast() }

extern "C" fn nothing(_: *mut c_void) {}

/// 🧹️ Frees what a delivery on `queue` may still read: the stream, the queue and the sink behind `info`; runs after the last block of the serial queue.
extern "C" fn finish(context: *mut c_void) {
    let parts = unsafe { Box::from_raw(context.cast::<Parts>()) };
    unsafe {
        FSEventStreamRelease(parts.stream);
        dispatch_release(parts.queue);
        drop(Arc::from_raw(parts.info));
    }
}

impl Drop for Stream {
    /// 🛑️ Stops the stream, then waits for the deliveries already queued (an awaited empty turn of the serial queue) before anything they read is freed. A drop on the queue itself, from inside a sink callback, cannot wait for itself: the freeing is queued behind the running delivery instead.
    fn drop(&mut self) {
        unsafe {
            FSEventStreamStop(self.stream);
            FSEventStreamInvalidate(self.stream);
            let parts = Box::into_raw(Box::new(Parts { stream: self.stream, queue: self.queue, info: self.info }));
            if dispatch_get_specific(own_queue_key()) == self.queue {
                dispatch_async_f(self.queue, parts.cast(), finish);
            } else {
                dispatch_sync_f(self.queue, std::ptr::null_mut(), nothing);
                finish(parts.cast());
            }
        }
    }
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
        let queue = dispatch_queue_create(label.as_ptr(), std::ptr::null());
        dispatch_queue_set_specific(queue, own_queue_key(), queue, None);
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
