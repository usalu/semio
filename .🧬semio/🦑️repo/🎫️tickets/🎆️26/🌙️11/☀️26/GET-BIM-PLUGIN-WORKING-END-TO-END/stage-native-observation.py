from pathlib import Path
import difflib,hashlib,json
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");ticket=Path(__file__).parent;files={}
def get(rel):
 p=root/rel;s=p.read_text();files[str(p)]=[s,s];return s
def put(rel,s):files[str(root/rel)][1]=s
def replace(s,a,b):
 assert s.count(a)==1,(a[:120],s.count(a));return s.replace(a,b,1)
receipt=get("🎫️gate/📜️receipt/🦀️.rs")
old='''            if beat {
                if let Some(megabytes) = observation.observed_megabytes {
                    next["observedMegabytes"] = if overlapping { Value::Null } else { megabytes.into() };
                } else if attached { next["observedMegabytes"] = Value::Null; }
            }'''
new='''            if beat {
                let measured = observation.observed_megabytes.filter(|_| !overlapping);
                let published = if let Some(megabytes) = measured {
                    let generation = format!("n{revision:016x}");
                    let stats = json!({"observationId":generation,"peakMegabytes":megabytes,"observations":1,"deviationMegabytes":0});
                    let wire = serde_json::to_vec(&stats).map_err(io::Error::other)?;
                    self.anchor.verify()?;
                    if transaction.replace(&self.anchor.root.join(&LAYOUT.grants), &format!("{id}.stats"), &wire).is_ok() {
                        next["observedMegabytes"] = megabytes.into();
                        next["observationId"] = stats["observationId"].clone();
                        next["observationAtMs"] = observation.now_ms.into();
                        next.as_object_mut().expect("grant row").remove("observationUncertain");
                        true
                    } else { false }
                } else { false };
                if !published {
                    observation.observed_megabytes = None;
                    next["observedMegabytes"] = Value::Null;
                    next["observationUncertain"] = true.into();
                    let fields = next.as_object_mut().expect("grant row");
                    fields.remove("observationId");
                    fields.remove("observationAtMs");
                }
            }'''
receipt=replace(receipt,old,new);put("🎫️gate/📜️receipt/🦀️.rs",receipt)
status=get("🎫️gate/📖️status/🦀️.rs")
old='''                if let Some(stats)=snapshot::document(&directory_grants.join(format!("{id}.stats"))).filter(|value|shape(&SCHEMA,"GrantStats",value)){
                    let mut fields=stats.as_object()?.clone();
                    if let Some(tree)=fields.remove("observedTree") {
                        if ["pid","startMs","bootAtMs"].iter().all(|key|row[*key]==tree[*key]) {
                            row["observedMegabytes"]=tree["megabytes"].clone();
                            fields.insert("observedTree".into(),tree);
                        }
                    }
                    row.as_object_mut()?.extend(fields);
                }'''
new='''                let stats=snapshot::document(&directory_grants.join(format!("{id}.stats"))).filter(|value|shape(&SCHEMA,"GrantStats",value));
                let fresh=row["observationUncertain"]!=true && row["observedMegabytes"].as_u64().is_some()
                    && row["observationId"].as_str().is_some()
                    && row["observationAtMs"].as_u64().is_some_and(|at|at<=now && now-at<=integer(wait,"staleMilliseconds"))
                    && stats.as_ref().is_some_and(|stats|stats["observationId"]==row["observationId"]
                        && stats.get("observedTree").is_none_or(|tree|
                            ["pid","startMs","bootAtMs"].iter().all(|key|row[*key]==tree[*key]) && tree["megabytes"]==row["observedMegabytes"]));
                if fresh {
                    let mut fields=stats?.as_object()?.clone();
                    fields.remove("observationId");
                    row.as_object_mut()?.extend(fields);
                } else {
                    row["observedMegabytes"]=Value::Null;
                    row["observationUncertain"]=true.into();
                }'''
status=replace(status,old,new);put("🎫️gate/📖️status/🦀️.rs",status)
charge=get("📏️decision/💳️charge/🦀️.rs")
charge=replace(charge,'pub(super) fn kept(memory:&Value,grant:&Value,now:Number)->Number{\n','pub(super) fn kept(memory:&Value,grant:&Value,now:Number)->Number{\n    if grant.yes("observationUncertain"){return reserved(grant); }\n')
charge=replace(charge,'pub(super) fn charged(memory:&Value,grant:&Value,now:Number)->Number{\n','pub(super) fn charged(memory:&Value,grant:&Value,now:Number)->Number{\n    if grant.yes("observationUncertain"){return reserved(grant); }\n')
charge=replace(charge,'    pub(super) fn reservation(&self,grant:&Value)->Number{\n','    pub(super) fn reservation(&self,grant:&Value)->Number{\n        if grant.yes("observationUncertain"){return reserved(grant); }\n')
charge=replace(charge,'        let raw=(full-held).max(0.);\n','        let raw=(full-held).max(0.);\n        if grant.yes("observationUncertain"){return raw; }\n')
put("📏️decision/💳️charge/🦀️.rs",charge)
rows=get("🎫️gate/📋️rows/🦀️.rs")
rows=replace(rows,'        remove_if_present(&directory.join(sidecar(id, "phasesSuffix")))?;','        remove_if_present(&directory.join(sidecar(id, "phasesSuffix")))?;\n        remove_if_present(&directory.join(format!("{id}.stats")))?;')
put("🎫️gate/📋️rows/🦀️.rs",rows)
patch="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile="a/"+p,tofile="b/"+p)) for p,(a,b) in files.items())
witness={p:{"before":hashlib.sha256(a.encode()).hexdigest(),"after":hashlib.sha256(b.encode()).hexdigest()} for p,(a,b) in files.items()};witness["patchSha256"]=hashlib.sha256(patch.encode()).hexdigest();(ticket/"native-observation-generation.patch").write_text(patch);(ticket/"native-observation-generation-witness.json").write_text(json.dumps(witness,indent=2)+"\n");print(json.dumps(witness,indent=2))
