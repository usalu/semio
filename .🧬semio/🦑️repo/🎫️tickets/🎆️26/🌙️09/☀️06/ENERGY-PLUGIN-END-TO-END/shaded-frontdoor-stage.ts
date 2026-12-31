import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const eng="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/",art="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",session=art+"🧵️simulation-session/🦀️.rs",schema=art+"✏️editor/🧵️simulation-session/🔣️.json",sessionTest=art+"🧵️simulation-session/🧪️tests/🔬️unit/🦀️.rs",modelTest=eng+"🔋️model/🧪️tests/🔬️unit/🦀️.rs",simTest=eng+"🧪️sim/🧪️tests/🔬️unit/🦀️.rs";
const original=new Map<string,string>(),updated=new Map<string,string>();
for(const part of parsePatch(readFileSync(resolve(import.meta.dir,"projection-shaded-refusal.patch"),"utf8"))){const p=part.newFileName?.slice(2);if(!p)throw Error("path");const old=readFileSync(p,"utf8"),next=applyPatch(old,part,{fuzzFactor:0});if(next===false)throw Error("stale "+p);original.set(p,old);updated.set(p,next);}
for(const p of [session,schema,sessionTest,simTest]){const old=readFileSync(p,"utf8");original.set(p,old);updated.set(p,old);}
const once=(text:string,before:string,after:string)=>{if(text.split(before).length!==2)throw Error("preimage drift "+before.slice(0,120));return text.replace(before,after)};
let m=updated.get(modelTest)!;
m=once(m,"    window.vertices_m.clear();\n    assert!(window.supports_scalar_projection());","    window.vertices_m = vec![[4.0,0.0,0.2],[6.0,0.0,0.2],[6.0,0.0,1.0],[4.0,0.0,1.0]];\n    assert!(window.supports_scalar_projection());\n    window.vertices_m.clear();\n    assert!(window.supports_scalar_projection());");updated.set(modelTest,m);
let s=updated.get(session)!;
s=once(s,"pub const ALL: [Self; 46] = [","pub const ALL: [Self; 47] = [");
s=once(s,"Self::WeatherNotOpen, Self::Variant, Self::ParametricHold, Self::AirDesignInvalid];","Self::WeatherNotOpen, Self::Variant, Self::ParametricHold, Self::AirDesignInvalid, Self::ModelRefused(ModelRule::UnsupportedFenestrationProjection)];");
s=once(s,'                ModelRule::FenestrationPolygon => "modelFenestrationPolygon",','                ModelRule::FenestrationPolygon => "modelFenestrationPolygon",\n                ModelRule::UnsupportedFenestrationProjection => "modelUnsupportedFenestrationProjection",');
const en="Window {0} has a triangular outline; remove its overhang and fins or use a rectangular outline";
const de="Fenster {0} hat einen dreieckigen Umriss; Überstand und Seitenblenden entfernen oder einen rechteckigen Umriss verwenden";
s=once(s,'                ModelRule::FenestrationPolygon => LocalizedLabel::native("The outline of window {0} is not a polygon in the plane of its surface", "Der Umriss von Fenster {0} ist kein Vieleck in der Ebene seiner Fläche"),','                ModelRule::FenestrationPolygon => LocalizedLabel::native("The outline of window {0} is not a polygon in the plane of its surface", "Der Umriss von Fenster {0} ist kein Vieleck in der Ebene seiner Fläche"),\n                ModelRule::UnsupportedFenestrationProjection => LocalizedLabel::native('+JSON.stringify(en)+', '+JSON.stringify(de)+'),');updated.set(session,s);
let j=updated.get(schema)!;
const end='        "de": "Lüftungsanlagenauslegung {0} ist ungültig; Luftkreis, Zeitpläne, Auslässe und Geräte prüfen"\n      }\n    ],\n    "receiving"';
const added='        "de": "Lüftungsanlagenauslegung {0} ist ungültig; Luftkreis, Zeitpläne, Auslässe und Geräte prüfen"\n      },\n      {\n        "code": 46,\n        "id": "modelUnsupportedFenestrationProjection",\n        "verdict": "danger",\n        "args": ["objectId"],\n        "en": '+JSON.stringify(en)+',\n        "de": '+JSON.stringify(de)+'\n      }\n    ],\n    "receiving"';
j=once(j,end,added);JSON.parse(j);updated.set(schema,j);
let t=updated.get(sessionTest)!;
const test=[
"",
"#[test]",
"fn shaded_triangle_fault_is_a_localized_model_refusal_before_precompute() {",
"    let (_, template) = scenario();",
"    for use_fin in [false, true] {",
"        let mut model = crate::examples::bestest_600::model();",
"        let window = &mut model.fenestrations[0];",
"        window.vertices_m = vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]];",
"        if use_fin { window.fin_depth_m = 0.5; } else { window.overhang_depth_m = 0.5; }",
"        let id = window.id.0;",
"        let mut job = RunFixture::new(identity(), document(&model), SimulationConfig { warmup_days: 0, ..template.clone() });",
"        let run = drive(&mut job, 1);",
"        assert_eq!(run.settled, Stepped::Fault);",
"        let step = run.ticks.last().unwrap().steps.last().unwrap();",
"        assert_eq!(step.kind, ToolRunStepKind::Danger);",
"        assert_eq!(EnergySimulationRunReason::from_code(step.reason), Some(EnergySimulationRunReason::ModelRefused(crate::model::ModelRule::UnsupportedFenestrationProjection)));",
"        assert_eq!(step.args, vec![ToolRunStepArg::Unsigned(u64::from(id))]);",
"        assert_eq!(job.numerical.as_ref().unwrap().stage(), EnergyJobStage::Validate);",
"        close(&mut job);",
"    }",
"}",""].join("\n");
t=once(t,"//#endregion 🦶️RunJob",test+"\n//#endregion 🦶️RunJob");updated.set(sessionTest,t);

let numerical=updated.get(simTest)!;
numerical+=[
"",
"#[test]",
"fn funded_validation_refuses_only_shaded_triangles_before_precompute() {",
"    for (vertices, overhang, fin, expected) in [",
"        (vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]], 0.0, 0.0, false),",
"        (vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]], 0.5, 0.0, true),",
"        (vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]], 0.0, 0.5, true),",
"        (vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[3.0,0.0,2.0],[1.0,0.0,2.0]], 0.5, 0.0, false),",
"    ] {",
"        let mut model = test_model_single_zone();",
"        model.fenestrations.push(crate::model::Fenestration {",
"            id: crate::model::EntityId(31), name: \"aperture\".into(), surface_id: crate::model::EntityId(30),",
"            u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,",
"            frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0, overhang_depth_m: overhang,",
"            overhang_offset_m: 0.0, fin_depth_m: fin, fin_offset_m: 0.0, glazing_construction_id: None, vertices_m: vertices,",
"        });",
"        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig { run_period_end_month: 1, run_period_end_day: 1, ..SimulationConfig::default() }).unwrap());",
"        for _ in 0..1_000_000 {",
"            if job.refusal().is_some() || job.stage() != EnergyJobStage::Validate { break; }",
"            let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);",
"        }",
"        if expected {",
"            let refusal = job.refusal().unwrap();",
"            assert_eq!((refusal.rule, refusal.entity), (crate::model::ModelRule::UnsupportedFenestrationProjection, 31));",
"            assert_eq!(job.stage(), EnergyJobStage::Validate);",
"        } else {",
"            assert!(job.refusal().is_none());",
"            assert_ne!(job.stage(), EnergyJobStage::Validate);",
"            if overhang == 0.0 && fin == 0.0 {",
"                for _ in 0..1_000_000 {",
"                    if job.stage() == EnergyJobStage::InitializeZones { break; }",
"                    assert!(!matches!(fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original), Seen::Fault));",
"                }",
"                assert_eq!(job.stage(), EnergyJobStage::InitializeZones);",
"            }",
"        }",
"        close_owned_job(&mut job);",
"    }",
"}",""].join("\n");
updated.set(simTest,numerical);

const sha=(v:string)=>createHash("sha256").update(v).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(const [p,next] of updated){const old=original.get(p)!;if(next===old)continue;rows.push({path:p,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch("a/"+p,"b/"+p,old,next,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"))}
const inputPaths=[eng+"🧪️sim/🧱️state/🦀️.rs",eng+"🧪️sim/🏃️run/🦀️.rs",eng+"🧠️precompute/🏗️precompute-builder/🦀️.rs",art+"🧵️simulation-session/🧵️run-job/🦀️.rs",art+"🧵️simulation-session/🧮️retained-input/🦀️.rs",art+"✏️editor/🖥️editor-impl/🦀️.rs",art+"✏️editor/🎭️modes/✏️edit/🛠️tools/⚡️simulation/🦀️.rs"];
const inputs=inputPaths.map(path=>({path,sha256:sha(readFileSync(path,"utf8"))}));
const stage=resolve(import.meta.dir,"🗑️generated/shaded-frontdoor"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"projection",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs},null,2)+"\n");
readPatchStageV1(process.cwd(),stage,readLandPolicyV1()).verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,inputs:inputs.length,ready:false}));
