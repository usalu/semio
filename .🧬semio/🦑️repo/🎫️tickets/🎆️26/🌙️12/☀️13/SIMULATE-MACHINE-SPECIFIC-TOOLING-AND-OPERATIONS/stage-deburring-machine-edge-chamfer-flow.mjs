import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fields,arrays,signed,booleans,snake,measure} from "./deburring-machine-edge-chamfer-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.deburringEdgePrefix;
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(part,rewrite) {
    const path=root+part,before=prefix?.get(path)??await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}
const name="DeburringMachineEdgeChamfer",keyword="deburringMachineEdgeChamfer";
const names=fields.map(snake).join(",");
const axes=key=>arrays[key]===2?["X","Y"]:["X","Y","Z"];
const numeric=fields.filter(k=>!booleans.has(k));
const words=numeric.flatMap(k=>arrays[k]?axes(k).map((suffix,i)=>[k+suffix,"&"+snake(k)+"["+i+"]"]):[[k,snake(k)]]);
const bools=[...booleans].map(k=>[k,snake(k)]);
await edit("📸️snapshot/🔀️flow-steps/🦀️.rs",s=>{
    const encode="        ProcessMeasure::"+name+" {"+names+"} => {\n"+
        "            for (key,value) in ["+words.map(([k,v])=>'("'+k+'",'+v+')').join(",")+"] {\n"+
        "                params.push(FlowParam{key:key.into(),value:value.to_string()});\n"+
        "            }\n"+
        "            for (key,value) in ["+bools.map(([k,v])=>'("'+k+'",'+v+')').join(",")+"] {\n"+
        "                params.push(FlowParam{key:key.into(),value:value.to_string()});\n"+
        "            }\n        }\n";
    const encodeAnchor="        ProcessMeasure::BiscuitJoinerSlot {";
    assert(s.includes(encodeAnchor));
    s=s.replace(encodeAnchor,()=>encode+encodeAnchor);
    const select=(key,tag)=>(signed.has(key)?"required_finite":"required_positive")+'("'+tag+'")?';
    const decodeFields=fields.map(k=>snake(k)+":"+(booleans.has(k)?"required_deburr_witness(\""+k+"\")?":
        arrays[k]?"["+axes(k).map(suffix=>select(k,k+suffix)).join(",")+"]":select(k,k))).join(",\n                ");
    const anchor='        "biscuitJoinerSlot" => {';
    const decode=`        "`+keyword+`" => {
            if node.params.iter().any(|p|p.key.starts_with("pose")) {return Err("Edge chamfer has no free placement pose".into());}
            let required_deburr_witness=|key:&str|->Result<bool,String>{
                match single(key)? {"true"=>Ok(true),"false"=>Ok(false),_=>Err(format!("Invalid Edge chamfer witness {key}"))}
            };
            let axis=[required_finite("outwardAxisX")?,required_finite("outwardAxisY")?,required_finite("outwardAxisZ")?];
            if ![[-1.,0.,0.],[1.,0.,0.],[0.,-1.,0.],[0.,1.,0.]].contains(&axis)
                ||!(0.0005..=0.005).contains(&required_positive("chamferWidth")?)
                ||!(0.0005..=0.005).contains(&required_positive("chamferDepth")?)
                ||!(0.02..=1.0).contains(&required_positive("edgeLength")?)
                ||!(0.001..=0.04).contains(&required_positive("feedSpeed")?){return Err("Invalid edge chamfer settings".into());}
            ProcessMeasure::`+name+` {
                `+decodeFields+`
            }
        }
`;
    return once(s,anchor,decode+anchor);
});
await edit("📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs",s=>{
    const anchor=" | ProcessMeasure::BiscuitJoinerSlot { .. }";
    assert.equal(s.split(anchor).length,3);
    return s.replaceAll(anchor,anchor+" | ProcessMeasure::"+name+" { .. }");
});
await edit("🧪️tests/🔬️unit/🦀️.rs",s=>{
 const marker="/// 🪵️ Mortiser Flow preserves authored setup",num=n=>Number.isInteger(n)?n+".0":String(n);
 const values=fields.map(k=>snake(k)+":"+(booleans.has(k)?String(measure[k]):arrays[k]?"["+measure[k].map(num).join(",")+"]":num(measure[k]))).join(",");
 const law=`/// 🪵️ Edge chamfer Flow retains the selected fixture and witnesses.
#[test] fn deburring_edge_flow_preserves_authored_fixture(){
 use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure,flow_node_from_process_step,process_step_from_flow_node};
 let measure=ProcessMeasure::DeburringMachineEdgeChamfer{`+values+`};let step=ProcessStep{id:"edge-chamfer".into(),label:"Edge Chamfer".into(),input:"stock".into(),enabled:true,origin:None,measure};
 let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);let mut missing=node.clone();missing.params.retain(|p|p.key!="supportMinX");assert!(process_step_from_flow_node(&missing).is_err());for (key,value) in [("outwardAxisX","1"),("chamferDepth","0"),("feedSpeed","0")] {let mut invalid=node.clone();invalid.params.iter_mut().find(|p|p.key==key).unwrap().value=value.into();assert!(process_step_from_flow_node(&invalid).is_err());}let mut bad=node;bad.params.iter_mut().find(|p|p.key=="guarded").unwrap().value="1".into();assert!(process_step_from_flow_node(&bad).is_err());
}

`;return once(s,marker,law+marker);
});
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Edge chamfer Flow and neutral fixture law staged.");
export {plannedEdits};
