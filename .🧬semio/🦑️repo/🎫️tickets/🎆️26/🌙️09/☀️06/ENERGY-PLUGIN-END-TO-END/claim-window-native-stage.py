from pathlib import Path
import hashlib, sys
if "--apply" in sys.argv and any(flag in sys.argv for flag in ("--verify","--admission")): raise SystemExit("apply cannot be combined with checks")
root = Path.cwd()
base = root / "🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims"
source, tests = base / "🗃️read-model/🦀️.rs", base / "🧪️tests/🦀️.rs"
pins = {source: "2ac92cdfc50b46ae3f9fe1ae1732581f72503919e710c5e90b6905ccc946161d", tests: "e44dc2251cffa60103c809fe8e2d23bcdef48c19ea8f2e059767e643e86881bc"}
old = {path: path.read_bytes() for path in pins}
for path, value in old.items(): assert hashlib.sha256(value).hexdigest() == pins[path], f"preimage changed: {path}"
s = old[source].decode()
def replace(before, after):
    global s
    assert s.count(before) == 1, before
    s = s.replace(before, after)
replace("    pub pending: usize,\n", "    pub pending: usize,\n    pub damaged: usize,\n    pub malformed_names: usize,\n    pub truncated: usize,\n    pub unavailable: usize,\n")
replace("self.pending == 0 && self.unlisted == 0 && !self.offline && !self.interrupted", "self.pending == 0 && self.unlisted == 0 && self.damaged == self.malformed_names && !self.offline && !self.interrupted")
replace(".then_with(|| left.0.cmp(&right.0))", ".then_with(|| left.0.encode_utf16().cmp(right.0.encode_utf16()))")
assert s.count(".then_with(|| left.0.cmp(right.0))") == 2
s = s.replace(".then_with(|| left.0.cmp(right.0))", ".then_with(|| left.0.encode_utf16().cmp(right.0.encode_utf16()))")
replace("""fn stamp(name: &str) -> Option<u64> { name.split('-').next()?.parse().ok() }

fn current(name: &str, cutoff: u64) -> bool { stamp(name).is_none_or(|at| at >= cutoff) }
""", """fn parts(name: &str) -> Option<(u64, &str, &str)> {
    let (digits, rest) = name.strip_suffix(".json")?.split_once('-')?;
    let (agent, id) = rest.rsplit_once('-')?;
    if digits.len() < 13 || digits.len() > 20 || !digits.bytes().all(|byte| byte.is_ascii_digit())
        || digits.len() > 13 && digits.starts_with('0') || !super::valid_name(agent, 40)
        || id.len() != 8 || !id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return None; }
    let at = digits.parse::<u64>().ok()?;
    if at > limit("maximumEventTimestamp") { return None; }
    Some((at, agent, id))
}

fn stamp(name: &str) -> Option<u64> { parts(name).map(|part| part.0) }

fn current(name: &str, cutoff: u64) -> bool { stamp(name).is_some_and(|at| at >= cutoff) }

fn matches_event(name: &str, event: &Event) -> bool {
    parts(name).is_some_and(|(at, agent, id)| at == event.at && agent == event.agent && id == event.id)
}
""")
replace("""        let files = source["files"].as_object().into_iter().flatten().map(|(name, event)| (name.clone(), (!event.is_null()).then(|| event.clone()))).collect();""", """        let files = source["files"].as_object().into_iter().flatten().filter_map(|(name, event)| {
            parts(name)?;
            let value = if event.is_null() { None } else {
                match Event::parse(event) {
                    Ok(Some(parsed)) if matches_event(name, &parsed) => Some(event.clone()),
                    Err(Unsupported) => Some(event.clone()),
                    _ => None,
                }
            };
            Some((name.clone(), value))
        }).collect();""")
replace("""pub(super) fn collect_names(
    entries: impl IntoIterator<Item = io::Result<std::ffi::OsString>>, cutoff: u64,
) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in entries {
        let Ok(name) = entry?.into_string() else { continue; };
        if super::is_journal_file(Path::new(&name)) && current(&name, cutoff) {
            names.push(name);
        }
    }
    Ok(names)
}

fn names(directory: &Path, cutoff: u64) -> io::Result<Vec<String>> {
    match fs::read_dir(directory) {
        Ok(entries) => collect_names(entries.map(|entry| entry.map(|entry| entry.file_name())), cutoff),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}
""", """#[derive(Debug, Default)]
pub(super) struct Listing { pub(super) names: Vec<String>, pub(super) damaged: usize }

pub(super) fn collect_names(
    entries: impl IntoIterator<Item = io::Result<std::ffi::OsString>>, cutoff: u64,
) -> io::Result<Listing> {
    let mut listing = Listing::default();
    for entry in entries {
        let name = entry?;
        let visible = name.to_string_lossy();
        if !super::is_journal_file(Path::new(visible.as_ref())) { continue; }
        let Ok(name) = name.into_string() else { listing.damaged += 1; continue; };
        match stamp(&name) {
            Some(at) if at >= cutoff => listing.names.push(name),
            Some(_) => {},
            None => listing.damaged += 1,
        }
    }
    Ok(listing)
}

fn names(directory: &Path, cutoff: u64) -> io::Result<Listing> {
    match fs::read_dir(directory) {
        Ok(entries) => collect_names(entries.map(|entry| entry.map(|entry| entry.file_name())), cutoff),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Listing::default()),
        Err(error) => Err(error),
    }
}
""")
replace("fn fetch(path: &Path) -> Fetched {", "fn fetch(path: &Path, name: &str) -> Fetched {")
replace("            Ok(Some(_)) => Fetched::Event(value),", "            Ok(Some(event)) if matches_event(name, &event) => Fetched::Event(value),\n            Ok(Some(_)) => Fetched::Skipped,")
replace("""        let Some(names) = names else { continue; };
        let name = key(&path);""", """        let Some(listing) = names else { continue; };
        let name = key(&path);""")
replace("""        let source = sources.entry(name.clone()).or_default();
        let present: BTreeSet<_> = names.iter().cloned().collect();""", """        status.damaged += listing.damaged;
        status.malformed_names += listing.damaged;
        let names = listing.names;
        let source = sources.entry(name.clone()).or_default();
        let present: BTreeSet<_> = names.iter().cloned().collect();""")
replace("let result = fetch(&path); (name, file, result)", "let result = fetch(&path, &file); (name, file, result)")
replace("    status.pending = omitted + total - fetched.len();", "    status.truncated = omitted;\n    status.pending = omitted + total - fetched.len();")
replace("            Fetched::Unavailable => status.pending += 1,", "            Fetched::Unavailable => { status.pending += 1; status.unavailable += 1; }")
replace("    trim_snapshot(&mut sources, maximum);\n", "    trim_snapshot(&mut sources, maximum);\n    status.damaged += sources.values().flat_map(|source| source.files.values()).filter(|value| value.is_none()).count();\n")
replace("if let Some(event) = value.as_ref().map(Event::parse).transpose()?.flatten() { events.push(event); }", "if let Some(event) = value.as_ref().map(Event::parse).transpose()?.flatten() { events.push((name.as_str(),file.as_str(),event)); }")
replace("    events.sort_by(|left, right| right.at.cmp(&left.at).then_with(|| right.id.cmp(&left.id)));\n    events.truncate(maximum);\n    Ok((events, status))", "    events.sort_by(|left, right| right.2.at.cmp(&left.2.at).then_with(|| right.2.id.cmp(&left.2.id)).then_with(|| left.1.cmp(right.1)).then_with(|| left.0.encode_utf16().cmp(right.0.encode_utf16())));\n    events.truncate(maximum);\n    Ok((events.into_iter().map(|(_,_,event)| event).collect(), status))")
t = old[tests].decode()
assert t.count("        assert!(status.fresh());") == 1
t = t.replace("        assert!(status.fresh());","        assert_eq!(status.fresh(), status.damaged == status.malformed_names);")
before = 'collect_names([Ok(OsString::from(visible)), Ok(OsString::from(stale)), Ok(OsString::from(hidden))], 10).unwrap(),'
assert t.count(before) == 1
t = t.replace(before, before.replace(".unwrap(),", ".unwrap().names,"))
t += """
#[test]
fn canonical_window_counts_damage_and_keeps_newest_sources() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/window.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let directory = scratch("canonical-window");
        for row in case["files"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let kind = row["kind"].as_str().unwrap();
            let body = if kind == "malformed" { "{".to_owned() } else if kind == "oversize" { "x".repeat(limit("maximumEventBytes") as usize + 1) } else {
                let (at, rest) = name.strip_suffix(".json").unwrap().split_once('-').unwrap();
                let (agent, id) = rest.rsplit_once('-').unwrap();
                json!({"version":1,"id":if kind=="mismatch" {"ffffffff"} else {id},"kind":if kind=="release" {"released"} else {"claimed"},"agent":agent,"path":"src/a","atMs":at.parse::<u64>().unwrap()}).to_string()
            };
            fs::write(directory.join(name), body).unwrap();
        }
        let maximum = case["maximum"].as_u64().unwrap() as usize;
        let now = case["now"].as_u64().unwrap();
        let (events, status) = model::observe_window(None, vec![directory.clone()], false, false, &query(now), maximum).unwrap();
        assert_eq!(json!(events.iter().map(|event| event.id.as_str()).collect::<Vec<_>>()), case["expected"]["ids"], "{}", case["name"]);
        assert_eq!(status.damaged as u64, case["expected"]["damaged"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(status.truncated as u64, case["expected"]["truncated"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(status.fresh(), status.truncated == 0 && status.damaged == status.malformed_names);
        if case["name"] == "bad-name-does-not-evict" {
            let at = now - 10;
            let event = json!({"version":1,"id":"00000006","kind":"released","agent":"peer-agent","path":"src/a","atMs":at});
            fs::write(directory.join(format!("{at:013}-peer-agent-00000006.json")), event.to_string()).unwrap();
            let (events, next) = model::observe_window(None, vec![directory.clone()], false, false, &query(now), maximum).unwrap();
            assert_eq!(events.iter().map(|event| event.id.as_str()).collect::<Vec<_>>(), ["00000006","00000003"]);
            assert_eq!((next.damaged,next.truncated,next.fresh()),(1,2,false));
        }
        fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn exact_safe_timestamp_body_identity_is_checked() {
    let directory = scratch("wide-identity");
    let at = limit("maximumEventTimestamp");
    for (name_at, id) in [(at,"00000001"),(at-1,"00000002")] {
        let event = json!({"version":1,"id":id,"kind":"claimed","agent":"a","path":"src/a","atMs":at});
        fs::write(directory.join(format!("{name_at:013}-a-{id}.json")),event.to_string()).unwrap();
    }
    let (events,status)=model::observe_window(None,vec![directory.clone()],false,false,&query(at),2).unwrap();
    assert_eq!(events.iter().map(|event|event.id.as_str()).collect::<Vec<_>>(),["00000001"]);
    assert_eq!((status.damaged,status.truncated),(1,0));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn safe_timestamp_limit_is_shared_by_parser_and_writer() {
    let at = limit("maximumEventTimestamp");
    let row = |time| json!({"version":1,"id":"00000001","kind":"claimed","agent":"a","path":"src/a","atMs":time});
    assert!(Event::parse(&row(at)).unwrap().is_some());
    assert!(Event::parse(&row(at + 1)).unwrap().is_none());
    let directory = scratch("safe-stamp");
    assert!(append(&directory,"claimed","valid-agent","src/a",at,None,None).is_ok());
    assert!(append(&directory,"claimed","valid-agent","src/a",at+1,None,None).is_err());
    assert!(append(&directory,"claimed","../bad","src/a",at,None,None).is_err());
    fs::remove_dir_all(directory).unwrap();
}
"""
updates = {source: s.encode(), tests: t.encode()}
for path, value in updates.items(): print(hashlib.sha256(value).hexdigest(), len(value), path.relative_to(root))
if "--apply" in sys.argv:
    for path in old: assert path.read_bytes() == old[path], f"concurrent change: {path}"
    for path, value in updates.items(): path.write_bytes(value)

if "--verify" in sys.argv:
    import json, subprocess
    code = "import Parser from \"web-tree-sitter\";await Parser.init();const p=new Parser();p.setLanguage(await Parser.Language.load(import.meta.resolve(\"tree-sitter-wasms/out/tree-sitter-rust.wasm\").replace(\"file://\",\"\")));for(const [n,s] of JSON.parse(await Bun.stdin.text())){const t=p.parse(s);if(t.rootNode.hasError())throw Error(n+\" syntax\");console.log(n+\" grammar passed\");t.delete()}p.delete()"
    data = json.dumps([[path.name,value.decode()] for path,value in updates.items()]).encode()
    result = subprocess.run(["repo","tools","exec","--light","bun","--","-e",code], input=data, check=False)
    if result.returncode: raise SystemExit(result.returncode)

if "--admission" in sys.argv:
    import json, runpy, subprocess
    assert "--apply" not in sys.argv
    script = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/claim-window-native-admission.ts"
    schema_stage = runpy.run_path(str(script.with_name("claim-window-schema-stage.py")))
    overlay = {**updates, **schema_stage["updates"]}
    data = json.dumps([[str(path),value.decode()] for path,value in overlay.items()]).encode()
    result = subprocess.run(["repo","tools","exec","--light","bun","--",str(script)], input=data, check=False)
    if result.returncode: raise SystemExit(result.returncode)
