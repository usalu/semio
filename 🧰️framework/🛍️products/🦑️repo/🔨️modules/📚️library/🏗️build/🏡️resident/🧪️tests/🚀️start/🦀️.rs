//! 🧪️ Exercises warm confirmation against the shared resident start vectors.

use super::*;
use std::io::{BufRead, BufReader, Read, Write};

const IMPLEMENTATION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn response(row: &Value) -> Value {
    let mut reply = json!({"t":"service-status","id":1,"instance":"fixture","pid":7,"implementation":IMPLEMENTATION,
        "workspaces":[],"rssMb":10,"identity":{"implementation":IMPLEMENTATION,"root":"/work","state":"/state","tag":"abc","endpoint":"/endpoint"}});
    match row["fault"].as_str().unwrap() {
        "none" => (),
        "missing" => reply = Value::Null,
        "implementation" => reply["implementation"] = json!("other"),
        key @ ("root" | "state" | "tag" | "endpoint") => reply["identity"][key] = json!("other"),
        "pid" => reply["pid"] = json!(0),
        "workspaces" => reply["workspaces"] = Value::Null,
        "rss" => reply["rssMb"] = Value::Null,
        "id" => reply["id"] = json!(2),
        "instance" => reply["instance"] = json!(""),
        "kind" => reply["t"] = json!("welcome"),
        "identityImplementation" => reply["identity"]["implementation"] = json!("other"),
        "unsafePid" => reply["pid"] = json!(9_007_199_254_740_992u64),
        "fractionalPid" => reply["pid"] = json!(1.5),
        _ => unreachable!(),
    }
    reply
}

#[test]
fn start_checks_the_same_status_facts_as_the_existing_owner() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let reply = response(row);
        let fields = started(&reply, IMPLEMENTATION, "/work", "/state", "abc", "/endpoint");
        assert_eq!(fields.is_some(), row["success"].as_bool().unwrap(), "{row}");
        if let Some(fields) = fields {
            assert_eq!(fields, [("pid", json!(7)), ("workspaces", json!(0)), ("megabytes", json!(10))]);
            assert!(text("en", "host-started", &fields).contains("7"));
            assert_ne!(text("en", "host-started", &fields), text("de", "host-started", &fields));
        }
    }
}

#[test]
fn start_routes_only_the_exact_command_and_supported_locale() {
    let cases: Value = serde_json::from_str(include_str!("warm-route.json")).unwrap();
    for row in cases["arguments"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        assert_eq!(arguments(&args), row["native"].as_bool().unwrap(), "{row}");
    }
    #[cfg(unix)]
    for row in cases["consent"].as_array().unwrap() {
        assert_eq!(macos_unprotected(Path::new(row["root"].as_str().unwrap()), Path::new(row["home"].as_str().unwrap())),
            row["native"].as_bool().unwrap(), "{row}");
    }
}

fn answer(mut channel: impl Read + Write, reply: &str) {
    {
        let mut reader = BufReader::new(&mut channel);
        let mut frame = String::new();
        reader.read_line(&mut frame).unwrap();
        let hello: Value = serde_json::from_str(&frame).unwrap();
        assert_eq!(hello["t"], "hello");
        assert_eq!(hello["implementation"], IMPLEMENTATION);
        frame.clear();
        reader.read_line(&mut frame).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&frame).unwrap(), json!({"t":"host-status","id":1}));
    }
    channel.write_all(reply.as_bytes()).unwrap();
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::{fs, os::unix::net::UnixListener, path::PathBuf, thread};

    struct Socket(PathBuf);

    impl Drop for Socket {
        fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
    }

    #[test]
    fn native_warm_start_uses_a_second_socket_and_requires_the_first_to_stay_open() {
        let interrupt = Interrupt::listen().unwrap();
        for (index, close_first, reject_status) in [(0, false, false), (1, true, false), (2, false, true)] {
            let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos();
            let socket = Socket(std::env::temp_dir().join(format!("rh{:x}{time:x}{index}", std::process::id())));
            let listener = UnixListener::bind(&socket.0).unwrap();
            let (done, hold) = std::sync::mpsc::channel();
            let server = thread::spawn(move || {
                let (mut first, _) = listener.accept().unwrap();
                assert!(transport::still_held(&mut first).unwrap());
                let (second, _) = listener.accept().unwrap();
                let first = (!close_first).then_some(first);
                second.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let reply = if reject_status { "{\"t\":\"service-status\",\"id\":2}\n{\"t\":\"service-status\",\"id\":1}\n" }
                    else { "{\"t\":\"service-status\",\"id\":1}\n" };
                answer(second, reply);
                if first.is_some() { hold.recv_timeout(Duration::from_secs(2)).unwrap(); }
            });
            let status = observe(&socket.0, IMPLEMENTATION, Duration::from_secs(2), &interrupt, |row| (row["id"] == 1).then_some(()));
            done.send(()).ok();
            server.join().unwrap();
            assert_eq!(status.unwrap(), (!close_first && !reject_status).then_some(()));
        }
    }
}

#[cfg(windows)]
#[path = "windows.rs"]
mod windows;
