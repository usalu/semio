import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdtempSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [candidate,pinnedSha]=process.argv.slice(2);
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[0-9a-f]{64}$/.test(pinnedSha??"")) throw Error("expected a pinned full stage");
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"bcf-opening-scoped");
if (existsSync(target)) throw Error("destination stage exists");
const sha=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if (!lstatSync(path).isFile()) throw Error("bad source path "+path);
  const bytes=readFileSync(path);
  if (sha(bytes)!==digest) throw Error("changed source "+path);
  return bytes;
}
type Patch=readonly [string,string,string,string];
const base="zcn-bcf-viewpoint-reference",close="zco-bcf-markup-close",opening="zcp-bcf-viewpoint-opening";
function rows(stage:string,digest:string):ReadonlyMap<string,Patch> {
  const values=JSON.parse(verified(join(generated,stage,"updates.json"),digest).toString()) as Patch[];
  const result=new Map(values.map(row=>[row[0],row]));
  if (values.length!==result.size) throw Error("duplicate stage paths");
  return result;
}
const old=rows(base,"7124f93ab643e408abb4c3c452cca430cef2a638bdf5a180a4e80f6a01a6faff");
const middle=rows(close,"8e3569855eee0e6b888176bddbefeefe7009e514f6442f2d7af454247422527b");
const next=rows(opening,"a8d1ac8119e0fe70bb3d77e7637f93d1ccffb2fcc869474f10dea898ea39344a");
const entries=new Map<string,[string,string]>(JSON.parse(verified(join(generated,candidate,"inventory.json"),pinnedSha).toString()).map(([path,live,post]:string[])=>[path,[live,post]]));
function replace(source:string,oldText:string,newText:string):string {
  if (!oldText || source.split(oldText).length!==2) throw Error("scope anchor is missing or ambiguous");
  return source.replace(oldText,()=>newText);
}
function onlyInsertion(before:string,after:string):{anchor:string;inserted:string} {
  const a=before.split("\n"),b=after.split("\n");
  let first=0,last=0;
  while(first<a.length&&first<b.length&&a[first]===b[first])first++;
  while(last<a.length-first&&last<b.length-first&&a[a.length-1-last]===b[b.length-1-last])last++;
  if (first+last!==a.length || first<2 || last<2) throw Error("agent source was not a single insertion");
  const anchor=a.slice(first-2,first+2).join("\n");
  const inserted=b.slice(first-2,b.length-last+2).join("\n");
  if (replace(before,anchor,inserted)!==after) throw Error("invalid insertion reconstruction");
  return {anchor,inserted};
}
const root=mkdtempSync(join(generated,"bcfopening.pending-"));
const result:Patch[]=[];
for (const [path,revision] of next) {
  const baseline=old.get(path),mid=middle.get(path),entry=entries.get(path);
  if (!baseline||!mid||!entry||path.split("/").some(part=>["",".",".."].includes(part))) throw Error("missing scope "+path);
  if (revision[1]!==entry[0]||mid[1]!==entry[0]||baseline[1]!==entry[0]||mid[2]!==baseline[3]||revision[2]!==mid[3]) throw Error("inexact predecessor "+path);
  verified(path,entry[0]);
  const before=verified(join(generated,base,"tree",path),baseline[3]).toString();
  verified(join(generated,close,"tree",path),mid[3]);
  const after=verified(join(generated,opening,"tree",path),revision[3]).toString();
  const full=verified(join(generated,candidate,"tree",path),entry[1]).toString();
  let body:string;
  if (path.includes("/🏗️ifc/")) {
    const {anchor,inserted}=onlyInsertion(before,after);
    for(const name of ["OriginalBcfMarkupClose","OriginalBcfViewpointOpening"])if(!inserted.includes("pub struct "+name))throw Error("wrong BCF production insertion");
    if(inserted.includes("pub struct OriginalIfc")||inserted.includes("charge_retained_item(size_of::<Self>()"))throw Error("unexpected producer scope");
    body=replace(full,anchor,inserted);
  } else {
    const baselineImports=before.split("\n").find(line=>line.includes("use ")&&line.includes("OriginalBcfViewpointReference};"))!;
    const changedImports=after.split("\n").find(line=>line.includes("use ")&&line.includes("OriginalBcfViewpointOpening};"))!;
    const baselineTail=before.split("\n").find(line=>line.includes("64 { if view.is_none()"))!;
    const helperStart=after.indexOf("    fn viewpoint("),tail=after.indexOf("        let mut close = caller.turn(",helperStart),end=after.indexOf("\n    }\n    let house =",tail);
    if (!baselineImports||!changedImports||!baselineTail||helperStart<0||tail<helperStart||end<=tail) throw Error("changed test scope");
    const scoped=after.slice(tail,end);
    if (replace(replace(before,baselineImports,changedImports),baselineTail,scoped)!==after) throw Error("unreviewed test changes");
    const workScoped=scoped.replace(/caller\.turn\(CLOSE_GRANT, \|cx\| Ok\(((?:close|opening)\.as_mut\(\)\.unwrap\(\)\.(?:prepare|commit)\([^);\n]*?, cx\))\)\)/g,"caller.turn(denied, |cx| Ok($1))");
    body=replace(replace(full,baselineImports,changedImports),baselineTail,workScoped);
  }
  const file=join(root,"tree",path);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,body,{flag:"wx"});
  result.push([path,entry[0],entry[1],sha(body)]);
}
if(result.length!==2) throw Error("unexpected patch breadth");
const updates=JSON.stringify(result,null,2)+"\n";
writeFileSync(join(root,"updates.json"),updates,{flag:"wx"});
renameSync(root,target);
console.log(sha(updates));
