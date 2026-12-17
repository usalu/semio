use semio_framework_repo_mcp::{serve, CallToolResult, Config, Limits, Schema, Server, Tool};
use std::{io::{self, Write}, sync::Arc, thread, time::{Duration, Instant}};

struct FailReply {
    stdout: io::Stdout,
    prefix: String,
}

impl Write for FailReply {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.starts_with(self.prefix.as_bytes()) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.stdout.write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stdout.flush()
    }
}

fn main() {
    let failed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let writer = FailReply {
        stdout: io::stdout(), prefix: format!("{{\"jsonrpc\":\"2.0\",\"id\":{failed},"),
    };
    let mut server = Server::new(Config {
        server_name: "test".into(), server_version: "1".into(), instructions: String::new(),
        limits: Limits { max_handlers: 2, ..Limits::default() },
    }).unwrap();
    server.register_tool(Tool {
        name: "work".into(), input_schema: Schema::object(Vec::new(), &[]), ..Tool::default()
    }, Box::new(move |context, _, progress| {
        progress.report(context, 1.0, None, "running").unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while !context.is_cancelled() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        Ok(CallToolResult::default())
    })).unwrap();
    serve(&Arc::new(server), "fixture", io::stdin(), writer).unwrap();
}
