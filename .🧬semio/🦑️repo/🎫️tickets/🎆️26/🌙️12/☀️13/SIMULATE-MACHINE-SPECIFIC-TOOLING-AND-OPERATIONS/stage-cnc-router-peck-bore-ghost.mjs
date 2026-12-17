import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement";
const base=root+"/🦀️.rs", target=root+"/🌀️peck.rs";
const before=globalThis.cncPeckPrefix?.get(base)??await readDisk(base,"utf8");
assert(!(await Bun.file(target).exists())&&!globalThis.cncPeckPrefix?.has(target));
const source=`//! 🌀️ Bounded CNC router outline, retraction, workholding and swept hardware.
use semio_framework::DslValue;
use semio_s_artifact_process_process3d_inferences::cnc_peck::Plan;
use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;

type Point = [f64;3];
type ArcSegment = (&'static str,Point,Point);

fn bounds_segments(segments: &mut Vec<ArcSegment>, role: &'static str, [minimum,maximum]: [Point;2]) {
    let point=|index:usize|std::array::from_fn(|axis|if index&(1<<axis)==0 {minimum[axis]} else {maximum[axis]});
    for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {
        segments.push((role,point(a),point(b)));
    }
}

fn arc_segments(segments: &mut Vec<ArcSegment>, role: &'static str, center: Point, radius: f64, start: f64, sweep: f64, count: u32) {
    let rim=|i:u32| {
        let angle=start+sweep*f64::from(i)/f64::from(count);
        [center[0]+radius*angle.cos(),center[1]+radius*angle.sin(),center[2]]
    };
    segments.extend((0..count).map(|i|(role,rim(i),rim(i+1))));
}

/// 🪵️ Draws the exact capsule outline and cutter rims, plus conservative spindle and head envelopes.
pub fn cnc_peck_ghost_json(plan: &Plan, measure: &ProcessMeasure, state: &str) -> Option<String> {
    let ProcessMeasure::CncRouterPeckBore {radius,flute_length,bed_min,bed_max,cup_radius,cup_one,cup_two,cup_three,datum,..}=measure else {return None;};
    let mut segments=Vec::new();let [x,y,_]=*datum;
    for &tip in &plan.route {let shoulder=tip+plan.tip_height;for z in [shoulder,tip+flute_length] {arc_segments(&mut segments,"peckDrillShank",[x,y,z],*radius,0.0,std::f64::consts::TAU,24);}for i in 0..8{let a=std::f64::consts::TAU*(i as f64)/8.0;let at=[x+radius*a.cos(),y+radius*a.sin(),shoulder];segments.push(("peckPoint",[x,y,tip],at));segments.push(("peckDrillShank",at,[at[0],at[1],tip+flute_length]));}}
    segments.extend(plan.route.windows(2).map(|p|("peckPlungeRetreat",[x,y,p[0]],[x,y,p[1]])));
    for [cx,cy] in [cup_one,cup_two,cup_three] {arc_segments(&mut segments,"peckVacuumCup",[*cx,*cy,bed_max[2]],*cup_radius,0.0,std::f64::consts::TAU,24);}
    for (role,bounds) in [("peckBed",[*bed_min,*bed_max]),("peckColletSweep",plan.collet),("peckSpindleSweep",plan.spindle),("peckDustHoodSweep",plan.hood)] {bounds_segments(&mut segments,role,bounds);}
    let point=|point:Point|DslValue::Array(point.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),
        ("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),
        ("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}
`;
const anchor="/// 🛞️ Displays the blade and conservative wheeled, guarded motor sweeps.";
assert.equal(before.split(anchor).length,2);
const after=before.replace(anchor,"#[path = \"🌀️peck.rs\"]\nmod cnc_peck_preview;\npub use cnc_peck_preview::cnc_peck_ghost_json;\n"+anchor);
const plannedEdits=[[base,before,after],[target,null,source]];
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path)) <= 256, path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("CNC slot capsule, plunge/feed/retract, bed and spindle/head preview staged.");
