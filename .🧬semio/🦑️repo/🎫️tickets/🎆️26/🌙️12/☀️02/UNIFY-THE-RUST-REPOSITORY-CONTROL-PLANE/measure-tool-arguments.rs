//! 📐 Counts allocations while a registered tool consumes a complete MCP request.
use semio_framework_repo_mcp::{sha256_hex, CallToolResult, Config, Content, Limits, Schema, Server, Tool};
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{self, Read};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Counter = Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { System.dealloc(ptr, layout) }
}

fn main() {
    let mut server = Server::new(Config { server_name:"arguments".into(), server_version:"1".into(),
        instructions:String::new(), limits:Limits::default() }).unwrap();
    server.register_tool(Tool { name:"probe".into(), input_schema:Schema::object(Vec::new(), &[]),
        ..Default::default() }, Box::new(|_, params, _| {
        let digest = sha256_hex(params.arguments.to_string().as_bytes());
        Ok(CallToolResult { content: vec![Content::text(&digest)], ..Default::default() })
    })).unwrap();
    let session = Arc::new(server).connect("probe",None).unwrap();
    session.dispatch(br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"probe","version":"1"}}}"#).unwrap();
    session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    CALLS.store(0, Ordering::Relaxed);
    BYTES.store(0, Ordering::Relaxed);
    let response = session.dispatch(&input).unwrap().unwrap();
    let calls = CALLS.load(Ordering::Relaxed);
    let bytes = BYTES.load(Ordering::Relaxed);
    println!("{response}");
    eprintln!("{calls} {bytes}");
}
