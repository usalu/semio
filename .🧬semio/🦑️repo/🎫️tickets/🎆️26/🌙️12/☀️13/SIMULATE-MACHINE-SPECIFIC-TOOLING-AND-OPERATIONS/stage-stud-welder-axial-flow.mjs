import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fields,arrays,signed,booleans,snake} from "./stud-welder-axial-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.studWelderPrefix;
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(part,rewrite) {
    const path=root+part,before=prefix?.get(path)??await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}
const name="StudWelderAxial",keyword="studWelderAxial";
const names=fields.map(snake).join(",");
const axes=key=>arrays[key]===2?["Min","Max"]:["X","Y","Z"];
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
    const decodeFields=fields.map(k=>snake(k)+":"+(booleans.has(k)?"required_stud_witness(\""+k+"\")?":
        arrays[k]?"["+axes(k).map(suffix=>select(k,k+suffix)).join(",")+"]":select(k,k))).join(",\n                ");
    const anchor='        "biscuitJoinerSlot" => {';
    const decode=`        "`+keyword+`" => {
            if node.params.iter().any(|p|p.key.starts_with("pose")) {return Err("Stud welding has no free placement pose".into());}
            let required_stud_witness=|key:&str|->Result<bool,String>{
                match single(key)? {"true"=>Ok(true),"false"=>Ok(false),_=>Err(format!("Invalid stud welding witness {key}"))}
            };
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
    const marker="/// 🪵️ Mortiser Flow preserves authored setup";
    const path="🧫️cases/stud-welder-axial-contact.json";
    const fieldsRust=fields.map(k=>{
        if(k==="fusionRadius") return 'fusion_radius:fixture["fusion"]["radius"].as_f64().unwrap()';
        if(["radius","length"].includes(k)) return snake(k)+':fixture["stud"]["'+k+'"].as_f64().unwrap()';
        if(["basePenetration","studPenetration","minBottomWeb","currentAmps","durationSeconds"].includes(k)) return snake(k)+':fixture["fusion"]["'+k+'"].as_f64().unwrap()';
        if(booleans.has(k)) return snake(k)+':fixture["fixture"]["'+k+'"].as_bool().unwrap()';
        if(k==="datum") return 'datum:serde_json::from_value(fixture["datum"].clone()).unwrap()';
        if(k.startsWith("table")||k.startsWith("clamp")) return snake(k)+':serde_json::from_value(fixture["fixture"]["'+(k.startsWith("table")?"table":"clamp")+'"]['+(k.endsWith("Min")?0:1)+'].clone()).unwrap()';
        if(arrays[k]) return snake(k)+':serde_json::from_value(fixture["machine"]["'+k+'"].clone()).unwrap()';
        return snake(k)+':fixture["machine"]["'+k+'"].as_f64().unwrap()';
    }).join(",\n        ");
    const law=`/// 🧲️ Stud Flow retains calibrated current, signed fixture bounds and all three witnesses.
#[test]
fn stud_welder_flow_preserves_contact_witnesses() {
    use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure, flow_node_from_process_step, process_step_from_flow_node};
    let fixture:serde_json::Value=serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../../🧬️schema/💡️inferences/🧪️tests/`+path+`"))).unwrap();
    let measure=ProcessMeasure::StudWelderAxial {
        `+fieldsRust+`
    };
    let step=ProcessStep{id:"stud".into(),label:"Axial stud".into(),input:"base".into(),enabled:true,origin:None,measure};
    let node=flow_node_from_process_step(&step,0,None);
    assert_eq!(process_step_from_flow_node(&node).unwrap(),step);
    let mut missing=node.clone();
    missing.params.retain(|p|p.key!="ratedCurrentMax");
    assert!(process_step_from_flow_node(&missing).is_err());
    let mut malformed=node;
    malformed.params.iter_mut().find(|p|p.key=="contactConfirmed").unwrap().value="1".into();
    assert!(process_step_from_flow_node(&malformed).is_err());
}

`;
    return once(s,marker,law+marker);
});
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Stud Welder calibrated Flow and witness law staged.");
export {plannedEdits};
