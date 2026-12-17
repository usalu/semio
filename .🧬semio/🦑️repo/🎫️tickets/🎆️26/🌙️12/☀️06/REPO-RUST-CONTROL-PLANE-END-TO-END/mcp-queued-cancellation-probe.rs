use semio_framework_repo_mcp::{contract_server, serve, CallToolResult, Config, Error, Limits, Schema, Server, Tool};
use std::{io, path::PathBuf, sync::Arc, thread, time::{Duration, Instant}};

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    if args[1] == "--event-log-unavailable" {
        let limits = Limits {
            max_events: args[2].to_str().unwrap().parse().unwrap(),
            max_handlers: 2,
            ..Limits::default()
        };
        let server = Arc::new(contract_server(limits).unwrap());
        assert_eq!(serve(&server, "fixture", io::stdin(), io::stdout()), Err(Error::Limit));
        assert_eq!(server.events().events().len(), limits.max_events);
        return;
    }
    let release = PathBuf::from(&args[1]);
    let limits = Limits {
        max_handlers: args[2].to_str().unwrap().parse().unwrap(),
        max_recent_ids: args[3].to_str().unwrap().parse().unwrap(),
        ..Limits::default()
    };
    let mut server = Server::new(Config {
        server_name: "test".into(), server_version: "1".into(), instructions: String::new(), limits,
    }).unwrap();
    server.register_tool(Tool {
        name: "work".into(), input_schema: Schema::object(Vec::new(), &[]), ..Tool::default()
    }, Box::new(move |context, _, progress| {
        progress.report(context, 1.0, None, "running").unwrap();
        let deadline = Instant::now() + Duration::from_secs(8);
        while !release.is_file() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        Ok(CallToolResult::default())
    })).unwrap();
    serve(&Arc::new(server), "fixture", io::stdin(), io::stdout()).unwrap();
}
