import sys,os
root=sys.argv[1]
S=os.path.join(root,'🔁️replica/🧳️engine-sets/🦀️.rs');F=os.path.join(root,'🔁️replica/🛬️engine-follow/🧳️sets/🦀️.rs')
def sub(s,a,b):
    assert s.count(a)==1,a[:80]
    return s.replace(a,b,1)
s=open(S).read()
s=sub(s,'pub enum State { Ready, Missing, Conflict, Superseded, Foreign }','pub enum State { Ready, Missing, Conflict, Superseded, Foreign }\n\n/// 📊️ Where an open change set stands (schema `SetCounts`): waiting for a missing member, staging its blobs for the commit, or held by a veto, a deferral, a short volume or a failed commit.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Condition { Waiting, Staging, Held }\n\n/// 📊️ The open change sets by condition (daemon progress): an open set the gate has not judged yet is counted in `open` only.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct SetCounts { pub open: usize, pub waiting: usize, pub staging: usize, pub held: usize }')
s=sub(s,'pub struct Sets { rows: HashMap<String, Row>, owners: HashMap<String, String> }','pub struct Sets { rows: HashMap<String, Row>, owners: HashMap<String, String>, conditions: HashMap<String, Condition> }')
s=sub(s,'    /// 🧹️ Forgets a set that was applied or released.\n    pub fn drop_set(&mut self, id: &str) {','''    /// 📊️ Records where an open set stands, or clears it with `None`.
    pub fn mark(&mut self, id: &str, condition: Option<Condition>) {
        match condition { Some(condition) => { self.conditions.insert(id.to_owned(), condition); } None => { self.conditions.remove(id); } }
    }

    /// 📊️ The open sets by condition (twin of `setCountsV1`).
    pub fn counts(&self) -> SetCounts {
        let mut counts = SetCounts { open: self.rows.len(), ..SetCounts::default() };
        for id in self.rows.keys() { match self.conditions.get(id) { Some(Condition::Waiting) => counts.waiting += 1, Some(Condition::Staging) => counts.staging += 1, Some(Condition::Held) => counts.held += 1, None => {} } }
        counts
    }

    /// 🧹️ Forgets a set that was applied or released.
    pub fn drop_set(&mut self, id: &str) {
        self.conditions.remove(id);''')
s=sub(s,'    fn file(path: &str, text: &str) -> File {','''    fn member(path: &str, hlc: &str) -> Member { Member { path: path.to_owned(), hlc: hlc.to_owned(), sha256: None, base: None } }

    #[test]
    fn the_counts_name_each_open_set_once_by_its_condition_and_a_dropped_set_leaves_them() {
        let mut sets = Sets::default();
        for (id, size) in [("1-0-a", 2), ("2-0-a", 2), ("3-0-a", 2), ("4-0-a", 2)] { sets.note(id, size, member(&format!("{id}.txt"), id), 0); }
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 0, staging: 0, held: 0 });
        sets.mark("1-0-a", Some(Condition::Waiting));
        sets.mark("2-0-a", Some(Condition::Staging));
        sets.mark("3-0-a", Some(Condition::Held));
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 1, staging: 1, held: 1 });
        sets.mark("2-0-a", Some(Condition::Held));
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 1, staging: 0, held: 2 });
        sets.drop_set("3-0-a");
        sets.mark("1-0-a", None);
        assert_eq!(sets.counts(), SetCounts { open: 3, waiting: 0, staging: 0, held: 1 });
    }

    fn file(path: &str, text: &str) -> File {''')
open(S,'w').write(s)
f=open(F).read()
f=sub(f,'use semio_framework_replica_engine_sets::{commit_set, gate_record, File, Member, State};','use semio_framework_replica_engine_sets::{commit_set, gate_record, Condition, File, Member, State};')
f=sub(f,'            SetVerdict::Release | SetVerdict::Abandon => { replica.sets_mut().drop_set(&id); continue; }','            SetVerdict::Release | SetVerdict::Abandon => { replica.sets_mut().drop_set(&id); continue; }\n            SetVerdict::Wait | SetVerdict::Escalate => { replica.sets_mut().mark(&id, Some(Condition::Waiting)); for (member, state) in &states { if *state != State::Foreign { turn.held.insert(member.path.clone()); } } continue; }')
f=sub(f,'            _ => { for (member, state) in &states {','            _ => { replica.sets_mut().mark(&id, Some(Condition::Held)); for (member, state) in &states {')
f=sub(f,'        let ready: Vec<&Member> = states.iter()','        replica.sets_mut().mark(&id, Some(Condition::Staging));\n        let ready: Vec<&Member> = states.iter()')
f=sub(f,'        if broken { for member in &ready {','        if broken { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready {')
f=sub(f,'        if !(budget.room)(total) { for member in &ready {','        if !(budget.room)(total) { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready {')
f=sub(f,'        if !commit_set(&worktree, &id, &files, budget.stop, &|_, _| {}).unwrap_or(false) { for member in &ready {','        if !commit_set(&worktree, &id, &files, budget.stop, &|_, _| {}).unwrap_or(false) { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready {')
open(F,'w').write(f)
print("applied progress to",root)
