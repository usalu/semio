//! 🪟️ Isolated Windows clipboard child: bounded UTF-16 validation and streaming UTF-8.
use std::io::{self, Write};

const ABSENT: u8 = 0;
const TEXT: u8 = 1;

fn invalid(message: &'static str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }

fn text_prefix(units: &[u16], maximum: usize) -> io::Result<&[u16]> {
    let end = units.iter().position(|unit| *unit == 0).ok_or_else(|| invalid("clipboard text has no terminator"))?;
    let text = &units[..end];
    let mut bytes = 0usize;
    for scalar in std::char::decode_utf16(text.iter().copied()) {
        let scalar = scalar.map_err(|_| invalid("clipboard text has malformed UTF-16"))?;
        bytes = bytes.checked_add(scalar.len_utf8()).ok_or_else(|| invalid("clipboard text length overflow"))?;
        if bytes > maximum { return Err(invalid("clipboard text exceeds the byte limit")); }
    }
    Ok(text)
}

fn write_text(output: &mut impl Write, units: Option<&[u16]>, maximum: usize) -> io::Result<()> {
    let Some(units) = units else { return output.write_all(&[ABSENT]); };
    let text = text_prefix(units, maximum)?;
    output.write_all(&[TEXT])?;
    let mut buffer = [0u8; 4096];
    let mut used = 0;
    let mut total = 0usize;
    let mut scalar_bytes = [0u8; 4];
    for scalar in std::char::decode_utf16(text.iter().copied()) {
        let scalar = scalar.map_err(|_| invalid("clipboard text changed during encoding"))?;
        let bytes = scalar.encode_utf8(&mut scalar_bytes).as_bytes();
        total = total.checked_add(bytes.len()).ok_or_else(|| invalid("clipboard text length overflow"))?;
        if total > maximum { return Err(invalid("clipboard text changed beyond the byte limit")); }
        if used + bytes.len() > buffer.len() { output.write_all(&buffer[..used])?; used = 0; }
        buffer[used..used + bytes.len()].copy_from_slice(bytes);
        used += bytes.len();
    }
    output.write_all(&buffer[..used])
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::ptr;

    type Handle = *mut c_void;
    const CF_UNICODETEXT: u32 = 13;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(window: Handle) -> i32;
        fn CloseClipboard() -> i32;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn GetClipboardData(format: u32) -> Handle;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalSize(memory: Handle) -> usize;
        fn GlobalLock(memory: Handle) -> *mut c_void;
        fn GlobalUnlock(memory: Handle) -> i32;
    }

    struct Clipboard;
    impl Drop for Clipboard { fn drop(&mut self) { unsafe { CloseClipboard(); } } }
    struct Lock(Handle);
    impl Drop for Lock { fn drop(&mut self) { unsafe { GlobalUnlock(self.0); } } }

    /// 📋️ Reads one Win32 clipboard response inside an already isolated helper process.
    pub fn write_clipboard_text(output: &mut impl Write, maximum: usize) -> io::Result<()> {
        if unsafe { OpenClipboard(ptr::null_mut()) } == 0 { return Err(io::Error::last_os_error()); }
        let _clipboard = Clipboard;
        if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) } == 0 { return write_text(output, None, maximum); }
        let memory = unsafe { GetClipboardData(CF_UNICODETEXT) };
        if memory.is_null() { return Err(io::Error::last_os_error()); }
        let bytes = unsafe { GlobalSize(memory) };
        let bound = maximum.checked_add(1).and_then(|length| length.checked_mul(2)).ok_or_else(|| invalid("clipboard size limit overflow"))?;
        if bytes == 0 || bytes % 2 != 0 || bytes > bound || bytes > isize::MAX as usize {
            return Err(invalid("clipboard memory extent is invalid or too large"));
        }
        let address = unsafe { GlobalLock(memory) };
        if address.is_null() { return Err(io::Error::last_os_error()); }
        let _lock = Lock(memory);
        let units = unsafe { std::slice::from_raw_parts(address.cast::<u16>(), bytes / 2) };
        write_text(output, Some(units), maximum)
    }
}

#[cfg(target_os = "windows")]
pub use platform::write_clipboard_text;

#[cfg(target_os = "windows")]
#[path = "🛬️port.rs"]
mod port;
#[cfg(target_os = "windows")]
pub use port::{clipboard_helper_available, configure_native_clipboard_helper, WindowsClipboardReadPort, WINDOWS_CLIPBOARD_READ_FLAG};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
