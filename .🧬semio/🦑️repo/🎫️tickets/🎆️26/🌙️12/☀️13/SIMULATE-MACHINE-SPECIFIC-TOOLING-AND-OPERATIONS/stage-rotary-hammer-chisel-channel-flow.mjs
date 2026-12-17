import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fields,arrays,signed,booleans,snake,measure} from "./rotary-hammer-chisel-channel-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.rotaryChiselPrefix;
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(part,rewrite) {
    const path=root+part,before=prefix?.get(path)??await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}
const name="RotaryHammerChiselChannel",keyword="rotaryHammerChiselChannel";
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
    const decodeFields=fields.map(k=>snake(k)+":"+(booleans.has(k)?"required_chisel_witness(\""+k+"\")?":
        arrays[k]?"["+axes(k).map(suffix=>select(k,k+suffix)).join(",")+"]":select(k,k))).join(",\n                ");
    const anchor='        "biscuitJoinerSlot" => {';
    const decode=`        "`+keyword+`" => {
            if node.params.iter().any(|p|p.key.starts_with("pose")) {return Err("Rotary chisel channel has no free placement pose".into());}
            let required_chisel_witness=|key:&str|->Result<bool,String>{
                match single(key)? {"true"=>Ok(true),"false"=>Ok(false),_=>Err(format!("Invalid Rotary chisel channel witness {key}"))}
            };
            if required_finite("axisX")?.abs()>1e-12||required_finite("axisY")?.abs()>1e-12||(required_finite("axisZ")?+1.0).abs()>1e-12 {return Err("Rotary chiselling requires a vertical downward axis".into());}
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
 const law=`/// 🪵️ Rotary chisel channel Flow retains the selected fixture and witnesses.
#[test] fn rotary_hammer_chisel_channel_flow_preserves_authored_fixture(){
 use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure,flow_node_from_process_step,process_step_from_flow_node};
 let measure=ProcessMeasure::RotaryHammerChiselChannel{`+values+`};let step=ProcessStep{id:"rotary-hammer-chisel-channel".into(),label:"Rotary Chisel Channel".into(),input:"stock".into(),enabled:true,origin:None,measure};
 let node=flow_node_from_process_step(&step,0,None);assert_eq!(process_step_from_flow_node(&node).unwrap(),step);let mut missing=node.clone();missing.params.retain(|p|p.key!="startX");assert!(process_step_from_flow_node(&missing).is_err());let mut reversed=node.clone();reversed.params.iter_mut().find(|p|p.key=="axisZ").unwrap().value="1".into();assert!(process_step_from_flow_node(&reversed).is_err());let mut bad=node;bad.params.iter_mut().find(|p|p.key=="extractionConfirmed").unwrap().value="1".into();assert!(process_step_from_flow_node(&bad).is_err());
}

`;return once(s,marker,law+marker);
});
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Rotary chisel channel Flow and neutral fixture law staged.");
export {plannedEdits};
