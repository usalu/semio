import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
const d=import.meta.dir+"/🗑️generated/", idx=readFileSync(d+"bim-canonical-1053.json");
const hash=(x:string|Buffer)=>createHash("sha256").update(x).digest("hex");
if(hash(idx)!=="37a62fafe47e0c8ae00637f302fce0ab98f0ad29f1aae6419035b33344633efb")throw Error("index");
const index=JSON.parse(idx.toString()), files=new Map<string,any>();
for(const [dir,pin] of index.deltas){const raw=readFileSync(d+dir+"/updates.json");if(hash(raw)!==pin)throw Error("stage "+dir);for(const row of JSON.parse(raw.toString()))files.set(row[0],{dir,row});}
function find(suffix:string){const a=[...files.entries()].filter(([p])=>p.endsWith(suffix));if(a.length!==1)throw Error("ambiguous "+suffix);const [path,{dir,row}]=a[0];const raw=readFileSync(d+dir+"/objects/"+row[3]);if(hash(raw)!==row[3])throw Error("object");return {path,live:row[1],before:row[3],text:raw.toString()};}
function replaceOne(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("bad splice "+a.slice(0,120));return s.replace(a,b);}
const root=find("🚪️io/📤️export/🏗️ifc/🦀️.rs");
const writer=find("🧰️writer/🦀️.rs");
const quantity=find("📏️first-wall-quantity-publication/🦀️.rs");
const source=find("🏗️ifc/📏️original-dimension-occurrence/🦀️.rs");
quantity.text+="\n"+readFileSync(d+"ifc-dimension-quantity-publication.rs","utf8");
source.text+="\n"+readFileSync(d+"ifc-original-dimension-quantity.rs","utf8");
writer.text=replaceOne(writer.text,"IfcZoneQuantitySource, IfcZoneQuantityPredecessor, IfcZoneQuantityPublication,","IfcZoneQuantitySource, IfcZoneQuantityPredecessor, IfcZoneQuantityPublication, IfcDimensionQuantitySource, IfcDimensionQuantityPredecessor, IfcDimensionQuantityPublication,");
const anchor="capture_annotation_containment!(annotation.as_ref().unwrap(),3434);";
root.text=replaceOne(root.text,anchor,anchor+`
                                                                    use super::original_dimension_occurrence::OriginalDimensionQuantity;
                                                                    let mut dimension_quantity_sources:[Option<OriginalDimensionQuantity>;5]=std::array::from_fn(|_|None);
                                                                    dimension_quantity_sources[0]=basin_turns!(cx,OriginalDimensionQuantity::capture(&read,revision,0,dimension.as_ref().unwrap(),cx));
`);
const next="capture_annotation_containment!(next_dimension.as_ref().and_then(|owner|owner.product()).unwrap(),id);";
root.text=replaceOne(root.text,next,next+`
                                                                        dimension_quantity_sources[ordinal]=basin_turns!(cx,OriginalDimensionQuantity::capture(
                                                                            &read,revision,ordinal,next_dimension.as_ref().unwrap().quantity_geometry().unwrap(),cx
                                                                        ));
`);
const splice=`
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcDimensionQuantityPredecessor;
let mut last_dimension_quantity_rows=None;
for (ordinal,first_row,expected) in [(0usize,5107u64,10.0),(1,5110,10.0),(2,5113,10.0),(3,5116,0.37),(4,5119,8.0)]{
    let preceding=if ordinal==0 {IfcDimensionQuantityPredecessor::Zone(last_zone_quantity_rows.as_ref().unwrap())}
        else {IfcDimensionQuantityPredecessor::Dimension(last_dimension_quantity_rows.as_ref().unwrap())};
    let mut rows=None;
    let mut turn=|grant|caller.turn(grant,|cx|{
        basin_turn_budget(cx)?;
        Ok(held.original_mut().unwrap().dimension_quantities_issued(
            &read,ordinal,preceding,&containment_annotations[ordinal],
            dimension_quantity_sources[ordinal].as_ref().unwrap(),&mut rows,cx
        ))
    }).expect("dimension quantity turn").expect("dimension quantity publication");
    assert_eq!(turn(denied),None);
    assert_eq!((0..16384).find_map(|_|turn(one)),Some(first_row+2));
    assert_eq!(turn(one),Some(first_row+2));
    for (row,id) in (first_row..first_row+3).enumerate(){assert_eq!(rows.as_ref().unwrap().id_at(row),Some(id));}
    let actual=caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcDimensionQuantitySource;
        Ok(dimension_quantity_sources[ordinal].as_ref().unwrap().dimension_quantity_value_step(&read,ordinal,cx))
    }).expect("dimension total turn").expect("dimension total").unwrap();
    assert!((actual-expected).abs()<1e-8);
    retire_sweep_states!(last_dimension_quantity_rows);
    last_dimension_quantity_rows=rows;
}
`;
root.text=replaceOne(root.text,"retire_sweep_states!(zone_receipts);",splice+"\nretire_sweep_states!(zone_receipts);");
root.text=replaceOne(root.text,"retire_sweep_states!(last_zone_quantity_rows,previous_zone);","retire_sweep_states!(last_dimension_quantity_rows,dimension_quantity_sources,last_zone_quantity_rows,previous_zone);");
const output=d+"house-paid-dimension-quantity-publication-delta";
if(existsSync(output))throw Error("target exists");
mkdirSync(output+"/objects",{recursive:true});
const rows=[root,writer,quantity,source].map(({path,live,before,text})=>{const digest=hash(text);writeFileSync(output+"/objects/"+digest,text);return [path,live,before,digest];});
const manifest=JSON.stringify(rows)+"\n";writeFileSync(output+"/updates.json",manifest);console.log(JSON.stringify({digest:hash(manifest),rows}));
