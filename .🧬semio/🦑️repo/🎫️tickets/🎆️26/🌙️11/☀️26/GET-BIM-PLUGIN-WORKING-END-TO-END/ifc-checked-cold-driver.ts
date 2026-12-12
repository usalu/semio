import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const apply=process.argv.includes("--apply"), root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), out=join(gen,"checked-cold-driver");
const base="🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/";
const paths=[base+"🏁️driver/🦀️.rs",base+"🧪️tests/🔬️unit/🦀️.rs"];
const pins=["37f0549c2272c910b92798112e5f5839871a63fe856507065257bd9329807bf9","b62ab0a8abca4947804b34a6936052c0c3c7aa75a82bab62dbc2f4d4a3e0cca5"];
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("triangulation preimage custody already exists");
const before=new Map(paths.map((path,index)=>{
 if(!lstatSync(resolve(root,path)).isFile())throw Error("framework path must be a regular source file");
 const bytes=readFileSync(resolve(root,path));
 if(sha(bytes)!==pins[index])throw Error("framework preimage changed: "+path);
 return [path,bytes];
}));
const previous=before.get(paths[0])!.toString("utf8"), previousTests=before.get(paths[1])!.toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
let next=once(previous,"fn drive<P, F: InferredField<P>>(snapshot: &P, mut cache: Option<&mut InferenceCache>, cursor: &mut InferenceCursor<F::Key>, values:&mut BTreeMap<F::Key,F::Value>,hashing:bool,mut track:Option<&mut Track<F::Key,F::Value>>,maximum_computes:usize)->Result<InferenceStepReport,InferenceWorkFailure> {","fn drive<P, F: InferredField<P>>(snapshot: &P, mut cache: Option<&mut InferenceCache>, cursor: &mut InferenceCursor<F::Key>, values:&mut BTreeMap<F::Key,F::Value>,hashing:bool,mut track:Option<&mut Track<F::Key,F::Value>>,maximum_computes:usize,mut compute:impl FnMut(&P,&F::Key,&[F::Value])->Result<F::Value,InferenceWorkFailure>)->Result<InferenceStepReport,InferenceWorkFailure> {");
next=once(next,"let outcome=Ok::<_,InferenceWorkFailure>(ComputeStep::Done{value:F::compute(snapshot,&step.key,&parent_values),fuel_used:1});","let outcome=compute(snapshot,&step.key,&parent_values).map(|value|ComputeStep::Done{value,fuel_used:1});");
next=once(next,"&mut values,hashing,None,usize::MAX).map_err","&mut values,hashing,None,usize::MAX,|snapshot,key,parents|Ok(F::compute(snapshot,key,parents))).map_err");
const signature="pub fn step_field_cold<P,F:InferredField<P>>(snapshot:&P,cache:&mut InferenceCache,update:&mut FieldUpdate<F::Key,F::Value>,maximum_computes:usize)->Result<InferenceStepReport,InferenceWorkFailure> {";
next=once(next,signature,signature+`
    match step_field_cold_with::<P,F,_>(snapshot,cache,update,maximum_computes,|snapshot,key,parents|Ok::<_,std::convert::Infallible>(F::compute(snapshot,key,parents))) {
        Ok(report) => report,
        Err(never) => match never {},
    }
}

/// 🛑️ Advances a reference update with a checked node producer. A refused node does not publish to the graph or cache.
pub fn step_field_cold_with<P,F:InferredField<P>,E>(
    snapshot:&P,
    cache:&mut InferenceCache,
    update:&mut FieldUpdate<F::Key,F::Value>,
    maximum_computes:usize,
    mut compute:impl FnMut(&P,&F::Key,&[F::Value])->Result<F::Value,E>,
)->Result<Result<InferenceStepReport,InferenceWorkFailure>,E> {`);
next=once(next,`        return Ok(InferenceStepReport { done: true, progress: 1.0, ..InferenceStepReport::default() });
    }
    let report = drive::<P,F>(snapshot,Some(cache),&mut update.cursor,&mut update.values,true,Some(&mut update.track),maximum_computes)?;
    update.computed += report.computed;
    update.hits += report.hits;
    Ok(report)`,`        return Ok(Ok(InferenceStepReport { done: true, progress: 1.0, ..InferenceStepReport::default() }));
    }
    let mut interrupted=None;
    let report = drive::<P,F>(snapshot,Some(cache),&mut update.cursor,&mut update.values,true,Some(&mut update.track),maximum_computes,|snapshot,key,parents|{
        match compute(snapshot,key,parents) {
            Ok(value)=>Ok(value),
            Err(error)=>{
                interrupted=Some(error);
                Err(InferenceError::Cancelled.into())
            }
        }
    });
    if let Some(error)=interrupted{return Err(error)}
    if let Ok(report)=&report {
        update.computed += report.computed;
        update.hits += report.hits;
    }
    Ok(report)`);
const nextTests=previousTests.trimEnd()+`

#[semio_framework_async_macros::async_test]
async fn checked_cold_node_refusal_preserves_absence_and_allows_reference_retry() {
    let fixture = diff_fixture();
    let snapshot = EditSnapshot::from_fixture(&fixture);
    let mut cache = InferenceCache::new(InferenceCacheConfig { enabled: true,..Default::default() }).await;
    let mut session = InferenceSession::new().await;
    let mut update=session.begin_update::<EditSnapshot,EditSum,_>(&Strings(vec!["weights".into()]),true);
    let mut attempted=None;
    let stopped=step_field_cold_with::<EditSnapshot,EditSum,_>(&snapshot,&mut cache,&mut update,16,|_,key,_|{
        attempted=Some(key.clone());
        Err("checkpoint stopped")
    });
    assert!(matches!(stopped,Err("checkpoint stopped")));
    let key=attempted.expect("cold producer entered one node");
    assert!(!update.values().contains_key(&key));
    let report=step_field_cold::<EditSnapshot,EditSum>(&snapshot,&mut cache,&mut update,usize::MAX).unwrap();
    assert!(report.done);
    assert_eq!(update.values(),&infer_field::<EditSnapshot,EditSum>(&snapshot,None));
}
`;
const output=new Map([[paths[0],next],[paths[1],nextTests]]);
const patch=[...output].map(([path,data])=>{
 const olds=before.get(path)!.toString("utf8").slice(0,-1).split("\n"), news=data.slice(0,-1).split("\n");
 return ["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+olds.length+" +1,"+news.length+" @@",...olds.map(l=>"-"+l),...news.map(l=>"+"+l),""].join("\n");
}).join("");
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const verified=applyToolingPatchImagesV1(before,patch);
const rows=paths.map((path,index)=>{
 const post=sha(verified.get(path)!);
 if(post!==sha(output.get(path)!))throw Error("postimage changed: "+path);
 return {path,pre:pins[index],post};
});
for(const [path,bytes] of verified){
 const parsed=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustfmt","--edition","2021","--emit","stdout"],{stdin:new Blob([bytes]),stdout:"ignore",stderr:"pipe"});
 if(parsed.exitCode!==0)throw Error(path+": "+parsed.stderr.toString());
}
if(apply){
 mkdirSync(out);
 writeFileSync(join(out,"input.patch"),patch,{flag:"wx"});
 writeFileSync(join(out,"sources.json"),JSON.stringify(rows,null,2)+"\n",{flag:"wx"});
 for(const [index,row] of rows.entries()){
  const mode=lstatSync(resolve(root,row.path)).mode&0o777;
  writeFileSync(join(out,index+".before"),before.get(row.path)!,{flag:"wx",mode});
  writeFileSync(join(out,index+".after"),verified.get(row.path)!,{flag:"wx",mode});
 }
 for(const row of rows)if(sha(readFileSync(resolve(root,row.path)))!==row.pre)throw Error("source changed during preparation: "+row.path);
 for(const [index,row] of rows.entries()){
  const path=resolve(root,row.path);
  if(sha(readFileSync(path))!==row.pre)throw Error("source changed before write: "+row.path);
  renameSync(join(out,index+".after"),path);
 }
 for(const row of rows)if(sha(readFileSync(resolve(root,row.path)))!==row.post)throw Error("source changed after write: "+row.path);
}
console.log(JSON.stringify({applied:apply,patchSha256:sha(patch),rows}));
