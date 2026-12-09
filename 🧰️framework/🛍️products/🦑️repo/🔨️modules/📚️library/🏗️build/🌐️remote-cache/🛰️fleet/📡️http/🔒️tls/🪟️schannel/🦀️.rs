//! 🪟️ TLS on windows through SChannel (`secur32`) with the certificate chain checked by CryptoAPI (`crypt32`, policy `CERT_CHAIN_POLICY_SSL`) for the host: the system roots first, then the extra roots of `Trust` as the only roots. UNTESTED on a windows host (type-checked with `--target x86_64-pc-windows-gnu` only).
//!
//! @see https://learn.microsoft.com/en-us/windows/win32/secauthn/using-schannel

use super::{certificates, Channel, Connector, Error, Trust, Wait};
use std::ffi::c_void;
use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

type Pointer = *mut c_void;
type Status = i32;

const OK: Status = 0;
const CONTINUE_NEEDED: Status = 0x0009_0312;
const CONTEXT_EXPIRED: Status = 0x0009_0317;
const INCOMPLETE_MESSAGE: Status = 0x8009_0318_u32 as i32;
const ISC_FLAGS: u32 = 0x4 | 0x8 | 0x10 | 0x100 | 0x8000 | 0x8_0000;
const ENCODING: u32 = 1 | 0x1_0000;

#[repr(C)]
#[derive(Clone, Copy)]
struct Handle { lower: usize, upper: usize }

#[repr(C)]
#[derive(Clone, Copy)]
struct Buffer { size: u32, kind: u32, data: *mut u8 }

#[repr(C)]
struct Description { version: u32, count: u32, buffers: *mut Buffer }

#[repr(C)]
struct Credential {
    version: u32, credentials: u32, certificates: Pointer, root: Pointer, mappers: u32, mapper_list: Pointer, algorithms: u32, algorithm_list: Pointer,
    protocols: u32, minimum_cipher: u32, maximum_cipher: u32, lifespan: u32, flags: u32, format: u32,
}

#[repr(C)]
struct Sizes { header: u32, trailer: u32, maximum: u32, buffers: u32, block: u32 }

#[repr(C)]
struct Certificate { encoding: u32, encoded: *mut u8, length: u32, info: Pointer, store: Pointer }

#[repr(C)]
struct UsageMatch { kind: u32, count: u32, identifiers: Pointer }

#[repr(C)]
struct ChainParameters { size: u32, usage: UsageMatch, policy: UsageMatch }

#[repr(C)]
struct EngineConfiguration {
    size: u32, restricted_root: Pointer, restricted_trust: Pointer, restricted_other: Pointer, additional_count: u32, additional: Pointer, flags: u32, retrieval_timeout: u32, cached: u32, modulus: u32,
    exclusive_root: Pointer, exclusive_people: Pointer, exclusive_flags: u32,
}

#[repr(C)]
struct PolicyParameters { size: u32, flags: u32, extra: Pointer }

#[repr(C)]
struct PolicyStatus { size: u32, error: u32, chain_index: i32, element_index: i32, extra: Pointer }

#[repr(C)]
struct SslPolicy { size: u32, auth_type: u32, checks: u32, server_name: *const u16 }

#[link(name = "secur32")]
extern "system" {
    fn AcquireCredentialsHandleW(principal: *const u16, package: *const u16, usage: u32, logon: Pointer, auth: *const Credential, key_function: Pointer, key_argument: Pointer, credential: *mut Handle, expiry: *mut i64) -> Status;
    fn InitializeSecurityContextW(credential: *mut Handle, context: *mut Handle, target: *const u16, flags: u32, reserved: u32, representation: u32, input: *mut Description, reserved_two: u32, new_context: *mut Handle, output: *mut Description, attributes: *mut u32, expiry: *mut i64) -> Status;
    fn EncryptMessage(context: *mut Handle, quality: u32, message: *mut Description, sequence: u32) -> Status;
    fn DecryptMessage(context: *mut Handle, message: *mut Description, sequence: u32, quality: *mut u32) -> Status;
    fn QueryContextAttributesW(context: *mut Handle, attribute: u32, buffer: Pointer) -> Status;
    fn DeleteSecurityContext(context: *mut Handle) -> Status;
    fn FreeCredentialsHandle(credential: *mut Handle) -> Status;
    fn FreeContextBuffer(buffer: Pointer) -> Status;
}

#[link(name = "crypt32")]
extern "system" {
    fn CertCreateCertificateContext(encoding: u32, bytes: *const u8, length: u32) -> *mut Certificate;
    fn CertFreeCertificateContext(certificate: *mut Certificate) -> i32;
    fn CertOpenStore(provider: *const u8, encoding: u32, provider_handle: usize, flags: u32, parameter: Pointer) -> Pointer;
    fn CertAddCertificateContextToStore(store: Pointer, certificate: *mut Certificate, disposition: u32, added: *mut *mut Certificate) -> i32;
    fn CertCloseStore(store: Pointer, flags: u32) -> i32;
    fn CertCreateCertificateChainEngine(configuration: *const EngineConfiguration, engine: *mut Pointer) -> i32;
    fn CertFreeCertificateChainEngine(engine: Pointer);
    fn CertGetCertificateChain(engine: Pointer, certificate: *mut Certificate, time: *const c_void, additional_store: Pointer, parameters: *const ChainParameters, flags: u32, reserved: Pointer, chain: *mut Pointer) -> i32;
    fn CertFreeCertificateChain(chain: Pointer);
    fn CertVerifyCertificateChainPolicy(policy: *const u8, chain: Pointer, parameters: *const PolicyParameters, status: *mut PolicyStatus) -> i32;
}

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(std::iter::once(0)).collect() }

fn verify(certificate: *mut Certificate, host: &str, engine: Pointer) -> Result<(), u32> {
    let name = wide(host);
    let parameters = ChainParameters { size: size_of::<ChainParameters>() as u32, usage: UsageMatch { kind: 0, count: 0, identifiers: std::ptr::null_mut() }, policy: UsageMatch { kind: 0, count: 0, identifiers: std::ptr::null_mut() } };
    let mut chain: Pointer = std::ptr::null_mut();
    // SAFETY: the certificate context is valid (its store holds the intermediates the server sent); the chain is freed below.
    unsafe {
        if CertGetCertificateChain(engine, certificate, std::ptr::null(), (*certificate).store, &parameters, 0, std::ptr::null_mut(), &mut chain) == 0 { return Err(1); }
        let mut extra = SslPolicy { size: size_of::<SslPolicy>() as u32, auth_type: 2, checks: 0, server_name: name.as_ptr() };
        let policy = PolicyParameters { size: size_of::<PolicyParameters>() as u32, flags: 0, extra: std::ptr::addr_of_mut!(extra).cast() };
        let mut status = PolicyStatus { size: size_of::<PolicyStatus>() as u32, error: 0, chain_index: 0, element_index: 0, extra: std::ptr::null_mut() };
        let called = CertVerifyCertificateChainPolicy(4 as *const u8, chain, &policy, &mut status);
        CertFreeCertificateChain(chain);
        if called != 0 && status.error == 0 { Ok(()) } else { Err(status.error) }
    }
}

fn check(certificate: *mut Certificate, host: &str, trust: &Trust) -> Result<(), Error> {
    let Err(system) = verify(certificate, host, std::ptr::null_mut()) else { return Ok(()) };
    let roots: Vec<Vec<u8>> = trust.roots_pem.iter().flat_map(|pem| certificates(pem)).collect();
    if roots.is_empty() { return Err(Error::Untrusted(format!("CryptoAPI error {system:#x}"))); }
    // SAFETY: the store, its certificates and the engine are created and released here; memory store provider is CERT_STORE_PROV_MEMORY (2).
    unsafe {
        let store = CertOpenStore(2 as *const u8, 0, 0, 0, std::ptr::null_mut());
        for der in &roots {
            let context = CertCreateCertificateContext(ENCODING, der.as_ptr(), der.len() as u32);
            if !context.is_null() { CertAddCertificateContextToStore(store, context, 2, std::ptr::null_mut()); CertFreeCertificateContext(context); }
        }
        let configuration = EngineConfiguration { size: size_of::<EngineConfiguration>() as u32, restricted_root: std::ptr::null_mut(), restricted_trust: std::ptr::null_mut(), restricted_other: std::ptr::null_mut(), additional_count: 0, additional: std::ptr::null_mut(), flags: 0, retrieval_timeout: 0, cached: 0, modulus: 0, exclusive_root: store, exclusive_people: std::ptr::null_mut(), exclusive_flags: 0 };
        let mut engine: Pointer = std::ptr::null_mut();
        let created = CertCreateCertificateChainEngine(&configuration, &mut engine);
        let verdict = if created == 0 { Err(2) } else { verify(certificate, host, engine) };
        if created != 0 { CertFreeCertificateChainEngine(engine); }
        CertCloseStore(store, 0);
        verdict.map_err(|code| Error::Untrusted(format!("CryptoAPI error {code:#x}")))
    }
}

/// 🪟️ The SChannel backend.
pub struct Schannel;

struct Session { tcp: TcpStream, credential: Handle, context: Handle, sizes: Sizes, pending: Vec<u8>, plain: Vec<u8>, ended: bool }

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: both handles were acquired by this session and are released once.
        unsafe { DeleteSecurityContext(&mut self.context); FreeCredentialsHandle(&mut self.credential); }
    }
}

fn pull(tcp: &mut TcpStream, into: &mut Vec<u8>) -> io::Result<usize> {
    let mut chunk = [0u8; 16384];
    let count = tcp.read(&mut chunk)?;
    into.extend_from_slice(&chunk[..count]);
    Ok(count)
}

impl Connector for Schannel {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> {
        let failed = |text: String| Error::Handshake(text);
        tcp.set_write_timeout(Some(wait.left()?)).map_err(|error| failed(error.to_string()))?;
        tcp.set_read_timeout(Some(Duration::from_millis(50))).map_err(|error| failed(error.to_string()))?;
        let package = wide("Microsoft Unified Security Protocol Provider");
        let credentials = Credential { version: 4, credentials: 0, certificates: std::ptr::null_mut(), root: std::ptr::null_mut(), mappers: 0, mapper_list: std::ptr::null_mut(), algorithms: 0, algorithm_list: std::ptr::null_mut(), protocols: 0, minimum_cipher: 0, maximum_cipher: 0, lifespan: 0, flags: 0x10 | 0x08, format: 0 };
        let mut credential = Handle { lower: 0, upper: 0 };
        let mut expiry = 0i64;
        // SAFETY: the package name and the credential description are valid for the call.
        let acquired = unsafe { AcquireCredentialsHandleW(std::ptr::null(), package.as_ptr(), 2, std::ptr::null_mut(), &credentials, std::ptr::null_mut(), std::ptr::null_mut(), &mut credential, &mut expiry) };
        if acquired != OK { return Err(Error::Unavailable(format!("AcquireCredentialsHandle {acquired:#x}"))); }
        let mut session = Session { tcp, credential, context: Handle { lower: 0, upper: 0 }, sizes: Sizes { header: 0, trailer: 0, maximum: 0, buffers: 0, block: 0 }, pending: Vec::new(), plain: Vec::new(), ended: false };
        let target = wide(host);
        let mut incoming: Vec<u8> = Vec::new();
        let mut started = false;
        loop {
            wait.left()?;
            let mut input = [Buffer { size: incoming.len() as u32, kind: 2, data: incoming.as_mut_ptr() }, Buffer { size: 0, kind: 0, data: std::ptr::null_mut() }];
            let mut output = [Buffer { size: 0, kind: 2, data: std::ptr::null_mut() }];
            let mut input_description = Description { version: 0, count: 2, buffers: input.as_mut_ptr() };
            let mut output_description = Description { version: 0, count: 1, buffers: output.as_mut_ptr() };
            let mut attributes = 0u32;
            let context_in: *mut Handle = if started { &mut session.context } else { std::ptr::null_mut() };
            let context_out: *mut Handle = &mut session.context;
            // SAFETY: the buffers describe memory that lives through the call; the output token is allocated by the library and freed below.
            let status = unsafe { InitializeSecurityContextW(&mut session.credential, context_in, target.as_ptr(), ISC_FLAGS, 0, 0, if started { &mut input_description } else { std::ptr::null_mut() }, 0, context_out, &mut output_description, &mut attributes, &mut expiry) };
            started = true;
            if !output[0].data.is_null() {
                let sent = if output[0].size > 0 { session.tcp.write_all(unsafe { std::slice::from_raw_parts(output[0].data, output[0].size as usize) }) } else { Ok(()) };
                // SAFETY: the token was allocated by the library.
                unsafe { FreeContextBuffer(output[0].data.cast()) };
                sent.map_err(|error| failed(error.to_string()))?;
            }
            match status {
                OK | CONTINUE_NEEDED => {
                    let extra = if input[1].kind == 5 { input[1].size as usize } else { 0 };
                    let keep = incoming.split_off(incoming.len() - extra);
                    incoming = keep;
                    if status == OK { session.pending = std::mem::take(&mut incoming); break; }
                }
                INCOMPLETE_MESSAGE => {}
                other => return Err(failed(format!("InitializeSecurityContext {other:#x}"))),
            }
            if (status == CONTINUE_NEEDED && incoming.is_empty()) || status == INCOMPLETE_MESSAGE {
                match pull(&mut session.tcp, &mut incoming) {
                    Ok(0) => return Err(failed("connection closed in the handshake".to_owned())),
                    Ok(_) => {}
                    Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                    Err(error) => return Err(failed(error.to_string())),
                }
            }
        }
        let mut remote: *mut Certificate = std::ptr::null_mut();
        // SAFETY: 4 = SECPKG_ATTR_STREAM_SIZES and 0x53 = SECPKG_ATTR_REMOTE_CERT_CONTEXT; the out structures match.
        unsafe {
            if QueryContextAttributesW(&mut session.context, 4, std::ptr::addr_of_mut!(session.sizes).cast()) != OK { return Err(failed("stream sizes".to_owned())); }
            if QueryContextAttributesW(&mut session.context, 0x53, std::ptr::addr_of_mut!(remote).cast()) != OK || remote.is_null() { return Err(Error::Untrusted("no certificate of the server".to_owned())); }
        }
        let verdict = check(remote, host, trust);
        // SAFETY: the context was returned by the query above.
        unsafe { CertFreeCertificateContext(remote) };
        verdict?;
        Ok(Box::new(session))
    }
}

impl Read for Session {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            if !self.plain.is_empty() {
                let count = buffer.len().min(self.plain.len());
                buffer[..count].copy_from_slice(&self.plain[..count]);
                self.plain.drain(..count);
                return Ok(count);
            }
            if self.ended { return Ok(0); }
            if !self.pending.is_empty() {
                let mut buffers = [Buffer { size: self.pending.len() as u32, kind: 1, data: self.pending.as_mut_ptr() }, Buffer { size: 0, kind: 0, data: std::ptr::null_mut() }, Buffer { size: 0, kind: 0, data: std::ptr::null_mut() }, Buffer { size: 0, kind: 0, data: std::ptr::null_mut() }];
                let mut description = Description { version: 0, count: 4, buffers: buffers.as_mut_ptr() };
                let mut quality = 0u32;
                // SAFETY: the first buffer is the received record bytes, decrypted in place.
                let status = unsafe { DecryptMessage(&mut self.context, &mut description, 0, &mut quality) };
                match status {
                    OK => {
                        if let Some(data) = buffers.iter().find(|part| part.kind == 1 && !part.data.is_null()) {
                            // SAFETY: the data buffer points into `pending`, which is not modified until it is copied.
                            self.plain.extend_from_slice(unsafe { std::slice::from_raw_parts(data.data, data.size as usize) });
                        }
                        let extra = buffers.iter().find(|part| part.kind == 5).map_or(0, |part| part.size as usize);
                        let keep = self.pending.split_off(self.pending.len() - extra);
                        self.pending = keep;
                        continue;
                    }
                    CONTEXT_EXPIRED => { self.ended = true; continue; }
                    INCOMPLETE_MESSAGE => {}
                    other => return Err(io::Error::other(format!("DecryptMessage {other:#x}"))),
                }
            }
            if pull(&mut self.tcp, &mut self.pending)? == 0 { return Err(ErrorKind::UnexpectedEof.into()); }
        }
    }
}

impl Write for Session {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let part = &data[..data.len().min(self.sizes.maximum as usize)];
        let mut message = vec![0u8; self.sizes.header as usize + part.len() + self.sizes.trailer as usize];
        message[self.sizes.header as usize..self.sizes.header as usize + part.len()].copy_from_slice(part);
        let base = message.as_mut_ptr();
        // SAFETY: the header, data and trailer buffers are consecutive parts of `message`.
        let status = unsafe {
            let mut buffers = [
                Buffer { size: self.sizes.header, kind: 7, data: base },
                Buffer { size: part.len() as u32, kind: 1, data: base.add(self.sizes.header as usize) },
                Buffer { size: self.sizes.trailer, kind: 6, data: base.add(self.sizes.header as usize + part.len()) },
                Buffer { size: 0, kind: 0, data: std::ptr::null_mut() },
            ];
            let mut description = Description { version: 0, count: 4, buffers: buffers.as_mut_ptr() };
            let status = EncryptMessage(&mut self.context, 0, &mut description, 0);
            message.truncate(buffers[0].size as usize + buffers[1].size as usize + buffers[2].size as usize);
            status
        };
        if status != OK { return Err(io::Error::other(format!("EncryptMessage {status:#x}"))); }
        self.tcp.write_all(&message)?;
        Ok(part.len())
    }
    fn flush(&mut self) -> io::Result<()> { self.tcp.flush() }
}

impl Channel for Session {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> { self.tcp.set_read_timeout(timeout) }
}
