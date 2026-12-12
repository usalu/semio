import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const apply=process.argv.includes("--apply"), root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), out=join(gen,"checked-cold-field");
const base="🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/";
const paths=[base+"🏁️driver/🦀️.rs",base+"🧪️tests/🔬️unit/🦀️.rs",base+"🎯️inferred-field-and-config/🦀️.rs"];
const pins=["c481be30647440b5d906ca94e0de30016ac01fb07fecbe4a4b1cb8c595d20459","acfd10e756dc03e405bcc64933cf57906c38565cd4753985054cb958f94ee14e","06aeae2f0e7dd99262da9e24e72d4440d74bbcf6343afa74e194f28be6e11bcb"];
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("triangulation preimage custody already exists");
const before=new Map(paths.map((path,index)=>{
 if(!lstatSync(resolve(root,path)).isFile())throw Error("framework path must be a regular source file");
 const bytes=readFileSync(resolve(root,path));
 if(sha(bytes)!==pins[index])throw Error("framework preimage changed: "+path);
 return [path,bytes];
}));
const previous=before.get(paths[0])!.toString("utf8"), previousTests=before.get(paths[1])!.toString("utf8"), previousTrait=before.get(paths[2])!.toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
let next=once(previous,"step_field_cold_with::<P,F,_>(snapshot,cache,update,maximum_computes,|snapshot,key,parents|Ok::<_,std::convert::Infallible>(F::compute(snapshot,key,parents)))","step_field_cold_with::<P,F,_>(snapshot,cache,update,maximum_computes,||Ok::<_,std::convert::Infallible>(()))");
next=once(next,"Advances a reference update with a checked node producer.","Advances a reference update with caller checkpoints inside the field's own node producer.");
next=once(next,"    mut compute:impl FnMut(&P,&F::Key,&[F::Value])->Result<F::Value,E>,","    mut checkpoint:impl FnMut()->Result<(),E>,");
next=once(next,"match compute(snapshot,key,parents) {","match F::compute_checked(snapshot,key,parents,&mut checkpoint) {");
const nextTests=once(previousTests,`    let mut attempted=None;
    let stopped=step_field_cold_with::<EditSnapshot,EditSum,_>(&snapshot,&mut cache,&mut update,16,|_,key,_|{
        attempted=Some(key.clone());
        Err("checkpoint stopped")
    });
    assert!(matches!(stopped,Err("checkpoint stopped")));
    let key=attempted.expect("cold producer entered one node");
    assert!(!update.values().contains_key(&key));`,`    let mut attempted=0;
    let stopped=step_field_cold_with::<EditSnapshot,EditSum,_>(&snapshot,&mut cache,&mut update,16,||{
        attempted+=1;
        Err("checkpoint stopped")
    });
    assert!(matches!(stopped,Err("checkpoint stopped")));
    assert_eq!(attempted,1);
    assert!(update.values().is_empty());`);
const needle="    fn compute(snapshot: &P, key: &Self::Key, parents: &[Self::Value]) -> Self::Value;";
const nextTrait=once(previousTrait,needle,needle+`

    /// 🛑️ Computes the same value as \`compute\`, with optional checkpoints inside the node.
    fn compute_checked<E>(snapshot: &P, key: &Self::Key, parents: &[Self::Value], checkpoint: &mut impl FnMut() -> Result<(), E>) -> Result<Self::Value, E> {
        checkpoint()?;
        Ok(Self::compute(snapshot, key, parents))
    }
`);
const output=new Map([[paths[0],next],[paths[1],nextTests],[paths[2],nextTrait]]);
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
