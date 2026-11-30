// H309: crate, workspace manifest and package name of every Rust file of the H287 bundle, through the staged ownership module. usage: bun owners.ts <overlay> <out.json>
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {rustReadCratesV1,rustOwnersV1,rustOwnerOfPathV1} from "../H304/proof/rc/🧭️ownership/🟦️.ts";
const [overlay,out]=[process.argv[2]!,process.argv[3]!];
const bundle=JSON.parse(readFileSync(join(import.meta.dir,"../H304/proof-h287/bundle.json"),"utf8")) as {files:Record<string,string>};
const crates=rustReadCratesV1(overlay),byName=new Map([...crates.values()].map(row=>[row.name,row])),owners=rustOwnersV1(crates),rows=new Map<string,{crate:string;directory:string;workspace:string}>();
for(const path of Object.keys(bundle.files)){if(!path.endsWith(".rs"))continue;const owner=rustOwnerOfPathV1(path,owners);if(owner===undefined){console.log("NOOWNER",path);continue;}const row=byName.get(owner.crate)!;rows.set(owner.crate,{crate:owner.crate,directory:row.directory,workspace:row.workspace});}
writeFileSync(out,JSON.stringify([...rows.values()],null,1));console.log("crates",rows.size);
