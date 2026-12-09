//! 🍎️ TLS on macOS through the Secure Transport of Security.framework (`SSLContext`, TLS 1.2 and lower; the framework offers TLS 1.3 only through `Network.framework`, whose block based API does not fit a blocking stream). The certificate chain is evaluated by the system (`SecTrust`) for the host, with the extra roots of `Trust` as anchors besides the system roots.
//!
//! @see https://developer.apple.com/documentation/security/secure_transport

use super::{certificates, Channel, Connector, Error, Trust, Wait};
use std::ffi::c_void;
use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

type Ref = *const c_void;
type Status = i32;

const WOULD_BLOCK: Status = -9803;
const CLOSED_GRACEFUL: Status = -9805;
const SERVER_AUTH_COMPLETED: Status = -9841;
const IO_ERROR: Status = -36;
const UTF8: u32 = 0x0800_0100;
const TLS_1_2: i32 = 8;

type ReadFunction = extern "C" fn(*const c_void, *mut c_void, *mut usize) -> Status;
type WriteFunction = extern "C" fn(*const c_void, *const c_void, *mut usize) -> Status;

#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SSLCreateContext(allocator: Ref, side: i32, kind: i32) -> *mut c_void;
    fn SSLSetIOFuncs(context: *mut c_void, read: ReadFunction, write: WriteFunction) -> Status;
    fn SSLSetConnection(context: *mut c_void, connection: *const c_void) -> Status;
    fn SSLSetPeerDomainName(context: *mut c_void, name: *const u8, length: usize) -> Status;
    fn SSLSetSessionOption(context: *mut c_void, option: i32, value: u8) -> Status;
    fn SSLSetProtocolVersionMin(context: *mut c_void, version: i32) -> Status;
    fn SSLHandshake(context: *mut c_void) -> Status;
    fn SSLRead(context: *mut c_void, data: *mut c_void, length: usize, processed: *mut usize) -> Status;
    fn SSLWrite(context: *mut c_void, data: *const c_void, length: usize, processed: *mut usize) -> Status;
    fn SSLClose(context: *mut c_void) -> Status;
    fn SSLCopyPeerTrust(context: *mut c_void, trust: *mut Ref) -> Status;
    fn SecTrustSetAnchorCertificates(trust: Ref, anchors: Ref) -> Status;
    fn SecTrustSetAnchorCertificatesOnly(trust: Ref, only: u8) -> Status;
    fn SecTrustSetPolicies(trust: Ref, policies: Ref) -> Status;
    fn SecTrustEvaluateWithError(trust: Ref, error: *mut Ref) -> u8;
    fn SecPolicyCreateSSL(server: u8, hostname: Ref) -> Ref;
    fn SecCertificateCreateWithData(allocator: Ref, data: Ref) -> Ref;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFTypeArrayCallBacks: c_void;
    fn CFRelease(value: Ref);
    fn CFDataCreate(allocator: Ref, bytes: *const u8, length: isize) -> Ref;
    fn CFStringCreateWithBytes(allocator: Ref, bytes: *const u8, length: isize, encoding: u32, external: u8) -> Ref;
    fn CFArrayCreate(allocator: Ref, values: *const Ref, count: isize, callbacks: *const c_void) -> Ref;
    fn CFErrorCopyDescription(error: Ref) -> Ref;
    fn CFStringGetCString(string: Ref, buffer: *mut u8, size: isize, encoding: u32) -> u8;
}

struct Owned(Ref);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the reference is owned (created by a Create function) and released once.
        if !self.0.is_null() { unsafe { CFRelease(self.0) } }
    }
}

struct Wire { tcp: TcpStream }

extern "C" fn read_callback(connection: *const c_void, data: *mut c_void, length: *mut usize) -> Status {
    // SAFETY: `connection` is the `Wire` registered with SSLSetConnection and alive as long as the context; `data` is valid for `*length` bytes.
    let (wire, buffer) = unsafe { (&mut *(connection as *mut Wire), std::slice::from_raw_parts_mut(data.cast::<u8>(), *length)) };
    let wanted = buffer.len();
    let result = loop { match wire.tcp.read(buffer) { Err(error) if error.kind() == ErrorKind::Interrupted => {} other => break other } };
    let (count, status) = match result {
        Ok(0) if wanted > 0 => (0, CLOSED_GRACEFUL),
        Ok(count) if count < wanted => (count, WOULD_BLOCK),
        Ok(count) => (count, 0),
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => (0, WOULD_BLOCK),
        Err(_) => (0, IO_ERROR),
    };
    // SAFETY: `length` is a valid out parameter.
    unsafe { *length = count };
    status
}

extern "C" fn write_callback(connection: *const c_void, data: *const c_void, length: *mut usize) -> Status {
    // SAFETY: see `read_callback`.
    let (wire, buffer) = unsafe { (&mut *(connection as *mut Wire), std::slice::from_raw_parts(data.cast::<u8>(), *length)) };
    let result = loop { match wire.tcp.write(buffer) { Err(error) if error.kind() == ErrorKind::Interrupted => {} other => break other } };
    let (count, status) = match result {
        Ok(count) if count < buffer.len() => (count, WOULD_BLOCK),
        Ok(count) => (count, 0),
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => (0, WOULD_BLOCK),
        Err(_) => (0, IO_ERROR),
    };
    // SAFETY: `length` is a valid out parameter.
    unsafe { *length = count };
    status
}

/// 🍎️ The Secure Transport backend.
pub struct SecureTransport;

struct Session { context: *mut c_void, wire: Box<Wire>, deadline: Instant }

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the context was created by SSLCreateContext, is closed and released once, and the wire outlives it (field order).
        unsafe { SSLClose(self.context); CFRelease(self.context) }
    }
}

fn describe(error: Ref) -> String {
    if error.is_null() { return "unknown".to_owned(); }
    // SAFETY: the error is a valid CFError; the description is released after the copy.
    unsafe {
        let description = Owned(CFErrorCopyDescription(error));
        let mut buffer = [0u8; 256];
        if !description.0.is_null() && CFStringGetCString(description.0, buffer.as_mut_ptr(), 256, UTF8) != 0 {
            return String::from_utf8_lossy(&buffer[..buffer.iter().position(|byte| *byte == 0).unwrap_or(0)]).into_owned();
        }
    }
    "unknown".to_owned()
}

fn evaluate(context: *mut c_void, host: &str, trust: &Trust) -> Result<(), Error> {
    // SAFETY: every reference passed below is valid for the call and every created one is released by `Owned`.
    unsafe {
        let mut peer: Ref = std::ptr::null();
        if SSLCopyPeerTrust(context, &mut peer) != 0 || peer.is_null() { return Err(Error::Untrusted("no certificate of the server".to_owned())); }
        let peer = Owned(peer);
        let name = Owned(CFStringCreateWithBytes(std::ptr::null(), host.as_ptr(), host.len() as isize, UTF8, 0));
        let policy = Owned(SecPolicyCreateSSL(1, name.0));
        let policies = Owned(CFArrayCreate(std::ptr::null(), &policy.0, 1, std::ptr::addr_of!(kCFTypeArrayCallBacks)));
        SecTrustSetPolicies(peer.0, policies.0);
        let anchors: Vec<Owned> = trust.roots_pem.iter().flat_map(|pem| certificates(pem)).filter_map(|der| {
            let data = Owned(CFDataCreate(std::ptr::null(), der.as_ptr(), der.len() as isize));
            let certificate = SecCertificateCreateWithData(std::ptr::null(), data.0);
            (!certificate.is_null()).then(|| Owned(certificate))
        }).collect();
        if !anchors.is_empty() {
            let values: Vec<Ref> = anchors.iter().map(|anchor| anchor.0).collect();
            let list = Owned(CFArrayCreate(std::ptr::null(), values.as_ptr(), values.len() as isize, std::ptr::addr_of!(kCFTypeArrayCallBacks)));
            SecTrustSetAnchorCertificates(peer.0, list.0);
            SecTrustSetAnchorCertificatesOnly(peer.0, 0);
        }
        let mut error: Ref = std::ptr::null();
        if SecTrustEvaluateWithError(peer.0, &mut error) != 0 { return Ok(()); }
        let reason = describe(error);
        if !error.is_null() { CFRelease(error); }
        Err(Error::Untrusted(reason))
    }
}

impl Connector for SecureTransport {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> {
        let failed = |text: &str| Error::Handshake(text.to_owned());
        tcp.set_write_timeout(Some(wait.left()?)).map_err(|error| failed(&error.to_string()))?;
        tcp.set_read_timeout(Some(Duration::from_millis(50))).map_err(|error| failed(&error.to_string()))?;
        let wire = Box::new(Wire { tcp });
        // SAFETY: kSSLClientSide = 1 and kSSLStreamType = 0; the wire is boxed and kept in the session for the life of the context.
        let context = unsafe { SSLCreateContext(std::ptr::null(), 1, 0) };
        if context.is_null() { return Err(Error::Unavailable("SSLCreateContext".to_owned())); }
        let session = Session { context, wire, deadline: wait.deadline };
        let connection: *const Wire = &*session.wire;
        // SAFETY: the context is valid; the host bytes are valid for the call; option 0 is kSSLSessionOptionBreakOnServerAuth.
        let setup = unsafe {
            SSLSetIOFuncs(context, read_callback, write_callback)
                | SSLSetConnection(context, connection.cast())
                | SSLSetProtocolVersionMin(context, TLS_1_2)
                | SSLSetSessionOption(context, 0, 1)
                | SSLSetPeerDomainName(context, host.as_ptr(), host.len())
        };
        if setup != 0 { return Err(failed("the session could not be set up")); }
        loop {
            wait.left()?;
            // SAFETY: the context is configured.
            match unsafe { SSLHandshake(context) } {
                0 => break,
                SERVER_AUTH_COMPLETED => evaluate(context, host, trust)?,
                WOULD_BLOCK => {}
                status => return Err(Error::Handshake(format!("SSLHandshake {status}"))),
            }
        }
        Ok(Box::new(session))
    }
}

impl Read for Session {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut processed = 0usize;
        // SAFETY: the buffer is valid for its length.
        let status = unsafe { SSLRead(self.context, buffer.as_mut_ptr().cast(), buffer.len(), &mut processed) };
        match status {
            0 => Ok(processed),
            _ if processed > 0 && status == WOULD_BLOCK => Ok(processed),
            WOULD_BLOCK => Err(ErrorKind::WouldBlock.into()),
            CLOSED_GRACEFUL => Ok(processed),
            other => Err(io::Error::other(format!("SSLRead {other}"))),
        }
    }
}

impl Write for Session {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        loop {
            let mut processed = 0usize;
            // SAFETY: the buffer is valid for its length; a retry after errSSLWouldBlock passes the same data, as the framework asks.
            let status = unsafe { SSLWrite(self.context, buffer.as_ptr().cast(), buffer.len(), &mut processed) };
            match status {
                0 => return Ok(buffer.len()),
                WOULD_BLOCK if Instant::now() < self.deadline => {}
                WOULD_BLOCK => return Err(ErrorKind::TimedOut.into()),
                other => return Err(io::Error::other(format!("SSLWrite {other}"))),
            }
        }
    }
    fn flush(&mut self) -> io::Result<()> { self.wire.tcp.flush() }
}

impl Channel for Session {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> { self.wire.tcp.set_read_timeout(timeout) }
}
