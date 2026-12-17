import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';let patches=[];
async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs',s=>{let a='#[test]\nfn sqlite_snapshot_process3d_tool_change_native_formats_round_trip()';let i=s.indexOf(a);if(i<0)throw Error('test anchor');return s.slice(0,i)+`#[test]
fn sqlite_snapshot_process3d_band_saw_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word); let f = f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe = MeasureRecipe::BandSawCurve { kerf:"kerf".into(), blade_width:"width".into(), minimum_radius:"radius".into(), throat_depth:"throat".into(), max_cut_height:"height".into() };
        expected.stock_payload.material = Some(crate::snapshot::StockMaterial::Timber);
        expected.step_payloads.push(ProcessStep { id:"band".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::BandSawCurve { kerf:f,blade_width:f,minimum_radius:f,throat_depth:f,max_cut_height:f,path:[[f;2];3],pose:pose(f) } });
        let text=Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();assert_full(&text,&expected,word);
        let binary=Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();assert_full(&binary,&expected,word);
    }
}
`+s.slice(i)});
await edit('✏️editor/🎮️commands/🌍️world/🧪️tests/🔬️unit/🦀️.rs',s=>s+`
/// 🪚️ The ghost uses the exact profile intersection, rather than offsets at the centreline endpoints.
#[test]
fn band_saw_preview_uses_the_proven_profile_edges() {
    use semio_s_artifact_process_process3d_inferences::band_saw::{BandSawSettings,resolve_band_saw};
    use semio_s_artifact_process_process3d_model::snapshot::Pose;
    let settings = BandSawSettings { kerf:0.0015,blade_width:0.01,minimum_radius:0.04,throat_depth:0.44,max_cut_height:0.3 };
    let pose = Pose { position:[0.08,0.06,0.02], ..Pose::default() };
    let path=[[0.0,0.0],[0.07071067811865475-0.08,0.07071067811865475-0.06],[-0.02,0.02]];
    let plan=resolve_band_saw(settings,&path,&pose,[[0.0,0.0,0.0],[0.08,0.08,0.02]],true).unwrap();
    let json=placement::band_saw_ghost_json(&plan,"ok");
    let segments: serde_json::Value=serde_json::from_str(&json).unwrap();
    let rows=segments.as_array().unwrap();
    for profile in &plan.pieces {
        let start=profile.outline[profile.arc_index];
        assert!(rows.iter().any(|row| row["from"][0].as_f64().is_some_and(|x|(x-start[0]).abs()<1e-12) && row["from"][1].as_f64().is_some_and(|y|(y-start[1]).abs()<1e-12)));
    }
    assert!(rows.iter().any(|row| row["from"][2].as_f64()==Some(0.0) && row["to"][2].as_f64()==Some(0.02)));
}
`);
await fs.writeFile(new URL('./band-focused.patch',import.meta.url),patches.join(''));console.log('focused tests staged');
