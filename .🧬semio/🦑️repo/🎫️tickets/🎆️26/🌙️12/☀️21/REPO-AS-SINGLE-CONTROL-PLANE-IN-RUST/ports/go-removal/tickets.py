"""📮️ G4: ticket commands reach the coordinator's `/ticket/*` when one is configured, within a short bound, and again later from the outbox.

Usage / Aufruf: python3 -B tickets.py [--check | --apply | --overlay DIR]"""
from patch import MODULES, Patch

patch = Patch()
EVENTS = MODULES + "📡️events/"
TICKETS = MODULES + "🎫️tickets/"

client = EVENTS + "🔐️server-client/🦀️.rs"
patch.edit(client, "//#endregion 🔐️ServerClient", '''/// 📨️ One authenticated `POST` of a JSON body whose connect, write and read each end after `wait`; answers the status code.
pub(crate) fn post_url(url: &str, body: &[u8], wait: std::time::Duration) -> Result<u16, String> {
    let target = parse_target(url).filter(|target| !target.secure).ok_or_else(|| format!("unreachable coordinator address {url}"))?;
    let address = std::net::ToSocketAddrs::to_socket_addrs(&(target.host.as_str(), target.port)).map_err(|error| error.to_string())?.next().ok_or_else(|| "no address".to_string())?;
    let mut stream = TcpStream::connect_timeout(&address, wait).map_err(|error| error.to_string())?;
    let _ = stream.set_write_timeout(Some(wait));
    let _ = stream.set_read_timeout(Some(wait));
    let mut request = format!("POST {} HTTP/1.1\\\\r\\\\nHost: {}:{}\\\\r\\\\nContent-Type: application/json\\\\r\\\\nContent-Length: {}\\\\r\\\\nConnection: close\\\\r\\\\n", target.path, target.host, target.port, body.len());
    let token = server_token();
    if !token.is_empty() {
        request.push_str(&format!("Authorization: Bearer {token}\\\\r\\\\n"));
    }
    request.push_str("\\\\r\\\\n");
    stream.write_all(request.as_bytes()).and_then(|()| stream.write_all(body)).and_then(|()| stream.flush()).map_err(|error| error.to_string())?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).map_err(|error| error.to_string())?;
    String::from_utf8_lossy(&answer).split_whitespace().nth(1).and_then(|code| code.parse().ok()).ok_or_else(|| "malformed response".to_string())
}

//#endregion 🔐️ServerClient''')

emit = EVENTS + "📤️emit/🦀️.rs"
patch.cut(emit, r"        let Some\(target\) = parse_target\(&url\) else \{ return \};.*?let _ = stream\.read_to_end\(&mut discard\);\n", '''        let envelope = Event { kind: kind.to_string(), source: source.to_string(), payload: payload.clone() };
        let Ok(body) = serde_json::to_vec(&envelope) else { return };
        let _ = super::post_url(&url, &body, std::time::Duration::from_secs(1));
''')
patch.edit(emit, "use std::io::{Read, Write};\nuse std::net::TcpStream;\n", "")

lib = EVENTS + "🦀️.rs"
patch.edit(lib, "pub use server_client::{server_addr, server_token, server_whoami};", '''pub use server_client::{server_addr, server_token, server_whoami};
use server_client::post_url;
#[path = "📮️outbox/🦀️.rs"]
mod outbox;
pub use outbox::{deliver_ticket, flush, is_kept, queue, ticket_request};''')
patch.edit(lib, "mod tests;", '''mod tests;
#[cfg(test)]
#[path = "./🧪️tests/📮️ticket-outbox/🦀️.rs"]
mod outbox_tests;''')

ports = TICKETS + "⏰️ports/🦀️.rs"
patch.edit(ports, """    fn emit(&self, kind: &str, source: &str, payload: &str);
}""", """    fn emit(&self, kind: &str, source: &str, payload: &str);

    /// 🎫️ Emits one ticket lifecycle event of the repository whose meta directory is `meta_dir`.
    fn lifecycle(&self, _meta_dir: &str, kind: &str, source: &str, payload: &str) {
        self.emit(kind, source, payload);
    }
}""")
patch.edit(ports, """        semio_framework_repo_events::emit(kind, source, &value);
    }""", """        semio_framework_repo_events::emit(kind, source, &value);
    }

    fn lifecycle(&self, meta_dir: &str, kind: &str, source: &str, payload: &str) {
        self.emit(kind, source, payload);
        semio_framework_repo_events::deliver_ticket(meta_dir, kind, payload);
    }""")
patch.edit(TICKETS + "🔓️lifecycle/🦀️.rs", "        self.events.emit(kind, EVENT_SOURCE, &payload.to_string());\n", "        self.events.lifecycle(self.layout.repo_meta_dir(), kind, EVENT_SOURCE, &payload.to_string());\n")
patch.edit(EVENTS + "📦️packages/🦀️rust/Cargo.toml", "serde = { workspace = true }\n", 'semio-framework-repo-outcome = { path = "../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\nserde = { workspace = true }\n')
patch.edit("Cargo.lock", 'name = "semio-framework-repo-events"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-physical-lock",\n', 'name = "semio-framework-repo-events"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-physical-lock",\n "semio-framework-repo-outcome",\n')
patch.files("tickets")
patch.finish()
