//! 🍎️ macOS: the FSEvents history of the volume, replayed by event id.

use super::{Change, Cursor, Replay};
use std::ffi::{c_char, c_void, CStr};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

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

#[repr(C)]
struct UuidBytes([u8; 16]);

#[allow(non_upper_case_globals)]
#[link(name = "CoreServices", kind = "framework")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeArrayCallBacks: u8;
    fn CFStringCreateWithCString(allocator: Object, text: *const c_char, encoding: u32) -> Object;
    fn CFArrayCreate(allocator: Object, values: *const Object, count: isize, callbacks: *const u8) -> Object;
    fn CFRelease(value: *const c_void);
    fn CFUUIDGetUUIDBytes(uuid: Object) -> UuidBytes;
    fn FSEventsGetCurrentEventId() -> u64;
    fn FSEventsCopyUUIDForDevice(device: i32) -> Object;
    fn FSEventStreamCreate(allocator: Object, callback: Callback, context: *const Context, paths: Object, since: u64, latency: f64, flags: u32) -> Object;
    fn FSEventStreamSetDispatchQueue(stream: Object, queue: Object);
    fn FSEventStreamStart(stream: Object) -> u8;
    fn FSEventStreamStop(stream: Object);
    fn FSEventStreamInvalidate(stream: Object);
    fn FSEventStreamRelease(stream: Object);
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> Object;
    fn dispatch_sync_f(queue: Object, context: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_release(object: Object);
}

const UTF8: u32 = 0x0800_0100;
const NO_DEFER: u32 = 0x2;
const FILE_EVENTS: u32 = 0x10;
const MUST_SCAN: u32 = 0x1;
const DROPPED: u32 = 0x2 | 0x4 | 0x8;
const HISTORY_DONE: u32 = 0x10;
const ROOT_CHANGED: u32 = 0x20;
const MOUNTED: u32 = 0x40 | 0x80;
const CREATED: u32 = 0x100;
const RENAMED: u32 = 0x800;
const IS_DIRECTORY: u32 = 0x2_0000;

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    #[cfg(test)]
    marked: bool,
}

#[derive(Default)]
struct State {
    changes: Vec<Change>,
    everything: bool,
    done: bool,
}

extern "C" fn retain(info: *const c_void) -> *const c_void {
    unsafe { Arc::increment_strong_count(info.cast::<Shared>()) };
    info
}

extern "C" fn release(info: *const c_void) { unsafe { Arc::decrement_strong_count(info.cast::<Shared>()) }; }

extern "C" fn deliver(_: Object, info: *mut c_void, count: usize, paths: *mut c_void, flags: *const u32, _: *const u64) {
    let shared = unsafe { &*info.cast::<Shared>() };
    let paths = paths.cast::<*const c_char>();
    #[cfg(test)]
    let finishing = shared.marked && (0..count).any(|index| unsafe { *flags.add(index) } & HISTORY_DONE != 0);
    let mut state = shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for index in 0..count {
        let flag = unsafe { *flags.add(index) };
        if flag & HISTORY_DONE != 0 { state.done = true; continue; }
        if flag & (DROPPED | ROOT_CHANGED | MOUNTED) != 0 { state.everything = true; continue; }
        let path = unsafe { CStr::from_ptr(*paths.add(index)) };
        state.changes.push(Change {
            path: std::path::PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes())),
            folder: flag & IS_DIRECTORY != 0,
            appeared: flag & (CREATED | RENAMED) != 0,
            rescan: flag & MUST_SCAN != 0,
        });
    }
    drop(state);
    shared.wake.notify_all();
    #[cfg(test)]
    { let held = crate::probe::enter(finishing); crate::probe::leave(held); }
}

extern "C" fn nothing(_: *mut c_void) {}

fn volume(root: &Path) -> Option<String> {
    let device = std::fs::metadata(root).ok()?.dev();
    unsafe {
        let uuid = FSEventsCopyUUIDForDevice(device as i32);
        if uuid.is_null() { return None; }
        let bytes = CFUUIDGetUUIDBytes(uuid).0;
        CFRelease(uuid);
        Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

pub(crate) fn cursor(root: &Path, _: &Path) -> Option<Cursor> {
    let volume = volume(root)?;
    Some(Cursor { volume, id: unsafe { FSEventsGetCurrentEventId() } })
}

pub(crate) fn replay(root: &Path, since: &Cursor, _: &Path, patience: Duration) -> Option<Replay> {
    if volume(root)? != since.volume { return None; }
    let canonical = std::fs::canonicalize(root).ok()?;
    let path = std::ffi::CString::new(canonical.as_os_str().as_bytes()).ok()?;
    let label = std::ffi::CString::new("tech.semio.folder-history").ok()?;
    let shared = Arc::new(Shared { #[cfg(test)] marked: canonical.to_string_lossy().contains(crate::probe::MARK), ..Shared::default() });
    unsafe {
        let text = CFStringCreateWithCString(std::ptr::null_mut(), path.as_ptr(), UTF8);
        if text.is_null() { return None; }
        let array = CFArrayCreate(std::ptr::null_mut(), &text, 1, &raw const kCFTypeArrayCallBacks);
        CFRelease(text);
        if array.is_null() { return None; }
        let info = Arc::into_raw(Arc::clone(&shared));
        let context = Context { version: 0, info: info.cast_mut().cast(), retain: Some(retain), release: Some(release), description: std::ptr::null() };
        let stream = FSEventStreamCreate(std::ptr::null_mut(), deliver, &context, array, since.id, 0.01, NO_DEFER | FILE_EVENTS);
        CFRelease(array);
        if stream.is_null() { drop(Arc::from_raw(info)); return None; }
        let queue = dispatch_queue_create(label.as_ptr(), std::ptr::null());
        FSEventStreamSetDispatchQueue(stream, queue);
        let started = FSEventStreamStart(stream) != 0;
        let deadline = Instant::now() + patience;
        let mut state = shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while started && !state.done && !state.everything {
            let Some(left) = deadline.checked_duration_since(Instant::now()).filter(|left| !left.is_zero()) else { break };
            state = shared.wake.wait_timeout(state, left).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
        let (done, everything, changes) = (state.done, state.everything, std::mem::take(&mut state.changes));
        drop(state);
        FSEventStreamStop(stream);
        FSEventStreamInvalidate(stream);
        dispatch_sync_f(queue, std::ptr::null_mut(), nothing);
        FSEventStreamRelease(stream);
        dispatch_release(queue);
        drop(Arc::from_raw(info));
        let prefix = canonical.as_path();
        let changes = changes.into_iter().filter(|change| change.path.starts_with(prefix)).collect();
        (started && (done || everything)).then_some(Replay { changes, everything })
    }
}
