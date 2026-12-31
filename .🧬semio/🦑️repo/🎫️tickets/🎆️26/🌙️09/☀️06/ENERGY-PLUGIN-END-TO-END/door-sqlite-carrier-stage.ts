import {applyPatch, parsePatch, createTwoFilesPatch} from "diff";
import {basename, isAbsolute, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";

const checkout = process.cwd();
const sources = new Map<string, string>();

function sourcePath(name: string): string {
  const path = resolve(checkout, name);
  if (isAbsolute(name) || name.split(/[\\/]/u).includes("..") || path.length > 256) throw Error(`Invalid draft path ${name}`);
  return path;
}

async function source(files: Map<string, string>, name: string): Promise<string> {
  return files.get(name) ?? Bun.file(sourcePath(name)).text();
}

async function applyStructural(files: Map<string, string>, patch: string): Promise<void> {
  for (const update of patch.split("\n*** Update File: ").slice(1)) {
    const [name, ...lines] = update.split("\n");
    const current = (await source(files, name!)).split("\n");
    let cursor = 0;
    for (let index = 0; index < lines.length;) {
      if (lines[index]?.startsWith("*** End Patch") || lines[index] === "") break;
      if (lines[index++] !== "@@") throw Error(`No hunk marker in ${name}`);
      const before: string[] = [], after: string[] = [];
      while (lines[index] !== undefined && /^[ +\-]/u.test(lines[index]!)) {
        const line = lines[index++]!;
        if (line[0] !== "+") before.push(line.slice(1));
        if (line[0] !== "-") after.push(line.slice(1));
      }
      const start = current.findIndex((value, index) => index >= cursor && value === before[0] && before.every((line, offset) => current[index + offset] === line));
      if (start < 0) throw Error(`Structural context changed in ${name}: ${before[0]}`);
      current.splice(start, before.length, ...after);
      cursor = start + after.length;
    }
    files.set(name!, current.join("\n"));
  }
}


import {createHash} from "node:crypto";
import {mkdirSync, writeFileSync, readFileSync} from "node:fs";
import {relative} from "node:path";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const ticket=import.meta.dir;
for(const filename of ["door-model-mount.patch","door-schema.patch","door-state.patch"]) {
 const draft=await Bun.file(resolve(ticket,filename)).text();
 if(draft.startsWith("*** Begin Patch")) await applyStructural(sources,draft);
 else for(const change of parsePatch(draft)) { const name=change.newFileName?.replace(/^b\//u,"");if(!name||change.oldFileName?.replace(/^a\//u,"")!==name)throw Error("expected existing source");const next=applyPatch(await source(sources,name),change,{fuzzFactor:0});if(next===false)throw Error(`stale ${filename}: ${name}`);sources.set(name,next); }
}
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any",io=base+"/🚪️io",test=io+"/🧪️tests/🔬️round-trip/🦀️.rs",manifest=io+"/📦️packages/🦀️rust/Cargo.toml",lock="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock",encoder=io+"/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧬️encoder/🦀️.rs";
const law=await Bun.file(resolve(ticket,"door-native-carrier.fixture.json")).json();const json=JSON.stringify(law.door);if(json.includes('#"'))throw Error("raw delimiter");
const nativeTest=String.raw`

#[test]
fn native_json_preserves_an_authored_opaque_door_without_window_coercion() {
    use semio_framework_pack_json::{from_json_str, parse, JsonMemberPolicy};
    use semio_framework_value::{DslValue, FromValue};
    let door: DslValue = from_json_str(r#"${json}"#, JsonMemberPolicy::Reject).expect("authored door fixture");
    let mut model = examples::bestest_650::model();
    let original_windows = model.fenestrations.clone();
    model.doors.push(FromValue::from_value(door).expect("typed Door"));
    assert!(model.door_refusals().is_empty(), "the authored door has a valid host and construction");
    assert_eq!(model.fenestrations, original_windows);
    let source = EnergyModelSnapshot::from_model(&model).expect("authored snapshot");
    let bytes = native(&source);
    let document = parse(std::str::from_utf8(&bytes).unwrap(), JsonMemberPolicy::Reject).unwrap();
    let body = document.get("model").unwrap();
    let doors = body.get("doors").unwrap().as_array().unwrap();
    assert_eq!(doors.len(), 1);
    let windows = body.get("fenestrations").unwrap().as_array().unwrap();
    assert_eq!(windows.iter().map(|row| row.get("id").and_then(|value| value.as_u64()).unwrap()).collect::<Vec<_>>(), vec![50, 51]);
    let row = &doors[0];
    assert_eq!(row.get("id").and_then(|v| v.as_u64()), Some(500));
    assert_eq!(row.get("name").and_then(|v| v.as_str()), Some("East service door"));
    assert_eq!(row.get("surface_id").and_then(|v| v.as_u64()), Some(41));
    assert_eq!(row.get("construction_id").and_then(|v| v.as_u64()), Some(30));
    for (field, expected) in [("area_m2", 2.0), ("height_m", 2.0), ("sill_height_m", 0.0)] { assert_eq!(row.get(field).and_then(|v| v.as_f64()), Some(expected)); }
    let vertices = row.get("vertices_m").and_then(|v| v.as_array()).unwrap();
    for (index, expected) in [[8.0,1.0,0.0],[8.0,2.0,0.0],[8.0,2.0,2.0],[8.0,1.0,2.0]].iter().enumerate() {
        let point = vertices[index].as_array().unwrap();
        assert_eq!(point.iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>(), expected.to_vec());
    }
    assert_eq!(vertices.len(), 4);
    let restored = json::deserialize_bytes(&bytes).expect("native JSON import");
    assert_eq!(native(&restored), bytes, "JSON round trip keeps the distinct authored door and all other model fields");
    let mut isolated = model.clone(); isolated.mechanical_ventilations.clear();
    let (_, notices) = crate::export::epjson::encode_model_with_diagnostics(&isolated);
    assert!(notices.iter().any(|notice| notice.code.as_str() == "epjson.door-unsupported"));
    let snapshot = EnergyModelSnapshot::from_model(&isolated).unwrap();
    assert!(crate::export::epjson::serialize_bytes(&snapshot).is_err());
    assert!(crate::export::idf::serialize(&snapshot).is_err());
}
`;
sources.set(test,await source(sources,test)+nativeTest);
let encoded=await source(sources,encoder),marker="    for ventilation in &model.mechanical_ventilations {";if(encoded.split(marker).length!==2)throw Error("encoder marker");encoded=encoded.replace(marker,`    for door in &model.doors {\n        diagnostics.push(notice("epjson.door-unsupported", "Door", &door.id.0.to_string(), "is not supported by this EnergyPlus export; save as native JSON", "wird von diesem EnergyPlus-Export nicht unterstützt; als natives JSON speichern"));\n    }\n`+marker);sources.set(encoder,encoded);
let manifestText=await source(sources,manifest);if(manifestText.includes("semio-framework-pack-json"))throw Error("dependency already present; rebase");sources.set(manifest,manifestText.replace("[dev-dependencies]\n","[dev-dependencies]\nsemio-framework-pack-json = { workspace = true }\n"));
let lockText=await source(sources,lock),entry=lockText.match(/\[\[package\]\]\nname = "semio-s-artifact-energy-model-io"\n[\s\S]*?\n\]/u)?.[0];if(!entry||entry.includes(' "semio-framework-pack-json",'))throw Error("lock entry changed");let replacement=entry.replace(' "semio-framework-pack",\n',' "semio-framework-pack",\n "semio-framework-pack-json",\n');if(replacement===entry)throw Error("lock anchor");sources.set(lock,lockText.replace(entry,replacement));
for(const filename of ["door-sqlite-e4ee.patch","door-sqlite-count.patch"]) for(const change of parsePatch(await Bun.file(resolve(ticket,filename)).text())) { const name=change.newFileName?.replace(/^b\//u,"");if(!name||change.oldFileName?.replace(/^a\//u,"")!==name)throw Error("expected existing source");const next=applyPatch(await source(sources,name),change,{fuzzFactor:0});if(next===false)throw Error(`stale ${filename}: ${name}`);sources.set(name,next); }
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],patches=[];
for(const [path,after] of sources){const before=readFileSync(sourcePath(path),"utf8");let diff=createTwoFilesPatch(`a/${path}`,`b/${path}`,before,after,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");if(applyPatch(before,diff,{fuzzFactor:0})!==after)throw Error(`patch mismatch ${path}`);rows.push({path,pre:hash(before),post:hash(after)});patches.push(diff);}
const patch=patches.join(""),out=resolve(ticket,"🗑️generated/door-sqlite-carrier"),doorSource="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model/🚪️door/🦀️.rs";const inputs=[doorSource,base+"/📚️examples/🦀️.rs",base+"/📚️examples/🏛️bestest-650/🦀️.rs",base+"/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json","✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🏛️bestest/🦀️.rs"].map(path=>({path,sha256:hash(readFileSync(sourcePath(path),"utf8"))}));mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"door-carrier",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs},null,2)+"\n");const stage=readPatchStageV1(checkout,out,readLandPolicyV1());stage.verify();stage.verifyInputs(checkout);console.log(JSON.stringify({patch:hash(patch),files:rows.length,inputs:inputs.length}));
