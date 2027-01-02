import { strict as assert } from "node:assert";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import { createTwoFilesPatch, applyPatch } from "diff";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model",test=base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🔬️bestest-load/🦀️.rs",manifest=base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/📦️packages/🦀️rust/Cargo.toml",lock=base+"/Cargo.lock";
const testBody=String.raw`

#[test]
fn stepped_receiving_refuses_the_same_unsupported_native_fields() {
    use semio_framework_value::DslValue;
    let original = EnergyModelSnapshot::document_value(&semio_s_plugin_energy_engine_bestest::model("600").expect("case"));
    for variant in 0..3 {
        let mut document = original.clone();
        let DslValue::Object(fields) = &mut document else { panic!("document") };
        if variant == 0 {
            fields.retain(|(name, _)| name != "portableWeather");
        } else {
            let DslValue::Object(model) = &mut fields.iter_mut().find(|(name, _)| name == "model").expect("model").1 else { panic!("model") };
            if variant == 1 { model.push(("unexpected_field".into(), DslValue::Bool(true))); }
            else { model.iter_mut().find(|(name, _)| name == "zones").expect("zones").1 = DslValue::Null; }
        }
        if let Ok(value) = EnergyModelSnapshot::from_document(document.clone()) { done(value); panic!("direct receiver accepted {variant}"); }
        if let Ok(value) = semio_s_artifact_energy_model_snapshot_bridge::receive_stepped::<EnergyModelSnapshot>(document) { done(value); panic!("stepped receiver accepted {variant}"); }
    }
}

#[test]
fn stepped_receiving_preserves_the_original_portable_weather_document() {
    use semio_framework_value::DslValue;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    let weather: DslValue = from_json_str(include_str!("../../🌧️portable-weather/🧪️.json"), JsonMemberPolicy::Reject).expect("weather fixture");
    let link = weather.get("link").unwrap().clone();
    let capture = DslValue::object([("link".into(), link.clone()), ("source".into(), weather.get("source").unwrap().clone())]);
    let mut document = EnergyModelSnapshot::document_value(&semio_s_plugin_energy_engine_bestest::model("600").expect("case"));
    let DslValue::Object(fields) = &mut document else { panic!("document") };
    fields.iter_mut().find(|(key, _)| key == "weatherLink").unwrap().1 = link;
    fields.iter_mut().find(|(key, _)| key == "portableWeather").unwrap().1 = capture.clone();
    let direct = EnergyModelSnapshot::from_document(document.clone()).expect("direct");
    let received = semio_s_artifact_energy_model_snapshot_bridge::receive_stepped::<EnergyModelSnapshot>(document).expect("stepped");
    assert_eq!(direct, received);
    assert_eq!(direct.encode_pack(), received.encode_pack());
    assert!(received.selected_portable_weather().is_some());
    done(direct); done(received);
}

`;
let source=readFileSync(resolve(root,test),"utf8"),man=readFileSync(resolve(root,manifest),"utf8"),locked=readFileSync(resolve(root,lock),"utf8");
assert.ok(!source.includes("stepped_receiving_refuses_the_same_unsupported_native_fields"));assert.ok(man.includes("semio-s-artifact-energy-model-snapshot-bridge = { workspace = true }"));
const entry=locked.match(/\[\[package\]\]\nname = "semio-s-artifact-energy-model-snapshot-tests"\n[\s\S]*?\n\]/u)?.[0];assert.ok(entry?.includes(' "semio-s-artifact-energy-model-snapshot-bridge",'));
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"), changes=[[test,source,source+testBody.replaceAll("\\u{1f327}\\uFE0F", "🌧️").replaceAll("\\u{1f9ea}\\uFE0F", "🧪️")]], rows=[],patches=[];
for(const [path,before,after] of changes){let diff=createTwoFilesPatch(`a/${path}`,`b/${path}`,before!,after!,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before!,diff,{fuzzFactor:0}),after);rows.push({path,pre:hash(before!),post:hash(after!)});patches.push(diff);}
const patch=patches.join(""),out=resolve(import.meta.dir,"🗑️generated/natural-json-publication");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"json-parity",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs:[{path:manifest,sha256:hash(man)},{path:lock,sha256:hash(locked)},{path:base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🌧️portable-weather/🧪️.json",sha256:hash(readFileSync(resolve(root,base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🌧️portable-weather/🧪️.json"),"utf8"))}]},null,2)+"\n");const verified=readPatchStageV1(root,out,readLandPolicyV1());verified.verify();verified.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),files:rows.length}));
