import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){const path=root+part,before=globalThis.rotaryHammerPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notDeepEqual(before,after);out.push([path,before,after]);}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{
 let stock=s.split("\n").find(x=>x.includes('let stock = if matches!(measure, ProcessMeasure::SpotWeld'));
 s=once(s,stock,stock.replace('ProcessMeasure::BlindRivet { .. }','ProcessMeasure::BlindRivet { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. }'));
 let line=s.split("\n").find(x=>x.includes('if matches!(capability.recipe, MeasureRecipe::SpotWeld'));
 s=once(s,line,line.replace('MeasureRecipe::NailGunContact { .. }','MeasureRecipe::NailGunContact { .. } | MeasureRecipe::RotaryHammerAnchorBore { .. }'));
 line='        ProcessMeasure::ScrewGunDrive { head_radius,length,.. } => Some([2.0**head_radius,2.0**head_radius,*length]),';
 const block=`        ProcessMeasure::RotaryHammerAnchorBore { radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset,.. } => {
            let positive=[*radius,*depth,*tip_length,*max_drill_depth,*usable_bit_length,*stop_depth,*approach,*minimum_web,*minimum_edge,*collar_radius,*collar_height,*guard_radius,*guard_height].into_iter().chain(*body_size).all(|value|value.is_finite()&&value>0.0);
            let valid=positive && body_offset.iter().all(|value|value.is_finite()) && *tip_length<*depth && *depth<=*max_drill_depth && *depth<=*usable_bit_length && (*stop_depth-*depth).abs()<1e-8 && *approach>=*depth && *collar_radius>*radius && *guard_radius>=*collar_radius && *guard_height>=*collar_height;
            valid.then_some([2.0**guard_radius,*guard_height,*depth])
        },`;
 s=once(s,line,block+'\n'+line);
 line=s.split("\n").find(x=>x.includes('if matches!(&assessment.measure, ProcessMeasure::SpotWeld'));
 return once(s,line,line.replace('ProcessMeasure::NailGunContact { .. }','ProcessMeasure::NailGunContact { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. }'));
});
await edit("📌️panels/🛍️catalogue/🧪️tests/🔬️unit/stock-capabilities.json",s=>{let doc=JSON.parse(s);assert(!doc.rotaryHammer);doc.rotaryHammer={capabilityId:"anchorHole",activation:"placeCapability",guidance:"Confirm support, clamp and extraction"};return JSON.stringify(doc,null,2)+"\n";});
await edit("📌️panels/🛍️catalogue/🧪️tests/🔬️unit/🦀️.rs",s=>{
 const law=`
/// 🧱️ A Rotary Hammer row selects guarded placement and asks for fixture evidence.
#[test]
fn rotary_hammer_catalogue_routes_to_guarded_placement() {
    let law: serde_json::Value = serde_json::from_str(include_str!("stock-capabilities.json")).unwrap();
    let expected = &law["rotaryHammer"];
    let capability_id = expected["capabilityId"].as_str().unwrap();
    let binding = || "length".to_owned();
    let vector = || std::array::from_fn(|_| binding());
    let mut rotary = capability(capability_id, Vec::new());
    rotary.recipe = MeasureRecipe::RotaryHammerAnchorBore {
        radius: binding(), depth: binding(), tip_length: binding(), max_drill_depth: binding(), usable_bit_length: binding(), stop_depth: binding(), approach: binding(), minimum_web: binding(), minimum_edge: binding(), collar_radius: binding(), collar_height: binding(), guard_radius: binding(), guard_height: binding(), body_size: vector(), body_offset: vector(),
    };
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop { machines: vec![machine(vec![rotary])] };
    let projection = project_in(&fixture, semio_ui_locale::Locale::En);
    let rendered = row(&projection, capability_id);
    assert_eq!(rendered["component"]["target"]["activation"], expected["activation"]);
    assert_eq!(rendered["component"]["target"]["args"], serde_json::json!({"machineId":"saw","capabilityId":capability_id}));
    assert!(rendered["component"]["description"].as_str().unwrap().contains(expected["guidance"].as_str().unwrap()));
}
`;
 return once(s,'/// ✅️ An ok row is actionable',law+'\n/// ✅️ An ok row is actionable');
});
for(const[p,,a]of out){if(!p.endsWith('.rs'))continue;const r=Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(a),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+' '+r.stderr.toString())}
assert(!Bun.argv.includes('--apply'));export const plannedEdits=out;console.log('Rotary selected-member arm, exact tool dimensions, pointer gate and catalogue law staged.');
