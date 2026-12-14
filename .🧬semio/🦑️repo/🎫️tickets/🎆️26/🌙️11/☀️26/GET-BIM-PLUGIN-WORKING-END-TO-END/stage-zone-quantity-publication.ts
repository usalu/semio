import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
const d=import.meta.dir+"/🗑️generated/", idx=readFileSync(d+"bim-canonical-1048.json");
const hash=(x:string|Buffer)=>createHash("sha256").update(x).digest("hex");
if(hash(idx)!=="bed3b5441c1e349b8b70c043e8459783222fd4fd2834509a94a246b387c09edc")throw Error("index");
const index=JSON.parse(idx.toString()), files=new Map<string,any>();
for(const [dir,pin] of index.deltas){const raw=readFileSync(d+dir+"/updates.json");if(hash(raw)!==pin)throw Error("stage "+dir);for(const row of JSON.parse(raw.toString()))files.set(row[0],{dir,row});}
function find(suffix:string){const a=[...files.entries()].filter(([p])=>p.endsWith(suffix));if(a.length!==1)throw Error("ambiguous "+suffix);const [path,{dir,row}]=a[0];const raw=readFileSync(d+dir+"/objects/"+row[3]);if(hash(raw)!==row[3])throw Error("object");return {path,live:row[1],before:row[3],text:raw.toString()};}
function replaceOne(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("bad splice "+a.slice(0,100));return s.replace(a,b);}
const root=find("🚪️io/📤️export/🏗️ifc/🦀️.rs");
const writer=find("🧰️writer/🦀️.rs");
const zone=find("🏘️original-zone-occurrence/🦀️.rs");
const quantity=find("📏️first-wall-quantity-publication/🦀️.rs");
const upper=find("🏗️ifc/🦴️original-structural-analysis/🦀️.rs");
quantity.text+="\n"+readFileSync(d+"ifc-zone-quantity-publication.rs","utf8");
zone.text+="\n"+readFileSync(d+"ifc-zone-quantity-occurrence-hook.rs","utf8");
writer.text=replaceOne(writer.text,"IfcSpaceQuantitySource, IfcTrayQuantityPredecessor","IfcSpaceQuantitySource, IfcZoneQuantitySource, IfcZoneQuantityPredecessor, IfcZoneQuantityPublication, IfcTrayQuantityPredecessor");
upper.text+="\nuse semio_os_kernel::InferenceError;\nuse semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{IfcZoneOccurrence,IfcZoneQuantitySource,IfcZoneQuantityPredecessor,IfcZoneQuantityPublication};\n";
upper.text+=readFileSync(d+"ifc-original-zone-quantities.rs","utf8")+"\n"+readFileSync(d+"ifc-zone-quantity-adapter.rs","utf8");
root.text=replaceOne(root.text,"let mut previous_zone=None;","let mut previous_zone=None;\n                                                                    let mut zone_receipts:[Option<_>;2]=[None,None];");
root.text=replaceOne(root.text,"for (zone_id,frontier,members) in [","for (zone_ordinal,(zone_id,frontier,members)) in [");
root.text=replaceOne(root.text,"] {\n                                                                        let mut zone=None;\n                                                                        assert_eq!(basin_turns!(cx,held.original_mut().unwrap().zone_occurrence_issued(","] .into_iter().enumerate() {\n                                                                        let mut zone=None;\n                                                                        assert_eq!(basin_turns!(cx,held.original_mut().unwrap().zone_occurrence_issued(");
root.text=replaceOne(root.text,"retire_sweep_states!(previous_zone);\n                                                                        previous_zone=zone;","if zone_ordinal>0 {\n                                                                            assert!(caller.turn(one,|cx| { basin_turn_budget(cx)?; if !cx.charge_retained_item(std::mem::size_of_val(&previous_zone),0,0)? {return Ok(false);} zone_receipts[zone_ordinal-1]=previous_zone.take(); Ok(true) }).expect(\"zone retention turn\").expect(\"zone retention\"));\n                                                                        }\n                                                                        previous_zone=zone;");
let fixture=readFileSync(d+"ifc-zone-quantity-fixture-splice.rs","utf8");
fixture=fixture.slice(fixture.indexOf("let mut last_zone_quantity_rows=None;"));
fixture=fixture.replace("zones[ordinal].as_ref().unwrap()","if ordinal<2 {zone_receipts[ordinal].as_ref().unwrap()} else {previous_zone.as_ref().unwrap()}");
fixture="use super::original_structural_analysis::OriginalZoneQuantities;\n                                                                    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcZoneQuantityPredecessor;\n"+fixture;
fixture+="\nretire_sweep_states!(zone_receipts);\n";
root.text=replaceOne(root.text,"retire_sweep_states!(previous_zone);","retire_sweep_states!(last_zone_quantity_rows,previous_zone);");
root.text=replaceOne(root.text,"retire_sweep_states!(last_later_quantity_rows,later_room_quantities);",fixture+"                                                                    retire_sweep_states!(last_later_quantity_rows,later_room_quantities);");
const output=d+"house-paid-zone-quantity-publication-delta";
if(existsSync(output))throw Error("target exists");
mkdirSync(output+"/objects",{recursive:true});
const rows=[root,writer,zone,quantity,upper].map(({path,live,before,text})=>{const digest=hash(text);writeFileSync(output+"/objects/"+digest,text);return [path,live,before,digest];});
const manifest=JSON.stringify(rows)+"\n";writeFileSync(output+"/updates.json",manifest);console.log(JSON.stringify({digest:hash(manifest),rows}));
