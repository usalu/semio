import pathlib, shutil
h=pathlib.Path.home()/".rb"; w=h/"work/reopen-retire"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load"
R=f"{P}/🦀️.rs"; F=f"{P}/🧪️tests/🧍️idle-watch/🔣️.json"
def stage(rel):
    for side in ("base","new"):
        p=w/side/rel
        if not p.exists():
            p.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(h/"rm"/rel,p)
    return w/"new"/rel
p=stage(R); t=p.read_text()
def rep(a,b):
    global t
    assert t.count(a)==1,(a,t.count(a)); t=t.replace(a,b)
rep("""pub struct LoadIdleWatch {
    mark: Option<[u64; 9]>,
    since_us: u64,
}""","""pub struct LoadIdleWatch {
    mark: Option<[u64; 9]>,
    last_us: u64,
    waited_us: u64,
}""")
rep("""    /// 🧍️ Observes the cursor after a turn at `now_us` and answers whether it has stood still for the ceiling.""","""    /// 🧍️ Observes the cursor after a turn at `now_us` and answers whether it has stood still for the ceiling of awake time:
    /// one gap between two turns counts at most [`STALL_WAIT_CREDIT_US`], so a suspended or busy host is no stall.""")
rep("""            *self = Self { mark: Some(mark), since_us: now_us };
            return false;
        }
        now_us.saturating_sub(self.since_us) >= DOCUMENT_LOAD_IDLE_CEILING_US""","""            *self = Self { mark: Some(mark), last_us: now_us, waited_us: 0 };
            return false;
        }
        self.waited_us = self.waited_us.saturating_add(now_us.saturating_sub(self.last_us).min(STALL_WAIT_CREDIT_US));
        self.last_us = now_us;
        self.waited_us >= DOCUMENT_LOAD_IDLE_CEILING_US""")
if "STALL_WAIT_CREDIT_US: u64" not in t:
    rep("""pub const STALL_WAIT_TICK_US: u64 = 1_000;
""","""pub const STALL_WAIT_TICK_US: u64 = 1_000;

/// 💳️ The most wall time one observation of a stalled whole-document wait counts for.
#[doc(hidden)]
pub const STALL_WAIT_CREDIT_US: u64 = 5_000_000;
""")
p.write_text(t)
q=stage(F)
def turns(rows): return ", ".join('{ "at": %d, "cursor": %d, "faults": %s }'%(a,c,"true" if f else "false") for a,c,f in rows)
burn=[(i*5000000,1,False) for i in range(6)]+[(29999999,1,False),(30000000,1,True)]
moved=[(0,1,False),(29000000,2,False)]+[(29000000+i*5000000,2,False) for i in range(1,6)]+[(58999999,2,False),(59000000,2,True)]
slept=[(0,1,False),(35354000,1,False),(900000000,1,False)]
q.write_text('{\n  "comment": "🧍️ Each turn gives the clock and the cursor after it; `faults` says whether the load faults on that turn. One gap between turns counts at most 5 s.",\n  "runs": [\n    { "id": "burning-fuel-without-moving-faults", "turns": [ %s ] },\n    { "id": "a-moved-cursor-restarts-the-wait", "turns": [ %s ] },\n    { "id": "a-suspended-host-is-no-stall", "turns": [ %s ] }\n  ]\n}\n'%(turns(burn),turns(moved),turns(slept)))
