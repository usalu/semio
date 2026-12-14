import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
const d=import.meta.dir+"/🗑️generated/", idx=readFileSync(d+"bim-canonical-1109.json");
const hash=(x:string|Buffer)=>createHash("sha256").update(x).digest("hex");
if(hash(idx)!=="87720f7796425cd943fab6bd8741e2873ed368be6ee0d2355fbc02d309bbc729")throw Error("index");
const index=JSON.parse(idx.toString()), files=new Map<string,any>();
for(const [dir,pin] of index.deltas){const raw=readFileSync(d+dir+"/updates.json");if(hash(raw)!==pin)throw Error("stage "+dir);for(const row of JSON.parse(raw.toString()))files.set(row[0],{dir,row});}
function find(suffix:string){const a=[...files.entries()].filter(([p])=>p.endsWith(suffix));if(a.length!==1)throw Error("ambiguous "+suffix);const [path,{dir,row}]=a[0];const raw=readFileSync(d+dir+"/objects/"+row[3]);if(hash(raw)!==row[3])throw Error("object");return {path,live:row[1],before:row[3],text:raw.toString()};}
function replaceOne(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("bad splice "+a.slice(0,120));return s.replace(a,b);}
const root=find("🚪️io/📤️export/🏗️ifc/🦀️.rs");
const writer=find("🧰️writer/🦀️.rs");
const upper=find("🏗️ifc/🦴️original-structural-analysis/🦀️.rs");
const path=writer.path.slice(0,-"🦀️.rs".length)+"🏷️first-wall-derived-authoring/🦀️.rs";
if(files.has(path))throw Error("new path occupied");
const newWriter={path,live:null,before:null,text:readFileSync(d+"ifc-first-wall-derived-authoring.rs","utf8")};
writer.text+="\n#[path = \"🏷️first-wall-derived-authoring/🦀️.rs\"]\nmod first_wall_derived_authoring;\npub use first_wall_derived_authoring::{IfcFirstWallDerivedAuthoring,IfcFirstWallDerivedSource};\n";
upper.text+="\nuse semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{IfcFirstWallDerivedAuthoring,IfcFirstWallDerivedSource};\n";
upper.text+="use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::OriginalRectangularBoundedSpace;\n";
upper.text+="use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::OriginalWallShapes;\n";
for(const n of ["ifc-wall-thermal-stack-proof.rs","ifc-wall-no-thermal-override.rs","ifc-first-wall-energy-surface.rs","ifc-first-wall-derived-adapter.rs"])upper.text+="\n"+readFileSync(d+n,"utf8");
let fixture=readFileSync(d+"ifc-first-wall-derived-fixture.rs","utf8");
let first=fixture.slice(fixture.indexOf("let mut first_wall_thermal="),fixture.indexOf("// After the final storey"));
let second=fixture.slice(fixture.indexOf("let mut first_wall_authoring="),fixture.indexOf("// Retain first_wall_authoring"));
first="use super::original_structural_analysis::{OriginalWallThermalStack,OriginalWallNoThermalOverride,OriginalFirstWallEnergySurface};\n"+first;
root.text=replaceOne(root.text,"let planes=basin_turns!(cx,first_space.planes_step",first+"\n                                                                let planes=basin_turns!(cx,first_space.planes_step");
root.text=replaceOne(root.text,"retire_sweep_states!(zone_receipts);",second+"\nretire_sweep_states!(zone_receipts);");
root.text=replaceOne(root.text,"retire_sweep_states!(last_storey_authoring,last_dimension_quantity_rows,dimension_quantity_sources,last_zone_quantity_rows,previous_zone);","retire_sweep_states!(first_wall_authoring,first_wall_energy,last_storey_authoring,last_dimension_quantity_rows,dimension_quantity_sources,last_zone_quantity_rows,previous_zone);");
const output=d+"house-paid-first-wall-derived-authoring-delta";
if(existsSync(output))throw Error("target exists");
mkdirSync(output+"/objects",{recursive:true});
const rows=[root,writer,upper,newWriter].map(({path,live,before,text})=>{const digest=hash(text);writeFileSync(output+"/objects/"+digest,text);return [path,live,before,digest];});
const manifest=JSON.stringify(rows)+"\n";writeFileSync(output+"/updates.json",manifest);console.log(JSON.stringify({digest:hash(manifest),rows}));
