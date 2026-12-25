//! 🛜️ A mounted store whose server does not answer must never be touched: every file access then hangs in the kernel. The server is read from the mount table, never from the store, and probed with a time limit.
//! @see ./🧬️schema/🔣️.json
//! @see ./🟦️.ts
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

const PORTS: [(&str, u16); 4] = [("nfs", 2049), ("nfs4", 2049), ("smbfs", 445), ("cifs", 445)];
const CONNECT: Duration = Duration::from_millis(500);
/// 🕳️ The store root a process and its children get instead of an unreachable store: every access below it fails at once.
pub const UNREACHABLE_ROOT: &str = "/dev/null/semio-store-unreachable";

/// 🔎️ The server behind the network mount that holds `store`, from mount table lines of macOS (`mount`) or Linux (`/proc/mounts`).
pub fn mounted_server(store: &str, table: &str) -> Option<(String, u16)> {
    let (source, _, kind) = table.lines().filter_map(|line| {
        if let Some((source, rest)) = line.split_once(" on ") {
            let (point, options) = rest.rsplit_once(" (")?;
            Some((source, point, options.split([',', ')']).next()?))
        } else {
            let mut words = line.split(' ');
            Some((words.next()?, words.next()?, words.next()?))
        }
    }).filter(|(_, point, _)| store == *point || store.strip_prefix(point.trim_end_matches('/')).is_some_and(|rest| rest.starts_with('/'))).max_by_key(|(_, point, _)| point.len())?;
    let port = PORTS.iter().find(|(name, _)| *name == kind)?.1;
    let host = match source.strip_prefix("//") {
        Some(share) => { let host = share.split('/').next()?; host.rsplit('@').next()? }
        None => match source.strip_prefix('[') { Some(six) => six.split(']').next()?, None => source.split_once(':')?.0 },
    };
    Some((host.to_owned(), port))
}

/// ⏱️ Whether a TCP connection to the server opens within the limit.
pub fn answers(host: &str, port: u16) -> bool {
    (host, port).to_socket_addrs().is_ok_and(|mut addresses| addresses.any(|address| TcpStream::connect_timeout(&address, CONNECT).is_ok()))
}

fn table() -> String {
    if cfg!(target_os = "macos") { std::process::Command::new("/sbin/mount").output().map(|done| String::from_utf8_lossy(&done.stdout).into_owned()).unwrap_or_default() } else { std::fs::read_to_string("/proc/mounts").unwrap_or_default() }
}

/// 🛜️ The line to print when `store` is a network mount whose server does not answer, in the language asked for, else both.
pub fn refusal(store: &str, language: Option<&str>) -> Option<String> {
    let (host, port) = mounted_server(store, &table())?;
    if answers(&host, port) { return None; }
    let english = format!("[fleet] The server {host} of the mounted store {store} does not answer; this command runs without the store.");
    let german = format!("[fleet] Der Server {host} des eingehängten Speichers {store} antwortet nicht; dieser Befehl läuft ohne den Speicher.");
    Some(match language { Some("en") => english, Some("de") => german, _ => format!("{english} / {german}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_of_a_mount_is_read_like_the_shared_vectors() {
        for row in include_str!("🧪️tests/🧫️fixtures/mounts.tsv").lines() {
            let mut cells = row.split('\t');
            let (store, line, expected) = (cells.next().unwrap(), cells.next().unwrap(), cells.next().unwrap());
            assert_eq!(mounted_server(store, line).map_or_else(|| "-".to_owned(), |(host, port)| format!("{host} {port}")), expected, "{row}");
        }
    }

    #[test]
    fn a_listening_server_answers_and_a_closed_one_does_not() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(answers("127.0.0.1", port));
        drop(listener);
        assert!(!answers("127.0.0.1", port));
    }
}
