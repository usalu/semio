import re,sys
E=__import__("os").environ.get("SEMIO_ROOT",__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"")+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/"
def patch(path,pairs):
    s=open(path,encoding="utf8").read()
    for name,old,new in pairs:
        if (new in s and (name != "adopt" or old not in s)) or (name == "rule1" and "no write after the last sync proves" in s): print("already",name); continue
        assert s.count(old)==1,(name,s.count(old))
        s=s.replace(old,new,1); print("applied",name)
    open(path,"w",encoding="utf8").write(s)
adopt_final="""            let own_absent = meta.is_none() && hlc::parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin);
            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry }); }
            else if own_absent { self.files.insert(path, Known { mtime_ms: 0.0, seen_ms: None, entry }); }
"""
rule1_anchor="            if let Some(known) = current.as_ref().filter(|_| !revert) {\n                if let Operation::Put { sha256: held, .. } = &known.entry.operation {\n                    let published_before"
rule1='''            if !revert && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                let head = match self.manifest.get(path) { Some(entry) if matches!(entry.operation, Operation::Put { .. }) => Some(entry.clone()), _ => None };
                let head_sha = head.as_ref().and_then(|entry| match &entry.operation { Operation::Put { sha256: held, .. } => Some(held.as_str()), _ => None });
                let register = current.as_ref().map(|known| (known.mtime_ms as u64, known.seen_ms.map(|seen| seen as u64)));
                if let Some(head) = head.as_ref().filter(|_| unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64)) {
                    let _ = follow::keep_lost(self, path, &target, &head.hlc);
                    let reason = format!("content {} is an earlier version that no write after the last sync proves, the head stays", &sha256[..12.min(sha256.len())]);
                    self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: Some(path.clone()), segment: None, byte: None, event: None, reason, since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
                    updates.push((path.clone(), Known { entry: head.clone(), mtime_ms, seen_ms: Some(wall_ms) }));
                    self.echo_restores.insert(path.clone());
                    self.queue.insert(path.clone());
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
'''
base_old="            let base = recorded.map(|row| row.0);\n"
base_new='''            let adopted = self.adopted_edits.remove(path);
            let base = match (recorded.map(|row| row.0), adopted) {
                (Some(row), _) => Some(row),
                (None, Some(head)) if matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { sha256: now, .. }) if *now == head) => Some(head),
                (None, Some(_)) => { self.queue.insert(path.clone()); continue; }
                (None, None) => None,
            };
'''
adopt_old='''            let own = hlc::parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin);
            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry }); }
            else if own { self.files.insert(path, Known { mtime_ms: 0.0, seen_ms: None, entry }); }
'''
adopt_new='''            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry }); }
            else if let (Operation::Put { sha256: head, .. }, Some(meta)) = (&entry.operation, &meta) {
                let unknown = meta.is_file() && hash_file(&target).is_ok_and(|hashed| hashed.stable && !blob_path(&self.settings.store, &hashed.sha256).is_ok_and(|blob| blob.exists()));
                if unknown { self.adopted_edits.insert(path, head.clone()); }
            }
'''
s=open(E+"🦀️.rs",encoding="utf8").read()
init_m=re.search(r"stale_refused: 0, probati",s)
pairs=[("import","use semio_framework_replica_tiers::{breach_authority_verdict,","use semio_framework_replica_tiers::{unproven_revert_is_stale, breach_authority_verdict,"),
("rule1",rule1_anchor,rule1+rule1_anchor),
("adopt",adopt_old,adopt_final),
]
patch(E+"🦀️.rs",pairs)
