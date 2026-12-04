//! 🧪️ Attaches the production MCP build runner to an isolated worker fixture.
use semio_framework_repo_mcp::{register_build_tools, serve, Config, Error, Limits, Server};
use std::{io, path::PathBuf, sync::Arc};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let binary = PathBuf::from(args.next().expect("fixture worker command"));
    let root = PathBuf::from(args.next().expect("isolated root"));
    let mut server = Server::new(Config { server_name:"fleet-fixture".into(), server_version:"1".into(), instructions:String::new(), limits:Limits::default() }).unwrap();
    register_build_tools(&mut server, binary, root).unwrap();
    match serve(&Arc::new(server), "fixture", io::stdin(), io::stdout()) {
        Ok(()) | Err(Error::PeerDropped) => {},
        Err(error) => panic!("{error}"),
    }
}
