//! 🖥️ Captures the actual X11 server peer for one winit-owned focused window.
use std::os::unix::net::{SocketAddr, UnixStream};
use super::focus::{X11FocusLease, X11FocusReader};

fn server_address(socket: &UnixStream) -> Option<SocketAddr> {
    let address = socket.peer_addr().ok()?;
    if address.as_pathname().is_some() { return Some(address); }
    #[cfg(target_os = "linux")]
    {
        use std::os::linux::net::SocketAddrExt;
        if address.as_abstract_name().is_some_and(|name| !name.is_empty()) { return Some(address); }
    }
    None
}

/// 🔒️ A server endpoint paired with the read-only authority of the window that supplied it.
#[derive(Clone)]
pub struct X11FocusedDisplay { reader: X11FocusReader, address: SocketAddr }
impl X11FocusedDisplay {
    /// 🎯️ Obtains the current acquisition of the originating window.
    pub fn lease(&self) -> Option<X11FocusLease> { self.reader.lease() }
    /// 🛂️ Borrows the actual socket address only while the same acquisition is still focused.
    pub fn server_for(&self, lease: X11FocusLease) -> Option<&SocketAddr> { self.reader.matches(lease).then_some(&self.address) }

    /// 🪟️ Captures the peer from a live winit Xlib or XCB display handle.
    ///
    /// # Safety
    /// The pointer must be the live display belonging to the same winit window as `reader`,
    /// and it must remain live until this function returns.
    #[cfg(target_os = "linux")]
    pub unsafe fn from_winit(reader: X11FocusReader, display: *mut std::ffi::c_void, xcb: bool) -> Option<Self> {
        use std::os::fd::BorrowedFd;
        if display.is_null() { return None; }
        let fd = unsafe { linux::connection_fd(display, xcb)? };
        if fd < 0 { return None; }
        let owned = unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned().ok()?;
        let socket = UnixStream::from(owned);
        let address = server_address(&socket)?;
        Some(Self { reader, address })
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{c_char, c_int, c_void};
    #[link(name = "dl")]
    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
    }
    pub(super) unsafe fn connection_fd(display: *mut c_void, xcb: bool) -> Option<c_int> {
        let library: &[u8] = if xcb { b"libxcb.so.1\0" } else { b"libX11.so.6\0" };
        let symbol: &[u8] = if xcb { b"xcb_get_file_descriptor\0" } else { b"XConnectionNumber\0" };
        let handle = unsafe { dlopen(library.as_ptr().cast(), 5) };
        if handle.is_null() { return None; }
        let address = unsafe { dlsym(handle, symbol.as_ptr().cast()) };
        let result = if address.is_null() { None } else {
            let get_fd: unsafe extern "C" fn(*mut c_void) -> c_int = unsafe { std::mem::transmute(address) };
            Some(unsafe { get_fd(display) })
        };
        unsafe { dlclose(handle); }
        result
    }
}

#[cfg(test)]
#[path = "🧪️tests/🖥️display.rs"]
mod tests;
