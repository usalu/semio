use std::ffi::{CStr, c_char, c_int, c_void};
use std::io::{self, Write};
use std::mem::{MaybeUninit, size_of};
use std::ptr;

const MACH_TASK_BASIC_INFO: c_int = 20;
const RLIMIT_AS: c_int = 5;
const APPKIT_ADDRESS_SPACE_ALLOWANCE: u64 = 64 * 1024 * 1024;
const NS_UTF8_STRING_ENCODING: usize = 4;
pub(super) const ABSENT: u8 = 0;
pub(super) const TEXT: u8 = 1;

/// 📨 Enters the one-shot macOS clipboard child before the renderer starts.
pub const NATIVE_CLIPBOARD_READ_FLAG: &CStr = c"--native-clipboard-read";


type Object = *mut c_void;
type Selector = *mut c_void;

#[repr(C)]
struct MachTaskBasicInfo {
    virtual_size: u64,
    resident_size: u64,
    resident_size_max: u64,
    user_time: [i32; 2],
    system_time: [i32; 2],
    policy: i32,
    suspend_count: i32,
}

#[repr(C)]
struct ResourceLimit {
    current: u64,
    maximum: u64,
}

unsafe extern "C" {
    static mach_task_self_: u32;
    fn task_info(task: u32, kind: c_int, out: *mut c_int, count: *mut u32) -> c_int;
    fn setrlimit(resource: c_int, limit: *const ResourceLimit) -> c_int;
}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Object;
    fn sel_registerName(name: *const c_char) -> Selector;
    fn objc_msgSend();
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSPasteboardTypeString: Object;
}

fn install_clipboard_address_limit() -> io::Result<()> {
    let count = size_of::<MachTaskBasicInfo>() / size_of::<c_int>();
    let mut actual = count as u32;
    let mut info = MaybeUninit::<MachTaskBasicInfo>::uninit();
    let result = unsafe { task_info(mach_task_self_, MACH_TASK_BASIC_INFO, info.as_mut_ptr().cast(), &mut actual) };
    if result != 0 || actual as usize != count {
        return Err(io::Error::other("clipboard helper could not measure its address space"));
    }
    let baseline = unsafe { info.assume_init() }.virtual_size;
    let ceiling = baseline.checked_add(APPKIT_ADDRESS_SPACE_ALLOWANCE)
        .ok_or_else(|| io::Error::other("clipboard helper address limit overflow"))?;
    let limit = ResourceLimit { current: ceiling, maximum: ceiling };
    if unsafe { setrlimit(RLIMIT_AS, &limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

unsafe fn message<R>(object: Object, method: &CStr) -> R {
    let function: unsafe extern "C" fn(Object, Selector) -> R = unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    unsafe { function(object, sel_registerName(method.as_ptr())) }
}

unsafe fn message_with<A, R>(object: Object, method: &CStr, argument: A) -> R {
    let function: unsafe extern "C" fn(Object, Selector, A) -> R = unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    unsafe { function(object, sel_registerName(method.as_ptr()), argument) }
}

struct AutoreleasePool(Object);

impl AutoreleasePool {
    fn open() -> io::Result<Self> {
        let class = unsafe { objc_getClass(c"NSAutoreleasePool".as_ptr()) };
        let pool: Object = unsafe { message(class, c"new") };
        if pool.is_null() { return Err(io::Error::other("clipboard helper could not open its autorelease pool")); }
        Ok(Self(pool))
    }
}

impl Drop for AutoreleasePool {
    fn drop(&mut self) {
        unsafe { message::<()>(self.0, c"drain") }
    }
}

fn write_text_bytes(output: &mut impl Write, bytes: Option<&[u8]>, maximum: usize) -> io::Result<()> {
    match bytes {
        None => output.write_all(&[ABSENT]),
        Some(bytes) if bytes.len() <= maximum => {
            output.write_all(&[TEXT])?;
            output.write_all(bytes)
        }
        Some(_) => Err(io::Error::new(io::ErrorKind::InvalidData, "clipboard text exceeds the byte limit")),
    }
}

/// 📋 Writes a single typed text response from an isolated macOS helper process.
pub fn write_clipboard_text(output: &mut impl Write, maximum: usize) -> io::Result<()> {
    install_clipboard_address_limit()?;
    let _pool = AutoreleasePool::open()?;
    let class = unsafe { objc_getClass(c"NSPasteboard".as_ptr()) };
    let pasteboard: Object = unsafe { message(class, c"generalPasteboard") };
    if pasteboard.is_null() {
        return Err(io::Error::other("native pasteboard unavailable"));
    }
    let text: Object = unsafe { message_with(pasteboard, c"stringForType:", NSPasteboardTypeString) };
    if text.is_null() {
        return write_text_bytes(output, None, maximum);
    }
    let data: Object = unsafe { message_with(text, c"dataUsingEncoding:", NS_UTF8_STRING_ENCODING) };
    if data.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "native Clipboard text cannot be encoded as UTF-8"));
    }
    let length: usize = unsafe { message(data, c"length") };
    if length > maximum {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "clipboard text exceeds the byte limit"));
    }
    if length == 0 {
        return write_text_bytes(output, Some(&[]), maximum);
    }
    let address: *const u8 = unsafe { message(data, c"bytes") };
    if address == ptr::null() {
        return Err(io::Error::other("native Clipboard text returned no byte storage"));
    }
    write_text_bytes(output, Some(unsafe { std::slice::from_raw_parts(address, length) }), maximum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn text_wire_distinguishes_absent_empty_and_unicode_and_respects_the_cap() {
        let mut wire = Vec::new();
        write_text_bytes(&mut wire, None, 6).unwrap();
        assert_eq!(wire, [ABSENT]);
        wire.clear();
        write_text_bytes(&mut wire, Some(b""), 6).unwrap();
        assert_eq!(wire, [TEXT]);
        wire.clear();
        write_text_bytes(&mut wire, Some("é🧩".as_bytes()), 6).unwrap();
        assert_eq!(&wire, b"\x01\xc3\xa9\xf0\x9f\xa7\xa9");
        wire.clear();
        assert!(write_text_bytes(&mut wire, Some("é🧩a".as_bytes()), 6).is_err());
        assert!(wire.is_empty());
    }

    #[test]
    fn child_caps_address_space_after_exec_before_appkit_access() {
        const CHILD: &str = "SEMIO_LAYOUT_CLIPBOARD_CAP_FIXTURE";
        if std::env::var_os(CHILD).is_none() {
            let module = module_path!().split_once("::").map_or("tests", |(_, module)| module);
            let test = format!("{module}::child_caps_address_space_after_exec_before_appkit_access");
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &test])
                .env(CHILD, "1").status().unwrap();
            assert!(status.success());
            return;
        }

        unsafe extern "C" {
            fn mmap(address: *mut c_void, length: usize, protection: c_int, flags: c_int, fd: c_int, offset: i64) -> *mut c_void;
            fn munmap(address: *mut c_void, length: usize) -> c_int;
        }

        install_clipboard_address_limit().unwrap();
        let _pool = AutoreleasePool::open().unwrap();
        let class = unsafe { objc_getClass(c"NSString".as_ptr()) };
        let text: Object = unsafe { message_with(class, c"stringWithUTF8String:", c"é🧩".as_ptr()) };
        let data: Object = unsafe { message_with(text, c"dataUsingEncoding:", NS_UTF8_STRING_ENCODING) };
        let length: usize = unsafe { message(data, c"length") };
        assert_eq!(length, 6);

        let length = (APPKIT_ADDRESS_SPACE_ALLOWANCE * 2) as usize;
        let result = unsafe { mmap(ptr::null_mut(), length, 0, 0x1002, -1, 0) };
        let failed = result as usize == usize::MAX;
        if !failed { assert_eq!(unsafe { munmap(result, length) }, 0); }
        assert!(failed, "the native helper allows over-quota address mappings");
    }
}
