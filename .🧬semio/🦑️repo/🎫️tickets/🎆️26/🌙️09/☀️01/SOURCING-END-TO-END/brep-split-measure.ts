import {readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {limitsReadCrateV1,limitsMeasureCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root=process.cwd(),meta=JSON.parse(readFileSync(process.argv[2],"utf8")),start=process.argv[3]??"semio-hub-runtime";
const pk=new Map<string,any>(meta.packages.map((p:any)=>[p.id,p])),nodes=new Map<string,any>(meta.resolve.nodes.map((n:any)=>[n.id,n]));
const root0=meta.packages.find((p:any)=>p.name===start).id,seen=new Set<string>([root0]),stack=[root0];
while(stack.length){const n=nodes.get(stack.pop()!);for(const d of n?.deps??[]){if(!d.dep_kinds.some((k:any)=>k.kind!=="dev"))continue;if(!seen.has(d.pkg)){seen.add(d.pkg);stack.push(d.pkg);}}}
const rows:any[]=[];
for(const id of seen){const p=pk.get(id);if(p.source!==null)continue;const manifest=relative(root,p.manifest_path);const crate=limitsReadCrateV1(root,manifest);if(!crate)continue;const m=await limitsMeasureCrateV1(root,crate);const l=await limitsMeasureCrateV1(root,{...crate,entries:crate.entries.filter(e=>e.kind==='lib'||e.kind==='bin'||e.kind==='build')});if(m)rows.push({name:p.name,lines:m.lines,libLines:l?.lines??0,boundary:crate.boundary,entry:m.entry,top:m.files.slice(0,3)});}
rows.sort((a,b)=>b.lines-a.lines);
console.log(JSON.stringify({count:rows.length,rows:rows.slice(0,25)},null,1));
