//! 📦 Measure allocations in a real MCP resource read.
use semio_framework_repo_mcp::{repository_server, Limits, Profile, RecordingRepository, Resource, ResourceContent};
use std::sync::Arc;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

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
    let size: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut repo = repository_server(RecordingRepository::new(), Profile::Generic, Limits::default()).unwrap();
    let uri = "repo://allocation-probe";
    repo.register_resource(Resource { uri:uri.into(), name:"allocation".into(), title:String::new(), description:String::new(), mime_type:"text/plain".into() }, Box::new(move |_, uri, _| {
        Ok(vec![ResourceContent { uri:uri.into(), mime_type:"text/plain".into(), text:"x".repeat(size), blob:String::new() }])
    })).unwrap();
    let method = std::env::args().nth(2).unwrap_or_else(|| "resource".into());
    use semio_framework_repo_mcp::{Tool, Schema, Prompt, CallToolResult, GetPromptResult, Content};
    repo.register_tool(Tool { name:"probe".into(), input_schema:Schema { kind:"object".into(), ..Default::default() }, ..Default::default() }, Box::new(move |_, _, _| {
        let text = "x".repeat(size);
        let structured = format!("{{\"value\":\"{text}\"}}");
        Ok(CallToolResult { content:vec![Content { text, ..Content::text("") }], structured_content:Some(structured), ..Default::default() })
    })).unwrap();
    repo.register_prompt(Prompt { name:"probe".into(), title:String::new(), description:String::new(), arguments:vec![] }, Box::new(move |_, _, _| {
        Ok(GetPromptResult { description:String::new(), messages:vec![("user".into(),Content { text:"x".repeat(size), ..Content::text("") })] })
    })).unwrap();
    let session = Arc::new(repo).connect("probe",None).unwrap();
    session.dispatch(br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"probe","version":"1"}}}"#).unwrap();
    session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
    BYTES.store(0,Ordering::Relaxed);
    CALLS.store(0,Ordering::Relaxed);
    let request: &[u8] = match method.as_str() {
        "tool" => br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"probe"}}"#,
        "prompt" => br#"{"jsonrpc":"2.0","id":1,"method":"prompts/get","params":{"name":"probe"}}"#,
        "resource" => br#"{"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":"repo://allocation-probe"}}"#,
        _ => panic!("unknown method"),
    };
    let response=session.dispatch(request).unwrap().unwrap();
    let bytes=BYTES.load(Ordering::Relaxed);
    let calls=CALLS.load(Ordering::Relaxed);
    println!("{response}");
    eprintln!("{bytes} {calls}");
}
