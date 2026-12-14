import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdtempSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [candidate,pinnedSha]=process.argv.slice(2);
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[0-9a-f]{64}$/.test(pinnedSha??"")) throw Error("expected a pinned full stage");
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"bcf-selection-scoped");
if (existsSync(target)) throw Error("destination stage exists");
const sha=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if (!lstatSync(path).isFile()) throw Error("bad source path "+path);
  const bytes=readFileSync(path);
  if (sha(bytes)!==digest) throw Error("changed source "+path);
  return bytes;
}
type Patch=readonly [string,string,string,string];
const opening="zcp-bcf-viewpoint-opening",lookup="zcq-bcf-tag-lookup",selection="zcr-bcf-selection";
function rows(stage:string,digest:string):ReadonlyMap<string,Patch> {
  const values=JSON.parse(verified(join(generated,stage,"updates.json"),digest).toString()) as Patch[];
  const result=new Map(values.map(row=>[row[0],row]));
  if (values.length!==result.size) throw Error("duplicate stage paths");
  return result;
}
const old=rows(opening,"a8d1ac8119e0fe70bb3d77e7637f93d1ccffb2fcc869474f10dea898ea39344a");
const middle=rows(lookup,"86080fab0373dbd4ef420ce7e7c860aadbee7b3b3d2e8de0303569bbada81634");
const next=rows(selection,"2a348cc6cd234d49e4a4aa4e2648eea24b4219a011a66434fbd2137a29b72152");
const entries=new Map<string,[string,string]>(JSON.parse(verified(join(generated,candidate,"inventory.json"),pinnedSha).toString()).map(([path,live,post]:string[])=>[path,[live,post]]));
const output:Patch[]=[];
const bodies=new Map<string,string>();
for (const [path,revision] of next) {
  const baseline=old.get(path),mid=middle.get(path),entry=entries.get(path);
  if (!baseline||!mid||!entry||path.split("/").some(part=>["",".",".."].includes(part))) throw Error("missing scope "+path);
  if (revision[1]!==entry[0]||mid[1]!==entry[0]||baseline[1]!==entry[0]||mid[2]!==baseline[3]||revision[2]!==mid[3]) throw Error("inexact predecessor "+path);
  verified(path,entry[0]);
  const before=verified(join(generated,opening,"tree",path),baseline[3]).toString();
  verified(join(generated,lookup,"tree",path),mid[3]);
  const after=verified(join(generated,selection,"tree",path),revision[3]).toString();
  const full=verified(join(generated,candidate,"tree",path),entry[1]).toString();
  let body:string;
  if (path.includes("/🏗️ifc/")) {
    const marker="\nfn finish_document(";
    if ([before,after,full].some(text=>text.split(marker).length!==2)) throw Error("producer boundary changed");
    const start=before.indexOf(marker);
    const stop=after.indexOf(marker);
    const insertion=after.slice(start,stop);
    if(before.slice(0,start)!==after.slice(0,start)||before.slice(start)!==after.slice(stop)) throw Error("reviewed producer delta was not append-only");
    const owners=[...insertion.matchAll(/^pub struct (\w+)/gm)].map(value=>value[1]);
    if (JSON.stringify(owners)!==JSON.stringify(["OriginalBcfProductLookup","OriginalBcfSelection"])) throw Error("unexpected owner scope");
    if (insertion.includes("charge_retained_item(size_of::<Self>()")) throw Error("full-frame scalar charge");
    body=full.replace(marker,()=>insertion+marker);
  } else {
    if (!after.startsWith(before)) throw Error("reviewed regression delta was not append-only");
    const added=after.slice(before.length);
    if (!added.includes("async fn ")||!added.includes("OriginalBcfProductLookup")||!added.includes("OriginalBcfSelection")) throw Error("unexpected regression scope");
    body=full+added;
  }
  bodies.set(path,body);
  output.push([path,entry[0],entry[1],sha(body)]);
}
if(output.length!==2) throw Error("unexpected patch breadth");
const root=mkdtempSync(join(generated,"bcfselection.pending-"));
for (const [path,body] of bodies) {
  const file=join(root,"tree",path);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,body,{flag:"wx"});
}
const updates=JSON.stringify(output,null,2)+"\n";
writeFileSync(join(root,"updates.json"),updates,{flag:"wx"});
renameSync(root,target);
console.log(sha(updates));
