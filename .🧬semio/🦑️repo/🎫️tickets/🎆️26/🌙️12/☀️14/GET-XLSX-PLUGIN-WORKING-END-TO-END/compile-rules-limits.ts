import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {limitsReadCrateV1,limitsMeasureCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root=process.cwd(),stage=process.argv[2]??"",plugin="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx";
const deletes=new Set<string>(stage?JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")).deletes??[]:[]);
const read=async(path:string)=>{
 const rel=relative(root,resolve(path)).split(sep).join("/"),staged=stage?join(stage,"tree",rel):"";
 if(staged&&existsSync(staged))return new Uint8Array(readFileSync(staged));
 if(deletes.has(rel)||!existsSync(path))return null;
 return new Uint8Array(readFileSync(path));
};
const manifests=new Set<string>();
const walk=(base:string,path:string):void=>{
 let entries;try{entries=readdirSync(join(base,path),{withFileTypes:true});}catch{return;}
 for(const entry of entries){
  if(entry.isDirectory()&&entry.name!=="target"&&entry.name!=="node_modules")walk(base,`${path}/${entry.name}`);
  else if(entry.name==="Cargo.toml")manifests.add(`${path}/${entry.name}`);
 }
};
walk(root,plugin);if(stage)walk(join(stage,"tree"),plugin);
const rows=[];
for(const manifest of [...manifests].sort()){
 const crate=limitsReadCrateV1(root,manifest);
 if(!crate){if(!existsSync(join(root,manifest)))rows.push({manifest,error:"manifest only in stage: not measured"});continue;}
 for(const [unit,kinds] of [["library",["lib","build"]],["test",["lib-test","test"]]] as const){
  const closure=await limitsMeasureCrateV1(root,crate,{read,kinds});
  if(closure&&unit==="library"&&process.argv.includes("--files")&&Object.values(closure.source).some(peak=>peak!.value>peak!.limit))console.log("@@FILES@@"+JSON.stringify({crate:crate.name,files:closure.files}));
  if(!closure){if(unit==="library")rows.push({crate:crate.name,manifest,error:"not measured"});continue;}
  for(const [axis,peak] of Object.entries(closure.source))rows.push({crate:crate.name,manifest,unit,axis,value:peak!.value,limit:peak!.limit,entry:peak!.entry,set:peak!.set,largest:peak!.largest});
 }
}
console.log("@@LIMITS@@"+JSON.stringify({crates:manifests.size,rows}));
