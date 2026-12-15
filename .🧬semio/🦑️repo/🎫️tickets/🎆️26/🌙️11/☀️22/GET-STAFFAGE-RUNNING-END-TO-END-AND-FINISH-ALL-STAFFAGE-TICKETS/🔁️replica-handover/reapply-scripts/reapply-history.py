B=__import__("os").environ.get("SEMIO_ROOT",__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"")+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
def ensure(path,items):
    s=open(B+path,encoding="utf8").read()
    for name,marker,old,new in items:
        if marker in s: print("already",name); continue
        assert s.count(old)==1,(name,s.count(old))
        s=s.replace(old,new,1); print("applied",name)
    open(B+path,"w",encoding="utf8").write(s)
load_ring_doc="    /// 🗃️ Loads the recent-hash ring and the snapshot jump time"
history_fn='''    /// 📜️ Whether an event of any origin in the store put exactly these bytes at `path`: a blob alone proves nothing, because a daemon killed between staging and publishing leaves its own unpublished bytes there.
    fn history_holds(&self, path: &str, sha256: &str) -> bool {
        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return false };
        origins.flatten().any(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().any(|segment| fs::read_to_string(segment.path()).is_ok_and(|text| text.lines().filter(|line| line.contains(sha256)).filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).any(|event| event.path == path && matches!(&event.operation, Operation::Put { sha256: held, .. } if held == sha256)))))
    }

'''
stored_fn='''    /// 🗂️ Every path some event of any origin in the store put or linked: a restart keeps only the manifest rows that still wait to be applied, so a row the replica applied or published before is told from a phantom by the store, not by the manifest.
    fn stored_put_paths(&self) -> HashSet<String> {
        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return HashSet::new() };
        origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter(|event| matches!(event.operation, Operation::Put { .. } | Operation::Link { .. })).map(|event| event.path).collect::<Vec<_>>()).collect()
    }

'''
guard_old="if head != sha256 && (by_others || ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None, true, false)) { report.retry.push(path.clone()); continue; }"
guard_new="if head != sha256 && ((by_others && self.history_holds(path, &sha256)) || ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None, true, false)) { report.retry.push(path.clone()); continue; }"
ensure("⚙️engine/🦀️.rs",[
 ("rule1 history proof","unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64) && self.history_holds(path, &sha256)) {","unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64)) {","unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64) && self.history_holds(path, &sha256)) {"),
 ("fn history_holds","    fn history_holds(&self",load_ring_doc,history_fn+load_ring_doc),
 ("fn stored_put_paths","    fn stored_put_paths(&self",load_ring_doc,stored_fn+load_ring_doc),
 ("stored local","let mut stored: Option<HashSet<String>> = None;","        let mut folded: Option<HashMap<String, String>> = None;\n        let mut ordered: Vec<&String> = paths.iter().collect();\n","        let mut folded: Option<HashMap<String, String>> = None;\n        let mut stored: Option<HashSet<String>> = None;\n        let mut ordered: Vec<&String> = paths.iter().collect();\n"),
 ("delete guard","stored.get_or_insert_with(|| self.stored_put_paths())","if matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. } | Operation::Link { .. })) { deletions.push(path.clone()); }","if matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. } | Operation::Link { .. })) || stored.get_or_insert_with(|| self.stored_put_paths()).contains(path) { deletions.push(path.clone()); }"),
 ("held-by-others guard","(by_others && self.history_holds(path, &sha256)) ||",guard_old,guard_new)])
ts_fn='''/** 📜️ Whether an event of any origin in the store put exactly these bytes at `path`: a blob alone proves nothing, because a daemon killed between staging and publishing leaves its own unpublished bytes there; only looked up when the blob existed before this stage and the path has a head that differs (twin of `history_holds`). */
async function historicV1(replica:ReplicaV1,path:string,sha256:string,created:boolean):Promise<boolean>{
 const head=replica.manifest.get(path);
 if(created||head?.operation!=="put"||head.sha256===sha256||!publishedByOthersV1(replica,sha256,false))return false;
 const {storeRoot}=replica.settings;
 for(const origin of await listOriginsV1(storeRoot)){
  let from:{segment:number;bytes:number}={segment:0,bytes:0};
  for(;;){
   const spans=await readEventSpansV1(storeRoot,origin,from,undefined,undefined,5000).catch(()=>undefined);
   if(spans===undefined||spans.events.length===0)break;
   if(spans.events.some(event=>event.path===path&&event.operation==="put"&&event.sha256===sha256))return true;
   if(spans.cursor.segment===from.segment&&spans.cursor.bytes===from.bytes)break;
   from=spans.cursor;
  }
 }
 return false;
}

'''
pa="async function prepare(replica:ReplicaV1,job:Job,"
ensure("🟦️.ts",[
 ("Prepared type","historic?:boolean}>;","touch:boolean;published?:boolean}>;","touch:boolean;published?:boolean;historic?:boolean}>;"),
 ("historic hash","historic:await historicV1(replica,entry.path,hash.sha256,stored.created)","published:publishedByOthersV1(replica,hash.sha256,stored.created)}:unstable();","published:publishedByOthersV1(replica,hash.sha256,stored.created),historic:await historicV1(replica,entry.path,hash.sha256,stored.created)}:unstable();"),
 ("historic stored","historic:await historicV1(replica,entry.path,stored.sha256,stored.created)","published:publishedByOthersV1(replica,stored.sha256,stored.created)}:unstable();","published:publishedByOthersV1(replica,stored.sha256,stored.created),historic:await historicV1(replica,entry.path,stored.sha256,stored.created)}:unstable();"),
 ("unproven uses historic","unprovenRevertIsStaleV1(headRow.sha256,item.sha256,item.historic===true,","unprovenRevertIsStaleV1(headRow.sha256,item.sha256,item.published===true,","unprovenRevertIsStaleV1(headRow.sha256,item.sha256,item.historic===true,"),
 ("fn historicV1","async function historicV1(",pa,ts_fn+pa)])
ensure("⚙️engine/🦀️.rs",[
 ('history local','let mut history: Option<HashSet<String>> = None;','        let mut stored: Option<HashSet<String>> = None;\n','        let mut stored: Option<HashSet<String>> = None;\n        let mut history: Option<HashSet<String>> = None;\n'),
 ('by_others hashed','self.published_by_others(&hashed.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&hashed.sha256)','let by_others = self.published_by_others(&hashed.sha256, stored.created);','let by_others = self.published_by_others(&hashed.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&hashed.sha256);'),
 ('by_others stored','self.published_by_others(&stored.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&stored.sha256)','let by_others = self.published_by_others(&stored.sha256, stored.created);','let by_others = self.published_by_others(&stored.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&stored.sha256);'),
 ("fn stored_shas","    fn stored_shas(&self",load_ring_doc,'    /// 🧬️ The content hash of every put some event of any origin in the store carries: blobs without an event are the unpublished bytes of a daemon that died between staging and publishing, not content of others.\n    fn stored_shas(&self) -> HashSet<String> {\n        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return HashSet::new() };\n        origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter_map(|event| match event.operation { Operation::Put { sha256, .. } => Some(sha256), _ => None }).collect::<Vec<_>>()).collect()\n    }\n\n'+load_ring_doc)])
ensure("🟦️.ts",[
 ('proven hash','published:await publishedProvenV1(replica,hash.sha256,stored.created)','published:publishedByOthersV1(replica,hash.sha256,stored.created),historic','published:await publishedProvenV1(replica,hash.sha256,stored.created),historic'),
 ('proven stored','published:await publishedProvenV1(replica,stored.sha256,stored.created)','published:publishedByOthersV1(replica,stored.sha256,stored.created),historic','published:await publishedProvenV1(replica,stored.sha256,stored.created),historic'),
])
