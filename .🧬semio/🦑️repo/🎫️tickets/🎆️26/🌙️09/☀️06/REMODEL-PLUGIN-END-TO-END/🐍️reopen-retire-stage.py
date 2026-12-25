import pathlib, shutil
h=pathlib.Path.home()/".rb"; w=h/"work/reopen-retire"
M="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration"
T=f"{M}/🧬️hydration-types-constructors-and-drive/🦀️.rs"
F=f"{M}/🚶️hydration-step/🏁️retirement-and-finish/🦀️.rs"
def edit(rel,pairs):
    for side in ("base","new"):
        p=w/side/rel
        if not p.exists():
            p.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(h/"rm"/rel,p)
    p=w/"new"/rel; t=p.read_text()
    for a,b in pairs:
        assert t.count(a)==1,(rel,a,t.count(a)); t=t.replace(a,b)
    p.write_text(t)
edit(T,[
("""    pub(super) replay_done: u64,
""","""    pub(super) replay_done: u64,
    /// 🧹️ Turns that released something of a retired owner: a retirement moves no cursor, and this is what shows that it advances.
    pub(super) retired: u64,
"""),
("""            replay_done: 0,
""","""            replay_done: 0,
            retired: 0,
"""),
("""        [self.phase as u64, self.record_index""","""        [self.phase as u64 | (self.retired << 8), self.record_index"""),
("""        drive_hydration_retirement(&mut self.active, cx, grant)
""","""        let before = cx.retained_progress();
        let driven = drive_hydration_retirement(&mut self.active, cx, grant);
        self.note_retired(cx, before);
        driven
    }

    /// 🧹️ Counts a turn that moved bytes or items of a retired owner since `before`.
    pub(super) fn note_retired(&mut self, cx: &StepContext<'_>, before: RetainedCloneProgress) {
        if cx.retained_progress() != before {
            self.retired = self.retired.wrapping_add(1);
        }
"""),
("""        format!("hydration[phase={:?} record={}""","""        format!("hydration[retired={} phase={:?} record={}"""),
("""diagnostic={:?} last_wait=[{}]]", self.phase,""","""diagnostic={:?} last_wait=[{}]]", self.retired, self.phase,"""),
])
edit(F,[
("""        match drive_hydration_runtime(runtime, &owners.initial_snapshot_retirement, cx, grant) {
            Ok(true) => {""","""        let before = cx.retained_progress();
        let driven = drive_hydration_runtime(runtime, &owners.initial_snapshot_retirement, cx, grant);
        self.note_retired(cx, before);
        match driven {
            Ok(true) => {"""),
])
