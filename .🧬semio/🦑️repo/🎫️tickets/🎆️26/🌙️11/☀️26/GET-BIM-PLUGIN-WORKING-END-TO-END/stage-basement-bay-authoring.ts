import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
const d=import.meta.dir+"/🗑️generated/", idx=readFileSync(d+"bim-canonical-1136.json");
const hash=(x:string|Buffer)=>createHash("sha256").update(x).digest("hex");
if(hash(idx)!=="1f6d6688c6fbba4141c2648a8faaa018235db9d1a6a8311c7659fa1628b78f2f")throw Error("index");
const index=JSON.parse(idx.toString()), files=new Map<string,any>();
for(const [dir,pin] of index.deltas){const raw=readFileSync(d+dir+"/updates.json");if(hash(raw)!==pin)throw Error("stage "+dir);for(const row of JSON.parse(raw.toString()))files.set(row[0],{dir,row});}
function find(suffix:string){const a=[...files.entries()].filter(([p])=>p.endsWith(suffix));if(a.length!==1)throw Error("ambiguous "+suffix);const [path,{dir,row}]=a[0];const raw=readFileSync(d+dir+"/objects/"+row[3]);if(hash(raw)!==row[3])throw Error("object");return {path,live:row[1],before:row[3],text:raw.toString()};}
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("bad splice "+a.slice(0,120));return s.replace(a,b);}
const root=find("🚪️io/📤️export/🏗️ifc/🦀️.rs"),writer=find("🧰️writer/🦀️.rs");
const upper=find("🏗️ifc/🦴️original-structural-analysis/🦀️.rs"),leaf=find("🏷️first-wall-derived-authoring/🦀️.rs");
leaf.text+="\n"+readFileSync(d+"ifc-existing-wall-authoring.rs","utf8");
writer.text+="\npub use first_wall_derived_authoring::{IfcExistingWallAuthoring,IfcExistingWallAuthoringPredecessor,IfcExistingWallAuthoringSource};\n";
upper.text+="\nuse semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{IfcExistingWallAuthoring,IfcExistingWallAuthoringPredecessor,IfcExistingWallAuthoringSource};\n"+readFileSync(d+"ifc-existing-wall-authoring-adapter.rs","utf8");
let fixture=readFileSync(d+"ifc-basement-bay-authoring-fixture.rs","utf8");fixture=fixture.slice(0,fixture.indexOf("// Retain bay_wall_authoring"));
root.text=one(root.text,"retire_sweep_states!(zone_receipts);",fixture+"\nretire_sweep_states!(zone_receipts);");
root.text=one(root.text,"retire_sweep_states!(bay_energy,bay_phase,last_attic_wall_authoring,","retire_sweep_states!(bay_wall_authoring,bay_energy,bay_phase,last_attic_wall_authoring,");
const output=d+"house-paid-basement-bay-authoring-delta";if(existsSync(output))throw Error("target exists");mkdirSync(output+"/objects",{recursive:true});
const rows=[root,writer,upper,leaf].map(({path,live,before,text})=>{const digest=hash(text);writeFileSync(output+"/objects/"+digest,text);return [path,live,before,digest];});
const manifest=JSON.stringify(rows)+"\n";writeFileSync(output+"/updates.json",manifest);console.log(JSON.stringify({digest:hash(manifest),rows}));
