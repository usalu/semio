#!/usr/bin/env python3
"""Draft (closure + TS, wave B, together with apply-ring-base-head.py, UNCOMPILED): the explicit register-row flag `unverified` (schema-first) replaces the stamp proxy (mtime 0 / never seen) in the publisher vouching. A row adopted by snapshot, seed, jump, sets gate, keep or install-merge is `unverified` until it is matched against the disk; only an unverified row publishes an edit with NO base (the receiver then holds an older content: the stale tree of FV 6.17); a verified row and the holder's explicit reassert publish their base. Persisted: WAL/state flag bit 8 (`WalEntry.unverified`), Rust `Known.unverified`, TS `StateEntry.unverified`. Every Known literal states the flag (no default), so a new adoption site cannot forget it. Idempotent: python3 -I apply-register-flag.py [--dry]."""
import json,re,sys
S="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/"
R=S+"🔁️replica/"
dry="--dry" in sys.argv
held={}
def rd(p): return held[p] if p in held else open(p,encoding="utf8").read()
def wr(p,t):
    held[p]=t
    if not dry: open(p,"w",encoding="utf8").write(t)
def edit(p,pairs):
    t=rd(p);ch=False
    for old,new in pairs:
        if new in t:
            continue
        assert old in t,(p,old[:90])
        assert t.count(old)==1,(p,old[:90]);t=t.replace(old,new);ch=True
    if ch: wr(p,t)
    print(p.replace(S,""),"changed" if ch else "already applied")
def literals(t):
    out=[];i=0
    while True:
        m=re.compile(r'(?<![\w:])(?:crate::|semio_framework_replica_engine_base::)?Known \{').search(t,i)
        if not m: return out
        j=m.end();depth=1
        while depth:
            depth+=(t[j]=="{")-(t[j]=="}");j+=1
        out.append((m.start(),m.end(),j-1));i=j
def rewrite(path,adopt=lambda inner:False):
    t=rd(path);out=[];last=0;n=0
    for s,e,close in literals(t):
        inner=t[e:close]
        if inner.strip().endswith("..") or "unverified" in inner or t[max(0,s-12):s].strip().endswith("struct") or t[max(0,s-6):s].strip().endswith("impl"): continue
        flag="true" if adopt(inner) else "false"
        if re.search(r'\.\.\w',inner): inner=re.sub(r'(\.\.\w)',f"unverified: {flag}, \\1",inner,count=1);new=inner
        else: new=inner.rstrip()+(f", unverified: {flag} " if inner.endswith(" ") else f", unverified: {flag}")
        out.append((e,close,new));n+=1
    for e,close,new in reversed(out): t=t[:e]+new+t[close:]
    if n: wr(path,t)
    print(path.replace(S,""),f"{n} literals" if n else "already applied")
adoption=lambda inner:bool(re.search(r'mtime_ms:\s*0\.0,\s*seen_ms:\s*None',inner) or re.search(r'seen_ms:\s*None,\s*entry',inner))
edit(R+"🧱️engine-base/🦀️.rs",[("pub struct Known { pub entry: Entry, pub mtime_ms: f64, pub seen_ms: Option<f64> }","pub struct Known { pub entry: Entry, pub mtime_ms: f64, pub seen_ms: Option<f64>, pub unverified: bool }"),
("/// 🧾️ What a replica knows of one path it applied or published.","/// 🧾️ What a replica knows of one path it applied or published; `unverified` marks a row adopted by a snapshot, a seed, a jump, a hold or a keep that was not matched against the disk yet: an edit over it publishes no base.")])
edit(R+"🛬️engine-follow/🦀️.rs",[("fn learn(replica: &mut impl Follower, path: &str, mtime_ms: f64, seen_ms: Option<f64>) {\n    let entry = replica.manifest()[path].clone();\n    replica.files_mut().insert(path.to_owned(), Known { entry, mtime_ms, seen_ms });","fn learn(replica: &mut impl Follower, path: &str, mtime_ms: f64, seen_ms: Option<f64>, unverified: bool) {\n    let entry = replica.manifest()[path].clone();\n    replica.files_mut().insert(path.to_owned(), Known { entry, mtime_ms, seen_ms, unverified });"),
("learn(replica, path, 0.0, None);","learn(replica, path, 0.0, None, true);"),
("learn(replica, path, mtime_of(&meta), seen); }","learn(replica, path, mtime_of(&meta), seen, false); }"),
("learn(replica, &path, mtime_of(&meta), seen); }","learn(replica, &path, mtime_of(&meta), seen, false); }")]) if False else None
t=rd(R+"🛬️engine-follow/🦀️.rs")
if "unverified: bool) {" not in t:
    t=t.replace("fn learn(replica: &mut impl Follower, path: &str, mtime_ms: f64, seen_ms: Option<f64>) {\n    let entry = replica.manifest()[path].clone();\n    replica.files_mut().insert(path.to_owned(), Known { entry, mtime_ms, seen_ms });","fn learn(replica: &mut impl Follower, path: &str, mtime_ms: f64, seen_ms: Option<f64>, unverified: bool) {\n    let entry = replica.manifest()[path].clone();\n    replica.files_mut().insert(path.to_owned(), Known { entry, mtime_ms, seen_ms, unverified });")
    t=t.replace("learn(replica, path, 0.0, None);","learn(replica, path, 0.0, None, true);")
    t=re.sub(r'learn\(replica, (&?path), mtime_of\(&meta\), seen\);',r'learn(replica, \1, mtime_of(&meta), seen, false);',t)
    assert t.count("learn(replica, path, 0.0, None, true);")==3
    wr(R+"🛬️engine-follow/🦀️.rs",t);print("🛬️engine-follow/🦀️.rs learn: explicit flag at 7 callers")
else: print("🛬️engine-follow/🦀️.rs learn already applied")
for f in ["🛬️engine-follow/🦀️.rs","🛬️engine-follow/🧳️sets/🦀️.rs","⚙️engine/🦀️.rs","⚙️engine/🌿️stage/🦀️.rs","⚙️engine/💽️persist/🦀️.rs","💽️engine-persist/🦀️.rs","⚙️engine/🧪️tests/🦀️.rs"]:
    rewrite(R+f,(lambda inner:False) if "persist" in f else adoption)
edit(R+"💽️engine-persist/🦀️.rs",[("StateEntry { hlc: known.entry.hlc.clone(), operation, mtime_ms: Some(known.mtime_ms), seen_ms: known.seen_ms }","StateEntry { hlc: known.entry.hlc.clone(), operation, mtime_ms: Some(known.mtime_ms), seen_ms: known.seen_ms, unverified: known.unverified }"),
("seen_ms: entry.seen_ms, unverified: false }","seen_ms: entry.seen_ms, unverified: entry.unverified }")])
edit(R+"💾️state/🪵️wal/🦀️.rs",[("pub struct Entry { pub hlc: String, pub operation: Operation, pub mtime_ms: Option<f64>, pub seen_ms: Option<f64> }","pub struct Entry { pub hlc: String, pub operation: Operation, pub mtime_ms: Option<f64>, pub seen_ms: Option<f64>, pub unverified: bool }"),
("out.push(u8::from(executable) | if entry.seen_ms.is_some() { 2 } else { 0 } | if entry.mtime_ms.is_some() { 4 } else { 0 });","out.push(u8::from(executable) | if entry.seen_ms.is_some() { 2 } else { 0 } | if entry.mtime_ms.is_some() { 4 } else { 0 } | if entry.unverified { 0 } else { 8 });"),
("seen_ms: (flags & 2 != 0).then_some(seen) })","seen_ms: (flags & 2 != 0).then_some(seen), unverified: flags & 8 == 0 })")])
edit(R+"💾️state/🧪️tests/🦀️.rs",[("mtime_ms: Some(1.25), seen_ms: None };","mtime_ms: Some(1.25), seen_ms: None, unverified: false };"),
("if let Some(seen) = entry.seen_ms { object.insert(\"seenMs\".into(), number(seen)); }","if let Some(seen) = entry.seen_ms { object.insert(\"seenMs\".into(), number(seen)); }\n            if entry.unverified { object.insert(\"unverified\".into(), true.into()); }")])
edit(R+"💾️state/🟦️.ts",[("export type WalEntryV1=FleetManifestEntryV1&Readonly<{mtimeMs?:number;seenMs?:number}>;","export type WalEntryV1=FleetManifestEntryV1&Readonly<{mtimeMs?:number;seenMs?:number;unverified?:true}>;"),
("(entry.mtimeMs!==undefined?4:0));","(entry.mtimeMs!==undefined?4:0)|(entry.unverified===true?0:8));"),
("...((flags&2)!==0?{seenMs:seen}:{})};","...((flags&2)!==0?{seenMs:seen}:{}),...((flags&8)===0?{unverified:true as const}:{})};")])
sch=json.loads(rd(R+"💾️state/🧬️schema/🔣️.json"));ent=sch["definitions"]["Entry"] if "Entry" in sch["definitions"] else None
t=rd(R+"💾️state/🧬️schema/🔣️.json")
if '"unverified"' not in t:
    t=t.replace('        "seenMs": { "type": "number", "minimum": 0 }\n','        "seenMs": { "type": "number", "minimum": 0 },\n        "unverified": { "const": true, "description": "EN: the row was adopted by a snapshot, a seed, a jump, a hold or a keep and not matched against the disk yet; an edit over it publishes no base. Absent: verified. Binary: the flag bit 8 is the verified bit, so a row written by an older writer, which never set it, reads unverified. DE: Die Zeile wurde durch Snapshot, Seed, Sprung, Halten oder Behalten übernommen und noch nicht mit der Platte abgeglichen; eine Änderung darauf veröffentlicht keine Basis. Fehlt: geprüft. Binär: Flagbit 8 ist das Geprüft-Bit; eine Zeile eines älteren Schreibers, das es nie setzte, gilt als ungeprüft." }\n',1)
    t=t.replace("`u8 flags` (1 executable, 2 has seen, 4 has mtime)","`u8 flags` (1 executable, 2 has seen, 4 has mtime, 8 verified: absent in a row of an older writer, which therefore reads unverified)")
    wr(R+"💾️state/🧬️schema/🔣️.json",t);print("state schema changed")
else: print("state schema already applied")
edit(R+"⚙️engine/🦀️.rs",[("if known.mtime_ms == 0.0 && known.seen_ms.is_none() { self.files.insert(path, Known {","if known.unverified { self.files.insert(path, Known {"),
("            let base = recorded.map(|row| row.0);\n","            let unverified = !reasserting.contains(path) && current.as_ref().is_some_and(|known| known.unverified);\n            let base = recorded.filter(|_| !unverified).map(|row| row.0);\n")])
sets_p=R+"🧳️change-sets/"
edit(R+"🟦️.ts",[("const hlc=mint(replica),base=current?.operation===\"put\"?current.sha256!:null;","const hlc=mint(replica),unverified=current?.operation===\"put\"&&current.unverified===true&&!(marks&&reassertions.get(replica)?.has(entry.path)===true),base=current?.operation===\"put\"&&!unverified?current.sha256!:null;")])
for f in ["🛬️materialise/🟦️.ts","🧮️operations/🟦️.ts","🧲️adopt/🟦️.ts","🪨️loose-drain/🟦️.ts","🧳️change-sets/🚦️gate/🟦️.ts","🟦️.ts"]:
    p=R+f;t=rd(p);n=len(re.findall(r"mtimeMs:0(?=\}|,(?!unverified))",t))
    if n: wr(p,re.sub(r"mtimeMs:0(?=\}|,(?!unverified))","mtimeMs:0,unverified:true as const",t))
    print(f,f"{n} adoption sites flagged" if n else "already applied")
edit(R+"📇️book/🟦️.ts",[("Readonly<{mtimeMs:number;seenMs?:number}>;","Readonly<{mtimeMs:number;seenMs?:number;unverified?:true}>;"),
("if(entry.seenMs!==undefined){flag|=16;this.seen[id]=entry.seenMs;}","if(entry.seenMs!==undefined){flag|=16;this.seen[id]=entry.seenMs;}\n   if(entry.unverified!==true)flag|=32;"),
("this.flags[id]=(from.flags[id]!&~16)|(this.local&&from.local?from.flags[id]!&16:0);","this.flags[id]=(from.flags[id]!&~48)|(this.local&&from.local?from.flags[id]!&48:0);"),
("this.flags[id]=from.flags[id]!&~16;","this.flags[id]=from.flags[id]!&~48;"),
("if((flag&16)!==0)entry.seenMs=this.seen[id];}","if((flag&16)!==0)entry.seenMs=this.seen[id];if((flag&32)===0)entry.unverified=true;}")])
tb=rd(R+"📇️book/🟦️.ts")
if "Partial<Readonly<{mtimeMs:number;seenMs:number}>>" in tb: wr(R+"📇️book/🟦️.ts",tb.replace("Partial<Readonly<{mtimeMs:number;seenMs:number}>>","Partial<Readonly<{mtimeMs:number;seenMs:number;unverified:true}>>"));print("book table write and set types: unverified")
edit(R+"📇️book/🗂️table/🦀️.rs",[("if let Some(seen) = entry.seen_ms { flag |= 16; self.seen[at] = seen; }","if let Some(seen) = entry.seen_ms { flag |= 16; self.seen[at] = seen; }\n            if !entry.unverified { flag |= 32; }"),
("seen_ms: (local && self.flags[at] & 16 != 0).then(|| self.seen[at]) }","seen_ms: (local && self.flags[at] & 16 != 0).then(|| self.seen[at]), unverified: local && self.flags[at] & 32 == 0 }"),
("self.flags[at] = (from.flags[at] & !16) | if self.local && from.local { from.flags[at] & 16 } else { 0 };","self.flags[at] = (from.flags[at] & !48) | if self.local && from.local { from.flags[at] & 48 } else { 0 };"),
("self.flags[at] = from.flags[at] & !16;","self.flags[at] = from.flags[at] & !48;")])
edit(R+"📇️book/🧪️tests/🦀️.rs",[('seen_ms: row["seenMs"].as_f64().filter(|_| local) }','seen_ms: row["seenMs"].as_f64().filter(|_| local), unverified: local && row["unverified"].as_bool().unwrap_or(false) }')])
tb=rd(R+"📇️book/🧪️tests/🦀️.rs");fixed=re.sub(r"(seen_ms: (?:None|Some\([^)]*\))) \}",r"\1, unverified: false }",tb)
if fixed!=tb: wr(R+"📇️book/🧪️tests/🦀️.rs",fixed);print("book tests: Entry literals state the flag")
edit(R+"💾️state/🧪️tests/🐍️.py",[('        if flag & 16:\n            entry["seenMs"] = seen\n    return entry','        if flag & 16:\n            entry["seenMs"] = seen\n        if not flag & 32:\n            entry["unverified"] = True\n    return entry'),
('        if flags & 2:\n            entry["seenMs"] = seen\n','        if flags & 2:\n            entry["seenMs"] = seen\n        if not flags & 8:\n            entry["unverified"] = True\n')])
fx=R+"💾️state/🧪️tests/🧫️fixtures/🔣️.json";data=json.loads(rd(fx));marked=0
for log in data["logs"]:
    for record in log["records"]:
        entry=record.get("entry")
        if entry is not None and not entry.get("unverified"): entry["unverified"]=True;marked+=1
for row in data["checkpoints"][0]["decoded"]["files"]:
    if not row.get("unverified"): row["unverified"]=True;marked+=1
if marked: wr(fx,json.dumps(data,indent=1,ensure_ascii=False)+"\n")
print("state fixture: the older rows read unverified" if marked else "state fixture already applied",marked)
edit(R+"🛬️materialise/🟦️.ts",[("setFile(replica,path,{...known,mtimeMs:info.mtimeMs,seenMs:Math.max(now,info.mtimeMs+racyMilliseconds)});","setFile(replica,path,{...plain(known),mtimeMs:info.mtimeMs,seenMs:Math.max(now,info.mtimeMs+racyMilliseconds)});")])
T=R+"⚙️engine/🧪️tests/🦀️.rs"
RUST_ENGINE=r"""

fn bases_of(store: &Path, origin: &str, path: &str) -> Vec<Option<String>> {
    let mut rows: Vec<(String, Option<String>)> = Vec::new();
    let directory = semio_framework_replica_journal::store::store_paths(store).origins.join(origin).join("segments");
    for segment in fs::read_dir(directory).into_iter().flatten().flatten() {
        for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
            if let Ok(event) = serde_json::from_str::<Value>(line) { if event["path"] == path && event["operation"] == "put" { rows.push((event["hlc"].as_str().unwrap().to_owned(), event["base"].as_str().map(str::to_owned))); } }
        }
    }
    rows.sort();
    rows.into_iter().map(|row| row.1).collect()
}

fn flag_of(replica: &Replica, path: &str) -> Option<bool> { replica.files.get(path).map(|known| known.unverified) }

fn scan_until_done(replica: &mut Replica) {
    replica.mark_rebaseline(serde_json::json!({"why": "register-flag"}));
    while !replica.compare_step(std::time::Duration::from_secs(5)) {}
}

#[test]
fn a_verified_row_publishes_its_base_and_an_unverified_row_publishes_none() {
    let store = temp("vstore");
    let sa = settings_of("a", &store);
    put(&sa.worktree, "notes.txt", "one", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    put(&sa.worktree, "notes.txt", "two", 1_700_000_100);
    a.publish_all().unwrap();
    let bases = bases_of(&store, "a", "notes.txt");
    assert_eq!(bases.len(), 2);
    assert!(bases[0].is_none() && bases[1].is_some(), "a verified row keeps its base: {bases:?}");
    assert_eq!(flag_of(&a, "notes.txt"), Some(false), "a published row is verified");
    let head = a.files.get("notes.txt").unwrap().clone();
    a.files.insert("notes.txt".into(), crate::Known { unverified: true, ..head });
    put(&sa.worktree, "notes.txt", "three", 1_700_000_200);
    a.publish_paths(&["notes.txt".to_owned()]).unwrap();
    let bases = bases_of(&store, "a", "notes.txt");
    assert_eq!(bases.len(), 3);
    assert!(bases[2].is_none(), "an edit over an unverified row publishes no base: {bases:?}");
    assert_eq!(flag_of(&a, "notes.txt"), Some(false), "the edit is matched against the disk, so the row is verified again");
}

#[test]
fn adopt_worktree_verifies_the_row_whose_bytes_match_and_leaves_an_own_absent_row_unverified_until_the_scan_matched_it() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    put(&sa.worktree, "same.txt", "same", seconds);
    put(&sb.worktree, "mine.txt", "mine", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut first = Replica::open(sb.clone()).unwrap();
    first.publish_all().unwrap();
    drop(first);
    put(&sb.worktree, "same.txt", "same", seconds);
    fs::remove_file(sb.worktree.join("mine.txt")).unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    assert_eq!(flag_of(&b, "same.txt"), Some(false), "adopt_worktree: the bytes are the head's, the row carries the stamp of the match");
    assert_eq!(flag_of(&b, "mine.txt"), Some(true), "adopt_worktree: an own head whose file is gone is adopted without a stamp");
    put(&sb.worktree, "mine.txt", "mine", seconds);
    scan_until_done(&mut b);
    assert_eq!((flag_of(&b, "same.txt"), flag_of(&b, "mine.txt")), (Some(false), Some(false)), "the scan matched the file of the unverified row against the head");
}

#[test]
fn keep_local_and_install_merged_leave_an_unverified_row_and_the_publish_matches_it() {
    let (store, time) = faulty_world();
    let (sa, sb) = (timed("a", &store, &time), timed("b", &store, &time));
    let seconds = time.get() / 1_000;
    let lines = |first: &str, last: &str| format!("{first}\nl2\nl3\nl4\n{last}\n");
    put(&sa.worktree, "m.txt", &lines("l1", "l5"), seconds);
    put(&sa.worktree, "k.txt", "one", seconds);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    time.set(time.get() + 60_000);
    put(&sb.worktree, "k.txt", "local edit", seconds + 30);
    let mut b = Replica::open(sb.clone()).unwrap();
    b.follow_once().unwrap();
    assert_eq!(flag_of(&b, "m.txt"), Some(false), "an applied row is verified by the stamp of its apply");
    assert_eq!(flag_of(&b, "k.txt"), Some(true), "keep_local: the head is the known state of a file that holds other bytes");
    b.publish_all().unwrap();
    assert_eq!(bases_of(&store, "b", "k.txt"), [None], "the publish of a kept edit carries no base");
    assert_eq!(flag_of(&b, "k.txt"), Some(false), "the publish matched the row against the disk");
    time.set(time.get() + 60_000);
    put(&sb.worktree, "m.txt", &lines("l1", "l5 by b"), seconds + 90);
    put(&sa.worktree, "m.txt", &lines("l1 by a", "l5"), seconds + 91);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sb.worktree.join("m.txt")).unwrap(), lines("l1 by a", "l5 by b"));
    assert_eq!(flag_of(&b, "m.txt"), Some(true), "install_merged: the merge is a local edit on top of the head");
    b.publish_all().unwrap();
    assert_eq!(bases_of(&store, "b", "m.txt"), [None], "the publish of a merge carries no base");
    assert_eq!(flag_of(&b, "m.txt"), Some(false));
}

#[test]
fn the_puts_of_a_change_set_land_as_verified_rows_and_its_deletes_as_unverified_rows() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    put(&a.settings.worktree, "s/one.txt", "one", 1_700_000_000);
    put(&a.settings.worktree, "s/two.txt", "two", 1_700_000_000);
    a.publish_all().unwrap();
    mark_set(&store, "a", 2);
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.follow_once().unwrap();
    assert_eq!((flag_of(&b, "s/one.txt"), flag_of(&b, "s/two.txt")), (Some(false), Some(false)), "gate_sets: a put member is learned with the stamp of its install");
    time.set(time.get() + 1_000);
    fs::remove_file(a.settings.worktree.join("s").join("one.txt")).unwrap();
    fs::remove_file(a.settings.worktree.join("s").join("two.txt")).unwrap();
    a.publish_all().unwrap();
    let segment = semio_framework_replica_journal::store::store_paths(&store).origins.join("a").join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    let text = fs::read_to_string(&segment).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let tail = &lines[lines.len() - 2..];
    let id = serde_json::from_str::<Value>(tail[0]).unwrap()["hlc"].as_str().unwrap().to_owned();
    let marked: String = lines[..lines.len() - 2].iter().map(|line| format!("{line}\n")).chain(tail.iter().map(|line| format!("{},\"set\":{{\"id\":\"{id}\",\"size\":2}}}}\n", line.strip_suffix('}').unwrap()))).collect();
    fs::write(&segment, &marked).unwrap();
    let head = semio_framework_replica_journal::read::read_head(&store, "a").unwrap().unwrap();
    fs::write(segment.parent().unwrap().parent().unwrap().join("head.json"), semio_framework_replica_journal::event::Head { bytes: marked.len() as u64, ..head }.to_json()).unwrap();
    for _ in 0..3 { b.follow_once().unwrap(); }
    assert!(!b.settings.worktree.join("s").join("one.txt").exists() && !b.settings.worktree.join("s").join("two.txt").exists());
    assert_eq!((flag_of(&b, "s/one.txt"), flag_of(&b, "s/two.txt")), (Some(true), Some(true)), "gate_sets: a delete member has no bytes to match, its row has no stamp");
}

#[test]
fn the_stage_rows_of_emit_and_settle_are_unverified() {
    use semio_framework_replica_git::stage::{Event as Emit, Host};
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    let path = format!("{}x", semio_framework_replica_git::INDEX_PREFIX);
    let emitted = crate::stage::Hosted::new(&mut a).emit(&[Emit { link: true, path: path.clone(), target: Some("tree 0000".into()) }]);
    assert_eq!(emitted.map(|hlcs| hlcs.len()), Some(1));
    assert_eq!(flag_of(&a, &path), Some(true), "emit: the stage row is the register's own row without a stamp");
    a.files.remove(&path);
    crate::stage::Hosted::new(&mut a).settle(&[path.clone()]);
    assert_eq!(flag_of(&a, &path), Some(true), "settle: the stage row is taken from the register without a stamp");
}

#[test]
fn a_jump_folds_into_the_manifest_only_and_a_cold_seed_adopts_every_row_by_its_bytes() {
    let (_a, mut b, sb, _store) = compacted_pair(0, false);
    let before = b.files.clone();
    b.start_seed("jump");
    while b.seed_active() { b.seed_step(std::time::Duration::from_millis(300)); }
    assert_eq!(b.files, before, "a jump writes rows of the manifest and none of the register");
    drop(b);
    let cold = Replica::open(sb).unwrap();
    let shared: Vec<&crate::Known> = cold.files.iter().filter(|(path, _)| path.starts_with('d') || path.as_str() == "tail.txt").map(|(_, known)| known).collect();
    assert!(shared.len() >= 300, "{} rows", shared.len());
    assert!(shared.iter().all(|known| !known.unverified), "a cold seed adopts a file by its bytes, with the stamp of the match");
}

#[test]
fn a_saved_state_keeps_the_flag_of_every_row_and_the_scan_verifies_the_unverified_row() {
    let store = temp("fstore");
    let settings = settings_of("a", &store);
    put(&settings.worktree, "x/one.txt", "one", 1_700_000_000);
    put(&settings.worktree, "x/two.txt", "two", 1_700_000_000);
    let mut a = Replica::open(settings.clone()).unwrap();
    a.publish_all().unwrap();
    a.files.get_mut("x/two.txt").unwrap().unverified = true;
    assert_eq!(a.save_state(&|| false).unwrap(), 1);
    drop(a);
    let mut b = Replica::open(settings).unwrap();
    assert_eq!((flag_of(&b, "x/one.txt"), flag_of(&b, "x/two.txt")), (Some(false), Some(true)), "the flag of each row survives a restart exactly");
    scan_until_done(&mut b);
    assert_eq!((flag_of(&b, "x/one.txt"), flag_of(&b, "x/two.txt")), (Some(false), Some(false)), "the scan matched the unverified row against the disk");
}
"""
if "fn a_verified_row_publishes_its_base_and_an_unverified_row_publishes_none" not in rd(T):
    wr(T,rd(T).rstrip("\n")+RUST_ENGINE);print("engine tests added")
else: print("engine tests already applied")
RUST_STATE=r"""

#[test]
fn a_log_row_of_an_older_writer_without_the_verified_bit_reads_unverified_and_the_bit_is_what_verifies_it() {
    let record = |unverified: bool| Record::Path { family: Family::Files, path: "p/old.txt".into(), entry: Some(Entry { hlc: "1700000000001-000001-b2".into(), operation: Operation::Put { sha256: [7u8; 32], bytes: 21.0, executable: false }, mtime_ms: Some(1.25), seen_ms: Some(2.5), unverified }) };
    let bytes = |unverified: bool| { let mut out = Vec::new(); wal::encode(&mut out, &record(unverified)); out };
    let flags = "p/old.txt".len() + 4;
    let (verified, unverified) = (bytes(false), bytes(true));
    assert_eq!((verified[flags] & 8, unverified[flags] & 8), (8, 0));
    let mut older = verified.clone();
    older[flags] &= !8;
    assert_eq!(older, unverified, "a row of an older writer is the row without the bit");
    for (payload, want) in [(&verified, false), (&unverified, true), (&older, true)] {
        let records = wal::decode(payload).unwrap();
        assert!(matches!(&records[..], [Record::Path { entry: Some(found), .. }] if found.unverified == want), "{records:?}");
    }
}
"""
S=R+"💾️state/🧪️tests/🦀️.rs"
if "fn a_log_row_of_an_older_writer_without_the_verified_bit" not in rd(S):
    wr(S,rd(S).rstrip("\n")+RUST_STATE);print("state codec test added")
else: print("state codec test already applied")
TS_STATE=r"""
test("a log row of an older writer without the verified bit reads unverified and the bit is what verifies it",()=>{
 const row=(unverified:boolean):WalRecordV1=>({kind:"files",path:"p/old.txt",entry:{hlc:hlcOf(7),operation:"put",sha256:hex(7),bytes:21,executable:false,mtimeMs:1.25,seenMs:2.5,...(unverified?{unverified:true as const}:{})}});
 const bytes=(unverified:boolean):Uint8Array=>[...payloadsV1([row(unverified)])][0]!;
 const at="p/old.txt".length+4,verified=bytes(false),unverified=bytes(true),older=Uint8Array.from(verified);
 expect([verified[at]!&8,unverified[at]!&8]).toEqual([8,0]);
 older[at]=older[at]!&~8;
 expect(Buffer.from(older)).toEqual(Buffer.from(unverified));
 for(const [payload,want] of [[verified,false],[unverified,true],[older,true]] as const){
  const [record]=decodeRecordsV1(payload);
  expect(record?.kind==="files"&&record.entry?.unverified===true).toBe(want);
 }
});
"""
S=R+"💾️state/🧪️tests/🟦️.ts"
if "a log row of an older writer without the verified bit" not in rd(S): wr(S,rd(S).rstrip("\n")+"\n"+TS_STATE);print("state codec test (TS) added")
else: print("state codec test (TS) already applied")
RUST_BOOK=r"""

#[test]
fn a_local_row_carries_the_verified_bit_and_a_row_without_it_reads_unverified() {
    let (mut book, mut table, mut shared) = (Book::new(), Table::new(true), Table::new(false));
    table.set(&mut book, "v.txt", &put("1700000000001-000001-o1", 1)).unwrap();
    table.set(&mut book, "u.txt", &Entry { unverified: true, ..put("1700000000002-000001-o1", 2) }).unwrap();
    shared.set(&mut book, "s.txt", &put("1700000000003-000001-o1", 3)).unwrap();
    let bit = |table: &Table, book: &Book, path: &str| table.flags[book.find(path).unwrap() as usize] & 32;
    assert_eq!((bit(&table, &book, "v.txt"), bit(&table, &book, "u.txt")), (32, 0));
    assert_eq!([table.get(&book, "v.txt"), table.get(&book, "u.txt"), shared.get(&book, "s.txt")].map(|entry| entry.unwrap().unverified), [false, true, false]);
    let id = book.find("v.txt").unwrap() as usize;
    table.flags[id] &= !32;
    assert!(table.get(&book, "v.txt").unwrap().unverified, "a row of an older checkpoint has no verified bit");
}
"""
S=R+"📇️book/🧪️tests/🦀️.rs"
if "fn a_local_row_carries_the_verified_bit" not in rd(S): wr(S,rd(S).rstrip("\n")+RUST_BOOK);print("book table test added")
else: print("book table test already applied")
TS_BOOK=r"""
test("a local row carries the verified bit and a row without it reads unverified, the shared table never does",()=>{
 const book=new ReplicaBookV1(),files=new CompactTableV1(book,true),shared=new CompactTableV1(book,false);
 const entry=(index:number)=>({hlc:`${1_700_000_000_000+index}-000001-o1`,operation:"put" as const,sha256:"11".repeat(32),bytes:3,executable:false,mtimeMs:5.5,seenMs:9000});
 files.set("v.txt",entry(1));files.set("u.txt",{...entry(2),unverified:true as const});shared.set("s.txt",entry(3));
 expect([files.get("v.txt")!.unverified,files.get("u.txt")!.unverified,shared.get("s.txt")!.unverified]).toEqual([undefined,true,undefined]);
 files.columns(book.count).flags[book.find("v.txt")!]&=~32;
 expect(files.get("v.txt")!.unverified).toBe(true);
});
"""
S=R+"📇️book/🧪️tests/🟦️.ts"
if "a local row carries the verified bit" not in rd(S): wr(S,rd(S).rstrip("\n")+"\n"+TS_BOOK);print("book table test (TS) added")
else: print("book table test (TS) already applied")
import os,shutil
D=R+"🧪️tests/🔖️register-flag.ts";SRC=os.path.join(os.path.dirname(os.path.abspath(__file__)),"register-flag.test.ts.txt")
if not os.path.exists(D) or rd(D)!=open(SRC,encoding="utf8").read():
    if not dry: shutil.copyfile(SRC,D)
    print("TS scenarios (keep, join, change set, base) installed as 🧪️tests/🔖️register-flag.ts")
else: print("TS scenarios already applied")
