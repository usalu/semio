import sys,os
root=sys.argv[1]
M=os.path.join(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica')
def edit(rel,fn):
    p=os.path.join(M,rel); s=open(p,encoding='utf8').read(); t=fn(s); assert t!=s,rel; open(p,'w',encoding='utf8').write(t)
def eng(s):
    s=s.replace("reader: None, settings };","reader: None, follow_cursor: None, settings };",1)
    return s.replace("    pub(crate) reader: Option<Reader>,\n","    pub(crate) reader: Option<Reader>,\n    pub(crate) follow_cursor: Option<(String, String)>,\n",1)
edit('⚙️engine/🦀️.rs',eng)
def fol(s):
    s=s.replace("pub struct Followed { pub applied: u64, pub dropped: u64, pub kept: u64 }","""pub struct Followed { pub applied: u64, pub dropped: u64, pub kept: u64, pub more: bool }

/// ⏱️ How much one follow turn may do before it hands the thread back: at most `paths` paths and `slice` of wall time, and none once `stop` answers true. The unbounded budget settles the whole queue in one call.
pub struct Budget<'a> { pub paths: usize, pub slice: Option<std::time::Duration>, pub stop: &'a dyn Fn() -> bool }

impl Budget<'static> {
    pub fn unbounded() -> Self { Self { paths: usize::MAX, slice: None, stop: &|| false } }
}""",1)
    a=s.index("    pub fn follow_once(&mut self)"); b=s.index("        for path in queue {")
    head=open(sys.argv[2],encoding='utf8').read()
    s=s[:a]+head+s[b:]
    s=s.replace("        for path in queue {\n            let entry = self.manifest[&path].clone();","""        for path in queue {
            if bounded && handled > 0 && ((budget.stop)() || budget.slice.is_some_and(|slice| started.elapsed() >= slice)) { break; }
            handled += 1;
            let entry = self.manifest[&path].clone();
            if bounded { self.follow_cursor = Some((entry.hlc.clone(), path.clone())); }""",1)
    i=s.rindex("        Ok(followed)\n    }\n}")
    return s[:i]+"        followed.more = bounded && (handled < total || total == budget.paths);\n"+s[i:]
edit('⚙️engine/🛬️follow/🦀️.rs',fol)
def dae(s):
    s=s.replace("use semio_framework_replica_engine::{rules::walk_yield,","use semio_framework_replica_engine::{follow::Budget, rules::walk_yield,",1)
    s=s.replace("struct Clock { follow: u64,","struct Clock { backlog: u64, follow: u64,",1).replace("let mut clock = Clock { follow: 0,","let mut clock = Clock { backlog: 0, follow: 0,",1)
    s=s.replace("    let mut walk_deferrals = 0u32;\n","    let mut walk_deferrals = 0u32;\n    let mut incoming: (u64, f64) = (0, 0.0);\n",1)
    a=s.index("                let sliced = Instant::now();\n                while now >= clock.follow"); b=s.index("                laps.mark(\"follow\");")
    new='''                while now >= clock.follow {
                    clock.follow = now + pace("pollMilliseconds");
                    if now >= incoming.0 { incoming = (now + 5000, replica.queue.iter().filter_map(|path| match &replica.manifest.get(path)?.operation { Operation::Put { bytes, .. } => Some(*bytes as f64), _ => None }).sum()); }
                    if !replica.queue.is_empty() && disk.check(incoming.1).short { failures.note("disk-short", now); break; }
                    let stop = || { if let Some(pulse) = pulse { pulse.turn(wall_ms()); } cancelled() };
                    let followed = replica.follow_within(&Budget { paths: pace("followChunk") as usize, slice: Some(Duration::from_millis(pace("followSliceMilliseconds"))), stop: &stop })?;
                    if followed.applied + followed.dropped + followed.kept > 0 { dirty = true; busy = true; tree.bump(); emit(notice("applied", "daemon.applied", &[("applied", followed.applied.to_string()), ("dropped", followed.dropped.to_string())])); }
                    if followed.more { busy = true; clock.follow = 0; if wall_ms() >= clock.backlog + 5000 { clock.backlog = wall_ms(); emit(notice("progress", "daemon.follow.progress", &[("queued", replica.queue.len().to_string())])); } }
                    break;
                }
'''
    return s[:a]+new+s[b:]
edit('🏃️daemon/🦀️.rs',dae)
def sch(s):
    s=s.replace('"followSliceMilliseconds": 2000','"followSliceMilliseconds": 500',1)
    return s.replace('    "followSliceMilliseconds": 500,\n','    "followSliceMilliseconds": 500,\n    "followChunk": 256,\n',1)
edit('🏃️daemon/🧬️schema/🔣️.json',sch)
def txt(s): return s.replace('  "daemon.applied": {','''  "daemon.follow.progress": {
   "en": "Applying the incoming queue: {queued} path(s) still waiting.",
   "de": "Eingehende Warteschlange wird angewendet: {queued} Pfad(e) warten noch."
  },
  "daemon.applied": {''',1)
edit('🏃️daemon/📖️texts/🔣️.json',txt)
