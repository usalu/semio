//! 🧪️ The rustc gate laws and the machine-wide cap, judged in one std-only program (no harness, no crates): the language-agnostic cases of `🔣️.json` against the pure functions, then many fake compilers behind the real gate binary.
//! Build and run: `rustc --edition 2024 --crate-name rustc_gate_tests 🧪️tests/🦀️.rs -o <dir>/gate-tests && <dir>/gate-tests` (the program compiles the gate itself, or uses `RUSTC_GATE_BIN`).
//! @see ../🔣️.json
//! @see ./🐍️oracle/🐍️.py

#![allow(dead_code)]

#[path = "../🦀️.rs"]
mod gate;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
enum Json { Null, Bool(bool), Number(f64), Text(String), List(Vec<Json>), Map(BTreeMap<String, Json>) }

impl Json {
    fn parse(text: &str) -> Json { let mut at = 0; let value = Self::value(text.as_bytes(), &mut at); value }
    fn skip(bytes: &[u8], at: &mut usize) { while *at < bytes.len() && bytes[*at].is_ascii_whitespace() { *at += 1; } }
    fn value(bytes: &[u8], at: &mut usize) -> Json {
        Self::skip(bytes, at);
        match bytes[*at] {
            b'{' => {
                *at += 1;
                let mut map = BTreeMap::new();
                loop {
                    Self::skip(bytes, at);
                    if bytes[*at] == b'}' { *at += 1; break; }
                    if bytes[*at] == b',' { *at += 1; continue; }
                    let Json::Text(key) = Self::value(bytes, at) else { panic!("object key") };
                    Self::skip(bytes, at);
                    *at += 1;
                    map.insert(key, Self::value(bytes, at));
                }
                Json::Map(map)
            }
            b'[' => {
                *at += 1;
                let mut list = Vec::new();
                loop {
                    Self::skip(bytes, at);
                    if bytes[*at] == b']' { *at += 1; break; }
                    if bytes[*at] == b',' { *at += 1; continue; }
                    list.push(Self::value(bytes, at));
                }
                Json::List(list)
            }
            b'"' => {
                *at += 1;
                let start = *at;
                while bytes[*at] != b'"' { if bytes[*at] == b'\\' { *at += 1; } *at += 1; }
                let text = String::from_utf8(bytes[start..*at].to_vec()).unwrap().replace("\\\"", "\"").replace("\\\\", "\\");
                *at += 1;
                Json::Text(text)
            }
            b't' => { *at += 4; Json::Bool(true) }
            b'f' => { *at += 5; Json::Bool(false) }
            b'n' => { *at += 4; Json::Null }
            _ => {
                let start = *at;
                while *at < bytes.len() && (bytes[*at].is_ascii_digit() || b"+-.eE".contains(&bytes[*at])) { *at += 1; }
                Json::Number(std::str::from_utf8(&bytes[start..*at]).unwrap().parse().unwrap())
            }
        }
    }
    fn get(&self, key: &str) -> &Json { match self { Json::Map(map) => map.get(key).unwrap_or_else(|| panic!("missing {key}")), _ => panic!("not an object") } }
    fn list(&self) -> &[Json] { match self { Json::List(list) => list, _ => panic!("not a list") } }
    fn text(&self) -> &str { match self { Json::Text(text) => text, _ => panic!("not text") } }
    fn unsigned(&self) -> u64 { match self { Json::Number(number) => *number as u64, _ => panic!("not a number") } }
    fn wide(&self) -> u128 { self.unsigned() as u128 }
    fn optional(&self) -> Option<u64> { match self { Json::Null => None, other => Some(other.unsigned()) } }
    fn flag(&self) -> bool { matches!(self, Json::Bool(true)) }
    fn strings(&self) -> Vec<String> { self.list().iter().map(|item| item.text().to_string()).collect() }
}

fn laws() {
    let module = module_directory();
    let document = Json::parse(&fs::read_to_string(module.join("🧪️tests/🔣️.json")).unwrap());
    for case in document.get("slotCount").list() {
        assert_eq!(gate::slot_count(case.get("cores").unsigned(), case.get("perSlot").unsigned(), case.get("forced").optional()), case.get("slots").unsigned(), "{}", case.get("name").text());
    }
    for case in document.get("floor").list() {
        assert_eq!(gate::floor_megabytes(case.get("total").unsigned(), case.get("basisPoints").unsigned(), case.get("minimum").unsigned(), case.get("maximum").unsigned()), case.get("megabytes").unsigned(), "{}", case.get("name").text());
    }
    for case in document.get("memoryAdmits").list() {
        assert_eq!(gate::memory_admits(case.get("available").optional(), case.get("floor").unsigned(), case.get("estimate").unsigned(), case.get("index").unsigned()), case.get("admits").flag(), "{}", case.get("name").text());
    }
    for case in document.get("passthrough").list() {
        assert_eq!(gate::passthrough(&case.get("arguments").strings()), case.get("passes").flag(), "{}", case.get("name").text());
    }
    for case in document.get("ticketName").list() {
        assert_eq!(gate::ticket_name(case.get("nanoseconds").wide(), case.get("pid").unsigned() as u32), case.get("name_").text(), "{}", case.get("name").text());
    }
    for case in document.get("position").list() {
        let tickets: Vec<(String, bool)> = case.get("tickets").list().iter().map(|pair| (pair.list()[0].text().to_string(), pair.list()[1].flag())).collect();
        assert_eq!(gate::position(&tickets, case.get("mine").text()) as u64, case.get("ahead").unsigned(), "{}", case.get("name").text());
    }
    for case in document.get("poll").list() {
        assert_eq!(gate::poll_milliseconds(case.get("polls").unsigned() as u32, 2, 50), case.get("milliseconds").unsigned(), "{}", case.get("name").text());
    }
    println!("laws: ok");
}

fn module_directory() -> PathBuf {
    if let Some(path) = std::env::var_os("RUSTC_GATE_MODULE") { return path.into(); }
    let source = PathBuf::from(file!());
    let absolute = if source.is_absolute() { source } else { std::env::current_dir().unwrap().join(source) };
    absolute.parent().unwrap().parent().unwrap().to_path_buf()
}

fn fake(arguments: &[String]) -> ! {
    let directory = PathBuf::from(std::env::var("GATE_TEST_FAKE").unwrap());
    let sleep: u64 = arguments.iter().find_map(|argument| argument.strip_prefix("--sleep=")?.parse().ok()).unwrap_or(120);
    let code: i32 = arguments.iter().find_map(|argument| argument.strip_prefix("--exit=")?.parse().ok()).unwrap_or(0);
    let running = directory.join("running");
    fs::create_dir_all(&running).unwrap();
    let mine = running.join(std::process::id().to_string());
    let held = OpenOptions::new().create(true).write(true).truncate(false).open(&mine).unwrap();
    held.lock().unwrap();
    let live = fs::read_dir(&running).unwrap().flatten().filter(|entry| OpenOptions::new().write(true).open(entry.path()).is_ok_and(|file| file.try_lock().is_err())).count();
    let tag = arguments.iter().find_map(|argument| argument.strip_prefix("--tag=")).unwrap_or("-");
    let mut log = OpenOptions::new().create(true).append(true).open(directory.join("seen")).unwrap();
    writeln!(log, "{live} {tag}").unwrap();
    std::thread::sleep(Duration::from_millis(sleep));
    drop(held);
    let _ = fs::remove_file(&mine);
    std::process::exit(code)
}

struct World { gate: PathBuf, root: PathBuf }

impl World {
    fn command(&self, name: &str, slots: u64, memory: u64) -> (Command, PathBuf) {
        let directory = self.root.join(name);
        fs::create_dir_all(&directory).unwrap();
        let mut command = Command::new(&self.gate);
        command
            .env("SEMIO_RUSTC_GATE_DIR", directory.join("pool"))
            .env("SEMIO_RUSTC_GATE_SLOTS", slots.to_string())
            .env("SEMIO_RUSTC_GATE_MEMORY_MB", memory.to_string())
            .env("SEMIO_RUSTC_GATE_REAL", std::env::current_exe().unwrap())
            .env("GATE_TEST_FAKE", &directory)
            .stdin(Stdio::null());
        (command, directory)
    }
    fn fresh(&self, name: &str) { let _ = fs::remove_dir_all(self.root.join(name)); }
    fn compile(command: &mut Command, tag: &str, extra: &[&str]) { command.args(["--crate-name", tag, "src/lib.rs", &format!("--tag={tag}")]).args(extra); }
}

fn seen(directory: &Path) -> Vec<(usize, String)> {
    let text = fs::read_to_string(directory.join("seen")).unwrap_or_default();
    text.lines().map(|line| { let (count, tag) = line.split_once(' ').unwrap(); (count.parse().unwrap(), tag.to_string()) }).collect()
}

fn wait_until(what: &str, limit: Duration, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() { assert!(started.elapsed() < limit, "timed out waiting for {what}"); std::thread::sleep(Duration::from_millis(10)); }
}

fn finish(mut child: Child) -> (i32, String) {
    let mut error = String::new();
    child.stderr.take().map(|mut stream| stream.read_to_string(&mut error));
    (child.wait().unwrap().code().unwrap_or(-1), error)
}

fn cap_holds(world: &World) {
    for slots in [1u64, 3] {
        world.fresh(&format!("cap{slots}"));
        let (_, directory) = world.command(&format!("cap{slots}"), slots, 1_000_000);
        let children: Vec<Child> = (0..24).map(|index| {
            let (mut command, _) = (Command::new(&world.gate), ());
            command.env("SEMIO_RUSTC_GATE_DIR", directory.join("pool")).env("SEMIO_RUSTC_GATE_SLOTS", slots.to_string()).env("SEMIO_RUSTC_GATE_MEMORY_MB", "1000000").env("SEMIO_RUSTC_GATE_REAL", std::env::current_exe().unwrap()).env("GATE_TEST_FAKE", &directory).stdin(Stdio::null()).stderr(Stdio::null());
            World::compile(&mut command, &format!("c{index}"), &[]);
            command.spawn().unwrap()
        }).collect();
        for child in children { assert_eq!(finish(child).0, 0); }
        let rows = seen(&directory);
        assert_eq!(rows.len(), 24, "every compiler ran");
        let highest = rows.iter().map(|(count, _)| *count).max().unwrap();
        assert!(highest as u64 <= slots, "machine-wide cap {slots} exceeded: {highest} compilers ran at once");
        if slots > 1 { assert!(highest > 1, "the pool never ran compilers in parallel"); }
        println!("cap {slots}: 24 compilers, at most {highest} at once: ok");
    }
}

fn memory_serialises(world: &World) {
    world.fresh("memory");
    let (_, directory) = world.command("memory", 4, 100);
    let children: Vec<Child> = (0..6).map(|index| {
        let (mut command, _) = world.command("memory", 4, 100);
        command.stderr(Stdio::null());
        World::compile(&mut command, &format!("m{index}"), &["--sleep=60"]);
        command.spawn().unwrap()
    }).collect();
    for child in children { assert_eq!(finish(child).0, 0); }
    let highest = seen(&directory).iter().map(|(count, _)| *count).max().unwrap();
    assert_eq!(highest, 1, "no spare memory must leave exactly one compiler");
    println!("memory pressure serialises to {highest}: ok");
}

fn exit_code_and_probe(world: &World) {
    world.fresh("exit");
    let (mut command, _) = world.command("exit", 2, 1_000_000);
    World::compile(&mut command, "e", &["--exit=7"]);
    assert_eq!(command.stderr(Stdio::null()).status().unwrap().code(), Some(7), "the compiler's exit code is the gate's");
    world.fresh("probe");
    let (mut broken, directory) = world.command("probe", 2, 1_000_000);
    File::create(directory.join("not-a-directory")).unwrap();
    broken.env("SEMIO_RUSTC_GATE_DIR", directory.join("not-a-directory"));
    let mut probe = Command::new(&world.gate);
    probe.envs(broken.get_envs().filter_map(|(key, value)| Some((key, value?)))).arg("-vV").stderr(Stdio::null());
    assert_eq!(probe.status().unwrap().code(), Some(0), "a version probe never needs the pool");
    World::compile(&mut broken, "p", &[]);
    let output = broken.output().unwrap();
    assert_eq!(output.status.code(), Some(0), "a compile without a writable pool fails open");
    assert!(String::from_utf8_lossy(&output.stderr).contains("compiling unadmitted"), "and says so on stderr");
    println!("exit code, probe and unwritable pool (fails open with a warning): ok");
}

fn queue_order_progress_and_crashes(world: &World) {
    world.fresh("queue");
    let (mut holder, directory) = world.command("queue", 1, 1_000_000);
    World::compile(&mut holder, "holder", &["--sleep=60000"]);
    let mut holding = holder.stderr(Stdio::null()).spawn().unwrap();
    wait_until("the holder to run", Duration::from_secs(10), || !seen(&directory).is_empty());
    let mut waiting: Vec<(String, Child)> = Vec::new();
    for tag in ["first", "doomed", "second", "third"] {
        let (mut command, _) = world.command("queue", 1, 1_000_000);
        World::compile(&mut command, tag, &["--sleep=40"]);
        waiting.push((tag.to_string(), command.stderr(Stdio::piped()).spawn().unwrap()));
        std::thread::sleep(Duration::from_millis(120));
    }
    std::thread::sleep(Duration::from_millis(1600));
    assert_eq!(seen(&directory).len(), 1, "nobody runs while the one slot is held");
    let doomed = waiting.remove(1).1;
    let mut doomed = doomed;
    doomed.kill().unwrap();
    let _ = doomed.wait();
    holding.kill().unwrap();
    let _ = holding.wait();
    let mut errors = Vec::new();
    for (tag, child) in waiting { let (code, error) = finish(child); assert_eq!(code, 0, "{tag}"); errors.push((tag, error)); }
    let order: Vec<String> = seen(&directory).into_iter().map(|(_, tag)| tag).collect();
    assert_eq!(order, ["holder", "first", "second", "third"], "first come first served, and a killed waiter does not block the queue");
    assert!(seen(&directory).iter().all(|(count, _)| *count == 1), "a killed holder's compiler must die with it, never run on unadmitted: {:?}", seen(&directory));
    let progress = &errors[2].1;
    assert!(progress.contains("rustc-gate: queued at position"), "a waiter reports its position on stderr: {progress}");
    println!("fifo order, killed waiter reclaimed, killed holder released, progress line: ok");
}

fn overhead(world: &World) {
    world.fresh("overhead");
    let (_, directory) = world.command("overhead", 8, 1_000_000);
    let mut micros: Vec<u64> = (0..25).map(|index| {
        let (mut command, _) = world.command("overhead", 8, 1_000_000);
        command.env("SEMIO_RUSTC_GATE_TRACE", "1");
        World::compile(&mut command, &format!("o{index}"), &["--sleep=1"]);
        let output = command.output().unwrap();
        let text = String::from_utf8_lossy(&output.stderr).to_string();
        text.split("after ").nth(1).and_then(|rest| rest.split(' ').next()?.parse().ok()).unwrap_or_else(|| panic!("no trace in {text}"))
    }).collect();
    micros.sort();
    let median = micros[micros.len() / 2];
    assert!(median < 5_000, "uncontended admission took {median} us at the median");
    let _ = directory;
    println!("uncontended admission: median {median} us, worst {} us: ok", micros.last().unwrap());
}

fn build_gate(directory: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("RUSTC_GATE_BIN") { return path.into(); }
    let binary = directory.join(if cfg!(windows) { "rustc-gate.exe" } else { "rustc-gate" });
    let source = module_directory().join("🦀️.rs");
    let status = Command::new("rustc").args(["--edition", "2024", "-O", "--crate-name", "rustc_gate", "-o"]).arg(&binary).arg(source).status().unwrap();
    assert!(status.success(), "the gate compiles");
    binary
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if std::env::var_os("GATE_TEST_FAKE").is_some() { fake(&arguments); }
    laws();
    let root = std::env::temp_dir().join(format!("rustc-gate-tests-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let world = World { gate: build_gate(&root), root: root.clone() };
    exit_code_and_probe(&world);
    cap_holds(&world);
    memory_serialises(&world);
    queue_order_progress_and_crashes(&world);
    overhead(&world);
    let _ = fs::remove_dir_all(&root);
    println!("rustc gate tests: all passed");
}
