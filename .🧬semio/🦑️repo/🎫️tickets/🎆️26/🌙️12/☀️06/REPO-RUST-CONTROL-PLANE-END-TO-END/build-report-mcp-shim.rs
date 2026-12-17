//! 📚️ Test transport for the exact compiled repository MCP library.
use semio_framework_repo_mcp as mcp;
use std::io::BufRead;
use std::sync::Arc;

fn main() {
    let mut server = mcp::repository_server(mcp::RecordingRepository::new(), mcp::Profile::Generic, mcp::Limits::default()).unwrap();
    mcp::BuildSurface::embedded().unwrap()
        .register(&mut server, |_, _, _, _, _| panic!("the schema resource must not execute a tool"))
        .unwrap();
    let session = Arc::new(server).connect("build-report-schema", None).unwrap();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Some(response) = session.dispatch(line.as_bytes()).unwrap() {
            println!("{response}");
        }
    }
}
