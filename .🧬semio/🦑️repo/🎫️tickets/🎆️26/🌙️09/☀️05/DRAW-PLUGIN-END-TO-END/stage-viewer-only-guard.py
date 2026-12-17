from pathlib import Path
import difflib,re
T=Path(__file__).parent
p=next(Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing").rglob("🧵️mounted/🦀️.rs"))
base=p.read_text().splitlines(keepends=True)
patch=(T/"viewer-registry-json.review-corrections.patch").read_text()
section=patch.split("--- a/",2)[1]
section=section[:section.find("--- /dev/null")] if "--- /dev/null" in section else section
lines=section.splitlines(keepends=True)
result=[]; at=0;i=0
while i<len(lines):
 if not lines[i].startswith("@@ "):i+=1;continue
 m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)",lines[i]); assert m
 start=int(m.group(1))-1;result.extend(base[at:start]);at=start;i+=1
 while i<len(lines) and not lines[i].startswith(("@@ ","--- a/","--- /dev/null")):
  x=lines[i]
  if x.startswith(" "):assert base[at]==x[1:];result.append(x[1:]);at+=1
  elif x.startswith("-"):assert base[at]==x[1:];at+=1
  elif x.startswith("+"):result.append(x[1:])
  else:raise ValueError(x)
  i+=1
result.extend(base[at:]); original="".join(result);s=original
def replace(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
replace(" identity:SceneIdentity,job_id:u64,producer:"," identity:SceneIdentity,job_id:u64,viewer:bool,producer:")
replace("fn new(identity:SceneIdentity,job_id:u64,read:","fn new(identity:SceneIdentity,job_id:u64,viewer:bool,read:")
replace("Self{identity,job_id,producer:","Self{identity,job_id,viewer,producer:")
replace("pending:Option<usize>,failed:bool}","pending:Option<usize>,pending_viewer:bool,failed:bool}")
replace("pending:None,failed:false}","pending:None,pending_viewer:false,failed:false}")
replace("prepare_source(identity(render),document)","prepare_source(identity(render),document,false)")
replace("fn prepare_source(id:SceneIdentity,document:&DrawingSnapshot)->bool{", "/// 👁️ Reserves a viewer lane with the genuine source read.\npub fn prepare_viewer(render:AppRenderOperationContext,document:&DrawingSnapshot)->bool{prepare_source(identity(render),document,true)}\nfn prepare_source(id:SceneIdentity,document:&DrawingSnapshot,viewer:bool)->bool{")
replace("Some(i)if i.identity.matches(id)=>return i.pending.is_some()", "Some(mut i)if i.identity.matches(id)=>{i.pending_viewer|=viewer;let pending=i.pending.is_some();r.instances[index]=Some(i);return pending}")
replace("i.identity=id;i.pending=Some(slot);i.failed=false", "i.identity=id;i.pending=Some(slot);i.pending_viewer=viewer;i.failed=false")
replace("prepare_source(source,document)","prepare_source(source,document,false)")
replace("State::new(i.identity,job,read)","State::new(i.identity,job,i.pending_viewer,read)")
replace("let delta=if previous.assets.is_some(){None}else{previous.keys.as_ref().and_then(|old|scene_delta(old,keys))};", "let delta=previous.keys.as_ref().and_then(|old|scene_delta(old,keys));")
replace("let delta=if has_assets{None}else{", "let delta=if state.viewer{None}else{")
replace("let old=if state.delta.is_none()&&!has_assets{", "let old=if state.delta.is_none()&&!state.viewer{")
lines=s.splitlines(keepends=True)
hits=[x for x in lines if x.strip()=="let has_assets=state.producer.as_ref().and_then(|producer|producer.document()).is_some_and(|document|!document.assets.is_empty());"]
assert len(hits)==2
s="".join(x for x in lines if x not in hits)
replace("if state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())&&(state.assets.is_none()", "if state.viewer&&state.cache.as_ref().is_some_and(|cache|cache.result().is_ok())&&(state.assets.is_none()")
replace("if state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}", "if !state.viewer||state.cancelled||state.job_id!=self.job||!state.identity.matches(self.identity){return Ok(true)}")
v=next(Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing").rglob("👁️viewer/🦀️.rs"));vo=v.read_text();needle="semio_s_artifact_draw_drawing_scene_mounted::prepare(operation, snapshot)";assert vo.count(needle)==1;vn=vo.replace(needle,"semio_s_artifact_draw_drawing_scene_mounted::prepare_viewer(operation, snapshot)")
def diff(path,a,b):return "".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
(T/"viewer-only-guard.partial.patch").write_text(diff(p,original,s)+diff(v,vo,vn))
print("Staged viewer-only guard over reviewed registry patch and current viewer source")
