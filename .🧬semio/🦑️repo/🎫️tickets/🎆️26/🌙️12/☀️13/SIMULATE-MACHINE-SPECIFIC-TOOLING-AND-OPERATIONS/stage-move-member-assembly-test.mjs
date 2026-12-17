import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const f="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🔩️blind-rivet/🦀️.rs";
const before=await readFile(f,"utf8");let s=before;
function replace(a,z){assert.equal(s.split(a).length,2,a);s=s.replace(a,z);}
replace('    scene.steps.push(step("place-upper", stock, place(upper)));',`    let spacing = 0.2;
    let (mut separate, upper_size) = upper;
    separate[0] += spacing;
    scene.steps.push(step("place-upper", stock, place((separate, upper_size))));`);
replace(`    let drilled = |part, z| ProcessMeasure::Drill { radius: n(part, "radius"), depth: 0.01,
        pose: Pose { position: [pose.position[0], pose.position[1], z], ..Pose::default() } };
    scene.steps.push(step("drill-low", &unbored_lower, drilled("lower", -0.0005)));
    scene.steps.push(step("drill-high", &unbored_upper, drilled("upper", 0.00075)));
    let lower_id = piece_id("drill-low", 0);
    let upper_id = piece_id("drill-high", 0);`,`    let drilled = |part, x, z| ProcessMeasure::TwistDrill {
        radius: n(part, "radius"), point_angle: 118_f64.to_radians(), fluted_depth: 0.035, stroke: 0.04,
        bore_depth: 0.006, remaining_web: 0.003, clearance: 0.0005, through: true, required_material: material,
        pose: Pose { position: [pose.position[0] + x, pose.position[1], z], ..Pose::default() },
    };
    scene.steps.push(step("drill-low", &unbored_lower, drilled("lower", 0.0, lower.0[2] + lower.1[2])));
    scene.steps.push(step("drill-high", &unbored_upper, drilled("upper", spacing, upper.0[2] + upper.1[2])));
    let lower_id = piece_id("drill-low", 0);
    let drilled_upper = piece_id("drill-high", 0);
    assert!(blind_rivet_plan_at(&scene, 3, [&lower_id, &drilled_upper], tool, &pose).is_err());
    let offset = [-spacing, 0.0, 0.0];
    assert!(semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene, 3, &drilled_upper, offset).is_ok());
    scene.steps.push(step("move-upper", &drilled_upper, ProcessMeasure::MoveMember { offset }));
    let upper_id = piece_id("move-upper", 0);`);
const tail=s.indexOf('    let upper_id = piece_id("move-upper", 0);');
assert(tail>=0);
s=s.slice(0,tail)+s.slice(tail).replaceAll('(&scene, 3, [&','(&scene, 4, [&').replace('(&scene, 4, [&after_obstruction','(&scene, 5, [&after_obstruction');
replace("    scene.steps[3].enabled = false;",`    assert!(semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene,5,&upper_after,[spacing,0.0,0.0]).is_err());
    scene.steps[4].enabled = false;`);
if(Bun.argv.includes("--apply")){assert.equal(await readFile(f,"utf8"),before);await writeFile(f,s);}
console.log("Verified through drill, move and rivet acceptance anchors");
