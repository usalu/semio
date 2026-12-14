import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),base="zdv-house-markup-driver",id="zdw-house-markup-converged";
const source=join(generated,base),target=join(generated,id);
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function replace(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected transition scope for "+before);
  return body.replace(before,()=>after);
}
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string|null,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"f4d17f9929f07917a96a65881d3f1232762ca89e57304a2e9f94411097ad0bda").toString());
const meta=JSON.parse(readFileSync(join(source,"stage.json"),"utf8"));
if(meta.id!==base||meta.deletes.length||Object.keys(meta.bases).length!==inventory.length)throw Error("Malformed ancestor");
const files=new Map<string,{row:Row,body:Buffer}>();
let merged=0;
for(const [path,live,post,owner] of inventory){
  if(files.has(path)||meta.bases[path]!==live||path.split("/").some(part=>[".","..",""].includes(part)))throw Error("Invalid stage path "+path);
  let liveHash=live,body=verified(join(source,"tree",path),post),nextOwner=owner;
  if(path.endsWith("/🔺️triangulation/🧪️tests/🔬️unit/🦀️.rs")&&live!==null){
    const peerSha="9c358ee250ea8feaf7e734b0b825c2592df1c615ca5281cba07dde4bce9b22be";
    const peer=verified(path,peerSha).toString();
    const before=verified(join(generated,"xc","base",live),live).toString();
    const fragments=diffLines(before,body.toString()).filter(x=>x.added||x.removed);
    if(fragments.length!==1||!fragments[0].added||!body.toString().startsWith(before.trimEnd()))throw Error("Unexpected triangulation tests edit");
    body=Buffer.from(peer.trimEnd()+"\n\n"+fragments[0].value.trim()+"\n");
    liveHash=peerSha;nextOwner="converged-geometry-tests";merged++;
  }else if(path.endsWith("/💡️inference/🧺️values/🦀️.rs")&&live!==null){
    const peerSha="ead7656ad2d75c38f9fd3fd0aa7b22a3ef57d2007307ac26a3fd51d9077cf884";
    const peer=verified(path,peerSha).toString();
    const before=verified(join(generated,"xp","base",live),live).toString();
    const parts=diffLines(before,body.toString()).filter(x=>x.added||x.removed);
    if(parts.length!==2||parts.some(x=>!x.added)||!parts[0].value.includes("pub fn get_copy_step")||!parts[1].value.includes("pub fn replace_copy_rows_with_commit_step")||peer.includes("pub fn replace_copy_rows_step"))
      throw Error("Unexpected inference value edits");
    const anchor="    pub(super) fn publish_output_step";
    body=Buffer.from(replace(peer,anchor,parts.map(x=>x.value).join("")+anchor));
    liveHash=peerSha;nextOwner="converged-inference-values";merged++;
  }else if(live===null){
    if(existsSync(path))throw Error("Peer created expected absent source "+path);
  }else{
    verified(path,live);
    if(path.endsWith("/🧱️wall-layout/🔗️joins/🦀️.rs")){
      body=Buffer.from(replace(body.toString(),
        "            if self.rows.replace_copy_rows_step(&self.writes[..self.pending], cx)? {\n                self.pending = 0;\n            }",
        "            let count = self.pending;\n            let pending = &mut self.pending;\n            self.rows.replace_copy_rows_with_commit_step(&self.writes[..count], 0, 0, cx, || *pending = 0)?;"));
      nextOwner="converged-wall-value-consumers";merged++;
    }else if(path.endsWith("/🧱️wall-layout/🧲️attach/🦀️.rs")){
      body=Buffer.from(replace(body.toString(),
        "            let wrote = if self.rows.get(self.len).is_some() {\n                self.rows.replace_copy_rows_step(&[(self.len, point)], cx)?\n            } else {\n                self.rows.publish_step(self.len, pending, cx)?\n            };\n            if !wrote { return Ok(false); }\n            self.len += 1;",
        "            if self.rows.get(self.len).is_some() {\n                let index = self.len;\n                let len = &mut self.len;\n                if !self.rows.replace_copy_rows_with_commit_step(&[(index, point)], 0, 0, cx, || *len += 1)? { return Ok(false); }\n            } else {\n                if !self.rows.publish_step(self.len, pending, cx)? { return Ok(false); }\n                self.len += 1;\n            }"));
      nextOwner="converged-wall-value-consumers";merged++;
    }
  }
  files.set(path,{row:[path,liveHash,hash(body),nextOwner],body});
}
if(merged!==4)throw Error("Incomplete convergence");
const pending=mkdtempSync(target+"-");
for(const [path,{row,body}] of files){
  if(row[1]!==null)verified(path,row[1]);
  else if(existsSync(path))throw Error("Peer created expected absent source "+path);
  const out=join(pending,"tree",path);mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
}
const rows=[...files.values()].map(({row})=>row);
const manifest=JSON.stringify(rows,null,2)+"\n";
writeFileSync(join(pending,"inventory.json"),manifest);
writeFileSync(join(pending,"stage.json"),JSON.stringify({...meta,id,title:"House BIM Markup And Converged Geometry Callers",bases:Object.fromEntries(rows.map(([p,live])=>[p,live]))},null,2)+"\n");
renameSync(pending,target);
console.log(JSON.stringify({paths:rows.length,updated:merged,inventory:hash(manifest)}));
