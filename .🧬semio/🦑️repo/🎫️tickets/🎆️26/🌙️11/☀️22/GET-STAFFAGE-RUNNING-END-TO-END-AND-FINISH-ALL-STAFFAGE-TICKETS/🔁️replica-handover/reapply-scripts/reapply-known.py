B=__import__("os").environ.get("SEMIO_ROOT",__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"")+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
def ensure(path,items):
    s=open(B+path,encoding="utf8").read()
    for name,marker,old,new in items:
        if marker in s: print("already",name); continue
        assert s.count(old)==1,(name,s.count(old))
        s=s.replace(old,new,1); print("applied",name)
    open(B+path,"w",encoding="utf8").write(s)
doc="    /// 🗃️ Loads the recent-hash ring and the snapshot jump time"
fn='''    /// 🧬️ Whether an event of any origin in the store carries these bytes as a put, per state of the folded events: bytes no event carries are not older content of anyone (a staged blob of a dead daemon, a genuine edit made while down).
    pub fn event_knows(&self, sha256: &str) -> bool {
        let key = self.stats.folded_events;
        let mut cache = self.shas_cache.borrow_mut();
        if cache.as_ref().is_none_or(|(held, _)| *held != key) { *cache = Some((key, self.stored_shas())); }
        cache.as_ref().is_some_and(|(_, shas)| shas.contains(sha256))
    }

'''
ensure("⚙️engine/🦀️.rs",[
 ("field","    pub(crate) shas_cache:","    pub(crate) reasserted: HashSet<String>,\n","    pub(crate) reasserted: HashSet<String>,\n    pub(crate) shas_cache: std::cell::RefCell<Option<(u64, HashSet<String>)>>,\n"),
 ("init","shas_cache: Default::default(), ","lineage: lineage::Lineage::default(), ","lineage: lineage::Lineage::default(), shas_cache: Default::default(), "),
 ("fn event_knows","pub fn event_knows(&self",doc,fn+doc)])
ensure("⚙️engine/🛬️follow/🦀️.rs",[("impl","fn event_knows(&self, sha256: &str) -> bool { Replica","    fn receive_only(&self) -> bool { self.receive_only }\n","    fn receive_only(&self) -> bool { self.receive_only }\n    fn event_knows(&self, sha256: &str) -> bool { Replica::event_knows(self, sha256) }\n")])
old="|| is_older_copy(&target, &replica.settings().store, hlc, known.as_ref().filter(|held| matches!(held.entry.operation, Operation::Put { .. })).map(|held| held.mtime_ms as u64)));"
new="|| (is_older_copy(&target, &replica.settings().store, hlc, known.as_ref().filter(|held| matches!(held.entry.operation, Operation::Put { .. })).map(|held| held.mtime_ms as u64)) && (known.is_some() || hash_file(&target).is_ok_and(|hashed| replica.event_knows(&hashed.sha256)))));"
ensure("🛬️engine-follow/🦀️.rs",[("trait","    fn event_knows(&self, sha256: &str) -> bool;\n","    fn receive_only(&self) -> bool;\n","    fn receive_only(&self) -> bool;\n    fn event_knows(&self, sha256: &str) -> bool;\n"),("older","replica.event_knows(&hashed.sha256)",old,new)])
