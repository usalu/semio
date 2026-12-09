//! 🐧️ TLS through the OpenSSL (or LibreSSL) of the machine, loaded at run time with `dlopen`/`dlsym`: nothing is linked, so a machine without the library only refuses `https` with `Error::Unavailable`; the system is the default on every unix but macOS and its symbols are those of OpenSSL 1.1, 3 and LibreSSL 3. The certificate chain and the host name (or IP address) are verified by the library, with the system roots (`SSL_CTX_set_default_verify_paths`) and the extra roots of `Trust`, which are anchors even when they are leaf certificates (`X509_V_FLAG_PARTIAL_CHAIN`, a pinned self-signed certificate).
//!
//! @see https://docs.openssl.org/3.0/man7/ossl-guide-tls-client-block/

use super::{certificates, Channel, Connector, Error, Trust, Wait};
use std::ffi::{c_char, c_int, c_long, c_void, CString};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::sync::OnceLock;
use std::time::Duration;

#[cfg_attr(all(target_os = "linux", target_env = "gnu"), link(name = "dl"))]
extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}

const LAZY: c_int = 1;
const WANT_READ: c_int = 2;
const WANT_WRITE: c_int = 3;
const ZERO_RETURN: c_int = 6;
const VERIFY_PEER: c_int = 1;
const SET_MIN_PROTO: c_int = 123;
const SET_HOST_NAME: c_int = 55;
const TLS_1_2: c_long = 0x0303;
const PARTIAL_CHAIN: std::ffi::c_ulong = 0x8_0000;

type Pointer = *mut c_void;

struct Api {
    ctx_new: unsafe extern "C" fn(Pointer) -> Pointer,
    ctx_free: unsafe extern "C" fn(Pointer),
    ctx_ctrl: unsafe extern "C" fn(Pointer, c_int, c_long, Pointer) -> c_long,
    ctx_verify: unsafe extern "C" fn(Pointer, c_int, Pointer),
    ctx_paths: unsafe extern "C" fn(Pointer) -> c_int,
    ctx_store: unsafe extern "C" fn(Pointer) -> Pointer,
    store_add: unsafe extern "C" fn(Pointer, Pointer) -> c_int,
    store_flags: unsafe extern "C" fn(Pointer, std::ffi::c_ulong) -> c_int,
    d2i_x509: unsafe extern "C" fn(*mut Pointer, *mut *const u8, c_long) -> Pointer,
    x509_free: unsafe extern "C" fn(Pointer),
    method: unsafe extern "C" fn() -> Pointer,
    new: unsafe extern "C" fn(Pointer) -> Pointer,
    free: unsafe extern "C" fn(Pointer),
    set_fd: unsafe extern "C" fn(Pointer, c_int) -> c_int,
    ctrl: unsafe extern "C" fn(Pointer, c_int, c_long, Pointer) -> c_long,
    set1_host: unsafe extern "C" fn(Pointer, *const c_char) -> c_int,
    get0_param: unsafe extern "C" fn(Pointer) -> Pointer,
    set1_ip_asc: unsafe extern "C" fn(Pointer, *const c_char) -> c_int,
    connect: unsafe extern "C" fn(Pointer) -> c_int,
    read: unsafe extern "C" fn(Pointer, *mut c_void, c_int) -> c_int,
    write: unsafe extern "C" fn(Pointer, *const c_void, c_int) -> c_int,
    error: unsafe extern "C" fn(Pointer, c_int) -> c_int,
    shutdown: unsafe extern "C" fn(Pointer) -> c_int,
    verify_result: unsafe extern "C" fn(Pointer) -> c_long,
    err_get: unsafe extern "C" fn() -> std::ffi::c_ulong,
    err_text: unsafe extern "C" fn(std::ffi::c_ulong, *mut c_char, usize),
}

/// 🐧️ An OpenSSL library found by file name.
pub struct OpenSsl { api: Api }

fn open(names: &[&str]) -> Option<Pointer> {
    names.iter().filter_map(|name| CString::new(*name).ok()).map(|name| {
        // SAFETY: the name is a valid C string; the handle is never closed (the library stays loaded).
        unsafe { dlopen(name.as_ptr(), LAZY) }
    }).find(|handle| !handle.is_null())
}

fn symbol<T: Copy>(libraries: &[Pointer], name: &str) -> Result<T, String> {
    let text = CString::new(name).map_err(|error| error.to_string())?;
    for library in libraries {
        // SAFETY: the handle is a loaded library and the name a valid C string; the pointer is reinterpreted as the function type of the documented prototype.
        let found = unsafe { dlsym(*library, text.as_ptr()) };
        if !found.is_null() && size_of::<T>() == size_of::<Pointer>() { return Ok(unsafe { std::mem::transmute_copy::<Pointer, T>(&found) }); }
    }
    Err(format!("symbol {name} not found"))
}

impl OpenSsl {
    /// 🐧️ Loads `libssl` and `libcrypto` under the first names that open.
    pub fn load(ssl_names: &[&str], crypto_names: &[&str]) -> Result<Self, String> {
        let ssl = open(ssl_names).ok_or_else(|| format!("none of {ssl_names:?} could be loaded"))?;
        let crypto = open(crypto_names).unwrap_or(ssl);
        let both = [ssl, crypto];
        Ok(Self { api: Api {
            ctx_new: symbol(&both, "SSL_CTX_new")?, ctx_free: symbol(&both, "SSL_CTX_free")?, ctx_ctrl: symbol(&both, "SSL_CTX_ctrl")?, ctx_verify: symbol(&both, "SSL_CTX_set_verify")?,
            ctx_paths: symbol(&both, "SSL_CTX_set_default_verify_paths")?, ctx_store: symbol(&both, "SSL_CTX_get_cert_store")?, store_add: symbol(&both, "X509_STORE_add_cert")?, store_flags: symbol(&both, "X509_STORE_set_flags")?,
            d2i_x509: symbol(&both, "d2i_X509")?, x509_free: symbol(&both, "X509_free")?, method: symbol(&both, "TLS_client_method")?, new: symbol(&both, "SSL_new")?, free: symbol(&both, "SSL_free")?,
            set_fd: symbol(&both, "SSL_set_fd")?, ctrl: symbol(&both, "SSL_ctrl")?, set1_host: symbol(&both, "SSL_set1_host")?, get0_param: symbol(&both, "SSL_get0_param")?,
            set1_ip_asc: symbol(&both, "X509_VERIFY_PARAM_set1_ip_asc")?, connect: symbol(&both, "SSL_connect")?, read: symbol(&both, "SSL_read")?, write: symbol(&both, "SSL_write")?,
            error: symbol(&both, "SSL_get_error")?, shutdown: symbol(&both, "SSL_shutdown")?, verify_result: symbol(&both, "SSL_get_verify_result")?, err_get: symbol(&both, "ERR_get_error")?, err_text: symbol(&both, "ERR_error_string_n")?,
        } })
    }

    fn reason(&self) -> String {
        // SAFETY: the error queue functions take no pointers but the buffer, valid for its size.
        unsafe {
            let code = (self.api.err_get)();
            let mut buffer = [0 as c_char; 256];
            (self.api.err_text)(code, buffer.as_mut_ptr(), 256);
            String::from_utf8_lossy(&buffer.iter().take_while(|byte| **byte != 0).map(|byte| *byte as u8).collect::<Vec<u8>>()).into_owned()
        }
    }
}

struct Session { library: &'static OpenSsl, context: Pointer, ssl: Pointer, tcp: TcpStream }

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: both objects were created by this library and are released once; the socket outlives them (field order).
        unsafe { (self.library.api.shutdown)(self.ssl); (self.library.api.free)(self.ssl); (self.library.api.ctx_free)(self.context) }
    }
}

impl OpenSsl {
    /// 🔌️ A connector over this library; it stays loaded for the life of the process.
    pub fn connector(self) -> &'static Self { Box::leak(Box::new(self)) }
}

impl Connector for &'static OpenSsl {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> {
        let library: &'static OpenSsl = *self;
        let api = &library.api;
        let failed = |text: String| Error::Handshake(text);
        tcp.set_write_timeout(Some(wait.left()?)).map_err(|error| failed(error.to_string()))?;
        tcp.set_read_timeout(Some(Duration::from_millis(50))).map_err(|error| failed(error.to_string()))?;
        let name = CString::new(host).map_err(|_| failed("host".to_owned()))?;
        let address = host.parse::<IpAddr>().is_ok();
        // SAFETY: every call passes pointers created by this library or valid C strings; objects are released by `Session` once it exists, and the context before it does not.
        unsafe {
            let context = (api.ctx_new)((api.method)());
            if context.is_null() { return Err(failed(library.reason())); }
            (api.ctx_ctrl)(context, SET_MIN_PROTO, TLS_1_2, std::ptr::null_mut());
            (api.ctx_verify)(context, VERIFY_PEER, std::ptr::null_mut());
            (api.ctx_paths)(context);
            let store = (api.ctx_store)(context);
            if !trust.roots_pem.is_empty() { (api.store_flags)(store, PARTIAL_CHAIN); }
            for der in trust.roots_pem.iter().flat_map(|pem| certificates(pem)) {
                let mut cursor = der.as_ptr();
                let certificate = (api.d2i_x509)(std::ptr::null_mut(), &mut cursor, der.len() as c_long);
                if !certificate.is_null() { (api.store_add)(store, certificate); (api.x509_free)(certificate); }
            }
            let ssl = (api.new)(context);
            if ssl.is_null() { (api.ctx_free)(context); return Err(failed(library.reason())); }
            let session = Session { library, context, ssl, tcp };
            let checked = if address { (api.set1_ip_asc)((api.get0_param)(ssl), name.as_ptr()) } else { (api.ctrl)(ssl, SET_HOST_NAME, 0, name.as_ptr() as Pointer) as c_int & (api.set1_host)(ssl, name.as_ptr()) };
            if checked != 1 || (api.set_fd)(ssl, session.tcp.as_raw_fd()) != 1 { return Err(failed("the session could not be set up".to_owned())); }
            loop {
                wait.left()?;
                let status = (api.connect)(ssl);
                if status == 1 { break; }
                match (api.error)(ssl, status) {
                    WANT_READ | WANT_WRITE => {}
                    code => {
                        let verdict = (api.verify_result)(ssl);
                        let reason = library.reason();
                        return Err(if verdict != 0 { Error::Untrusted(format!("verify result {verdict}: {reason}")) } else { Error::Handshake(format!("SSL_connect {code}: {reason}")) });
                    }
                }
            }
            Ok(Box::new(session))
        }
    }
}

impl Read for Session {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let api = &self.library.api;
        let length = c_int::try_from(buffer.len()).unwrap_or(c_int::MAX);
        // SAFETY: the buffer is valid for `length` bytes.
        let status = unsafe { (api.read)(self.ssl, buffer.as_mut_ptr().cast(), length) };
        if status > 0 { return Ok(status as usize); }
        // SAFETY: the object is valid.
        match unsafe { (api.error)(self.ssl, status) } {
            WANT_READ | WANT_WRITE => Err(ErrorKind::WouldBlock.into()),
            ZERO_RETURN => Ok(0),
            code => Err(io::Error::other(format!("SSL_read {code}: {}", self.library.reason()))),
        }
    }
}

impl Write for Session {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let api = &self.library.api;
        let length = c_int::try_from(buffer.len()).unwrap_or(c_int::MAX);
        loop {
            // SAFETY: the buffer is valid for `length` bytes; a retry after WANT_WRITE passes the same data, as the library asks.
            let status = unsafe { (api.write)(self.ssl, buffer.as_ptr().cast(), length) };
            if status > 0 { return Ok(status as usize); }
            // SAFETY: the object is valid.
            match unsafe { (api.error)(self.ssl, status) } {
                WANT_READ | WANT_WRITE => {}
                code => return Err(io::Error::other(format!("SSL_write {code}: {}", self.library.reason()))),
            }
        }
    }
    fn flush(&mut self) -> io::Result<()> { self.tcp.flush() }
}

impl Channel for Session {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> { self.tcp.set_read_timeout(timeout) }
}

static LOADED: OnceLock<Result<&'static OpenSsl, String>> = OnceLock::new();

/// 🐧️ The OpenSSL of the machine under its usual names, loaded once.
pub struct System;

impl Connector for System {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> {
        let loaded = LOADED.get_or_init(|| OpenSsl::load(
            &["libssl.so.3", "libssl.so.1.1", "libssl.so", "libssl.3.dylib", "libssl.dylib", "libssl.so.1.0.0"],
            &["libcrypto.so.3", "libcrypto.so.1.1", "libcrypto.so", "libcrypto.3.dylib", "libcrypto.dylib", "libcrypto.so.1.0.0"],
        ).map(OpenSsl::connector));
        match loaded { Ok(connector) => connector.connect(host, tcp, trust, wait), Err(text) => Err(Error::Unavailable(text.clone())) }
    }
}
