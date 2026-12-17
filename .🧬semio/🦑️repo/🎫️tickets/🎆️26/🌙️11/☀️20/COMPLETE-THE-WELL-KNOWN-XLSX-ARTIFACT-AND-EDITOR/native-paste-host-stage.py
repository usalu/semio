from pathlib import Path
import hashlib
import json

root = Path(__file__).parent / "🗑️generated"
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
snap = root / "worksheet-reserved-cursor"
resume = root / "reserved-erased-resume"
paste = root / "clipboard-paste-factory"
read = root / "reserved-store-read-loan"
out = root / "native-paste-host"
out.mkdir(exist_ok=True)
digest = lambda data: hashlib.sha256(data).hexdigest()
original = json.loads((resume / "inputs.json").read_text())
paste_original = json.loads((paste / "inputs.json").read_text())
files = []

def once(text, old, new):
    assert text.count(old) == 1, (old, text.count(old))
    return text.replace(old, new)

def put(filename, path, text):
    prior = (overlay / path).read_bytes()
    candidate = text.encode()
    (out / filename).write_bytes(candidate)
    files.append({"file": filename, "source": path, "preimage": digest(prior), "candidate": digest(candidate)})

def prior_path(key):
    return original[key]["path"]

base = (snap / "reserved-work.rs").read_text()
resumable = (resume / "reserved.rs").read_text()
owned_start = " cx.original_source_parent()?;if let Some(body)=receiving.as_ref(){"
old_resume = next(line for line in base.splitlines() if line.startswith(owned_start))
new_resume = next(line for line in resumable.splitlines() if line.startswith(owned_start))
base = once(base, old_resume, new_resume)

base = once(base, "pub trait ArtifactReservedWork<A:ArtifactApp>:Default+Send+'static{", """pub trait ArtifactReservedWork<A:ArtifactApp>:Default+Send+'static{
 /// 🧭️ Captures an original snapshot lease when this work traverses immutable Store state across turns.
 const NEEDS_ORIGINAL_SNAPSHOT: bool = false;""")
base = once(base, "fn close_step_with_snapshot(&mut self,_request:&ArtifactReservedToolJobRequest<A>,", "fn close_step_with_snapshot(&mut self,_request:&mut ArtifactReservedToolJobRequest<A>,")
base = once(base, "snapshot_guard:ArtifactReservedSnapshotGuard,decoder:", "snapshot_guard:Option<ArtifactReservedSnapshotGuard>,decoder:")

start = base.index("  let read_lease=") if "  let read_lease=" in base else base.index(" let read_lease=")
end = base.index("\n semio_framework_job::admit_original_construction_settled", start)
base = base[:start] + """ let snapshot_guard = if W::NEEDS_ORIGINAL_SNAPSHOT {
  let read = &original.snapshot_read;
  let lease = read.lease_identity().ok_or_else(|| ValueError::invariant("reserved request read lease is absent"))?;
  let root = read.try_get().ok_or_else(|| ValueError::invariant("reserved request read root is absent"))?;
  if !std::ptr::eq(root, original.snapshot.as_ref()) {
   return Err(ValueError::invariant("reserved request read differs from its original snapshot").into());
  }
  let revision = original.canonical_base_revision;
  let store_generation = original.store_generation;
  let epoch = store::os_store::snapshot_read::OriginalReadEpochCheck::new(read, store_generation, revision)?;
  Some(ArtifactReservedSnapshotGuard { source: binding, lease, root: std::ptr::from_ref(root) as usize, revision, store_generation, epoch })
 } else {
  None
 };
 let bytes = size_of::<ArtifactReservedRequestJob<A, W>>();""" + base[end:]
base = once(base, "snapshot_guard:ArtifactReservedSnapshotGuard{source:binding,lease:read_lease,root:snapshot_root,revision,store_generation,epoch}", "snapshot_guard")

a = base.index(" fn step<'a>", base.index("impl<A:ArtifactApp,W:ArtifactReservedWork<A>> InteractiveJob for"))
b = base.index("\n fn borrow_outcome", a)
base = base[:a] + """ fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,claim:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{
  if !self.source.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){
   return InteractiveJobStep::from_callback(Err(ValueError::invariant("reserved job refused another original caller").into()));
  }
  if self.closing||cx.is_cancelled(){return InteractiveJobStep::from_callback(JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into))}
  let Some(request)=self.request.as_mut()else{
   return InteractiveJobStep::from_callback(Err(ValueError::invariant("reserved job lost its original request").into()));
  };
  if !request.source_binding.matches(cx){
   return InteractiveJobStep::from_callback(Err(ValueError::invariant("reserved job refused another original request").into()));
  }
  let work=self.work.as_mut().expect("admitted reserved worker");
  match self.snapshot_guard.as_mut(){
   Some(guard)=>{
    if let Err(error)=guard.lend_original(request,cx){return InteractiveJobStep::from_callback(Err(error));}
    work.step_with_snapshot(request,guard,cx,claim)
   }
   None=>work.step(request,cx,claim),
  }
 }""" + base[b:]

base = once(base, "return work.close_demands_with_snapshot(request,body)", "return match self.snapshot_guard.as_ref(){Some(_)=>work.close_demands_with_snapshot(request,body),None=>work.close_demands(body)}")
base = once(base, """            let request = self.request.as_ref().ok_or_else(|| ValueError::invariant("reserved work lost its original retire request"))?;
            let step = work.close_step_with_snapshot(request, &self.snapshot_guard, cx)?.admit(grant, work.terminal_is_empty())?;""",
"""            let request = self.request.as_mut().ok_or_else(|| ValueError::invariant("reserved work lost its original retire request"))?;
            let step = match self.snapshot_guard.as_ref() {
                Some(guard) => {
                    guard.lend_original(request,cx)?;
                    work.close_step_with_snapshot(request, guard, cx)?
                }
                None => work.close_step(cx)?,
            }.admit(grant, work.terminal_is_empty())?;""")
needle = "impl<A:ArtifactApp,W:ArtifactReservedWork<A>> ArtifactReservedRequestJob<A,W>{"
start = resumable.index("/// 🔁 Resumes the same authenticated")
end = resumable.index(needle,start)
base = once(base, needle, resumable[start:end]+needle)
start = resumable.index(" fn original_reserved_construction(")
end = resumable.index("\n fn original_reserved_action_id",start)
base = once(base, " fn original_reserved_action_id(&self)->Option<&str>{", resumable[start:end]+"\n fn original_reserved_action_id(&self)->Option<&str>{")
put("reserved-work.rs", prior_path("reserved"), base)

job = (read / "reserved-tool-job.rs").read_text()
job = once(job, "ArtifactReservedWork,ArtifactReservedRequestJob,admit_reserved_work", "ArtifactReservedWork,ArtifactReservedRequestJob,admit_reserved_work,resume_reserved_work")
put("request-contract.rs", prior_path("contract"), job)
put("producer.rs", prior_path("producer"), (resume/"producer.rs").read_text())
put("editor-app.rs", prior_path("editor"), (resume/"editor.rs").read_text())

editor_trait = (paste/"editor-trait.rs").read_text()
start = next(l for l in (resume/"editor-trait.rs").read_text().splitlines() if "if body.is_some(){if let Some(done)=" in l)
editor_trait = once(editor_trait, "        if let Some(built) = Self::build_reserved_paste_job", start+"\n        if let Some(built) = Self::build_reserved_paste_job")
for path, row in paste_original.items():
    filename = row["file"]
    text = editor_trait if filename == "editor-trait.rs" else (paste/filename).read_text()
    put(filename, path, text)
(out/"framework.json").write_text(json.dumps(files, ensure_ascii=False, indent=2)+"\n")
print([(row["file"],row["preimage"][:12],row["candidate"][:12]) for row in files])
