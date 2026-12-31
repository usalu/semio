import { strict as assert } from "node:assert";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import Ajv from "ajv";
import { SaxesParser } from "saxes";
import Parser from "web-tree-sitter";
import { applyPatch, createTwoFilesPatch, parsePatch } from "diff";
import { readFile } from "node:fs/promises";
import { resolve, dirname, relative } from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const gb=root+"🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/";
const paths=[gb+"🦀️.rs",gb+"🧪️tests/🔬️unit/🦀️.rs",root+"✏️editor/📄️natural-file/🦀️.rs",root+"✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/🦀️.rs",root+"✏️editor/🧪️tests/🔬️unit/🦀️.rs",root+"✏️editor/🧪️tests/🚪️natural-file-law/🦀️.rs"];
const old=await Promise.all(paths.map(p=>Bun.file(p).text()));const next=[...old];
for(const patch of parsePatch(await Bun.file(new URL("./gbxml-sliding-door.patch",import.meta.url)).text())){const name=patch.newFileName?.slice(2);const i=paths.indexOf(name!);assert.ok(i>=0);const applied=applyPatch(next[i],patch,{fuzzFactor:0});assert.notEqual(applied,false);next[i]=applied as string;}
function once(i:number,a:string,b:string){assert.equal(next[i].split(a).length,2,"anchor "+i+" "+a.slice(0,100));next[i]=next[i].replace(a,b)}
once(0,"const ZONE_BASE: u32 = 1;","/// 🚪️ Typed notice identifying unsupported gbXML door openings.\npub const UNSUPPORTED_DOORS_CODE: &str = \"gbxml.opening.doors-unsupported\";\n\nconst ZONE_BASE: u32 = 1;");
once(0,"    let mut surfaces: Vec<RawSurface> = Vec::new();\n    for element in campus.children_named(\"Surface\") {","    let mut surfaces: Vec<RawSurface> = Vec::new();\n    let mut unsupported_doors = 0usize;\n    for element in campus.children_named(\"Surface\") {\n        unsupported_doors = unsupported_doors.saturating_add(element.children_named(\"Opening\").filter(|opening| matches!(opening.attr(\"openingType\"), Some(\"SlidingDoor\" | \"NonSlidingDoor\"))).count());");
once(0,"\n    for index in 0..surfaces.len() {","\n    if unsupported_doors != 0 {\n        context.notices.push(Notice::new(UNSUPPORTED_DOORS_CODE, &[(\"kind\", \"gbXML\".to_string()), (\"name\", campus_name.clone()), (\"count\", unsupported_doors.to_string())], format!(\"{unsupported_doors} door openings are not imported\"), format!(\"{unsupported_doors} Türöffnungen werden nicht importiert\")));\n    }\n\n    for index in 0..surfaces.len() {");
const modelEntry = '/// 📦️ The gbXML snapshot and every element skipped or approximated.';
once(0, modelEntry, `/// 🚫️ Refusal from opening a gbXML source when unsupported doors cannot be reported.
#[derive(Debug)]
pub enum StrictGbxmlImportError {
    UnsupportedDoors,
    Invalid(GbxmlImportError),
}

/// 🚫️ Checks for unsupported doors before constructing the retained snapshot.
pub fn deserialize_bytes_without_doors(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, StrictGbxmlImportError> {
    let (model, notices) = model_from_bytes(bytes).map_err(StrictGbxmlImportError::Invalid)?;
    if notices.iter().any(|notice| notice.code.as_str() == UNSUPPORTED_DOORS_CODE) {
        return Err(StrictGbxmlImportError::UnsupportedDoors);
    }
    let value = EnergyModelSnapshot::from_model(&model)
        .map_err(|error| StrictGbxmlImportError::Invalid(GbxmlImportError::invalid(format!("gbXML: {error}"))))?;
    Ok(Noticed { value, notices })
}

${modelEntry}`.replace(/\\/gu, ""));
once(2,'pub const REPORT_CODE: &str = "energy.import.report";','pub const REPORT_CODE: &str = "energy.import.report";\n/// 🚪️ A loss report with an independently carried unsupported door count.\npub const REPORT_DOORS_CODE: &str = "energy.import.report-doors";\n/// 🚫️ The strict synchronous import cannot retain unsupported doors.\npub const UNSUPPORTED_DOORS_REFUSAL_CODE: &str = "energy.import.unsupported-doors";');
once(2,'            (REPORT_CODE, LocalizedLabel::native("Opened with {count} skipped or approximated entries: {objects}", "Geöffnet mit {count} übersprungenen oder angenäherten Einträgen: {objects}")),','            (REPORT_CODE, LocalizedLabel::native("Opened with {count} skipped or approximated entries: {objects}", "Geöffnet mit {count} übersprungenen oder angenäherten Einträgen: {objects}")),\n            (REPORT_DOORS_CODE, LocalizedLabel::native("Opened without {doors} unsupported door openings; {count} import notes: {objects}", "Geöffnet ohne {doors} nicht unterstützte Türöffnungen; {count} Importhinweise: {objects}")),\n            (UNSUPPORTED_DOORS_REFUSAL_CODE, LocalizedLabel::native("Nothing was imported: this file contains unsupported door openings.", "Nichts wurde importiert: Diese Datei enthält nicht unterstützte Türöffnungen.")),');
once(2,'    decode_with_notice(bytes).map_err(|(error, _)| error)', String.raw`    if semio_s_artifact_energy_model_import::gbxml::is_utf16_xml_document(bytes) || std::str::from_utf8(bytes).is_ok_and(|text| text.trim_start_matches('\u{feff}').trim_start().starts_with('<')) {
        use semio_s_artifact_energy_model_import::gbxml::{deserialize_bytes_without_doors, GbxmlImportError, StrictGbxmlImportError};
        let imported = deserialize_bytes_without_doors(bytes).map_err(|error| match error {
            StrictGbxmlImportError::UnsupportedDoors => refused(UNSUPPORTED_DOORS_REFUSAL_CODE),
            StrictGbxmlImportError::Invalid(GbxmlImportError::NotGbxml) => refused(NOT_GBXML_CODE),
            StrictGbxmlImportError::Invalid(error) => refused(error),
        })?;
        let notice = report_notice(&imported.notices);
        return Ok((imported.value, notice));
    }
    decode_with_notice(bytes).map_err(|(error, _)| error)`);
once(2,'    (!notices.is_empty()).then(|| NaturalFileNotice::new(REPORT_CODE, Severity::Warning).with("count", &notices.len().to_string()).with("objects.en", &summary(notices, false)).with("objects.de", &summary(notices, true)))','    if notices.is_empty() { return None }\n    let doors = notices.iter().find(|notice| notice.code.as_str() == semio_s_artifact_energy_model_import::gbxml::UNSUPPORTED_DOORS_CODE);\n    let code = if doors.is_some() { REPORT_DOORS_CODE } else { REPORT_CODE };\n    let mut result = NaturalFileNotice::new(code, Severity::Warning);\n    if let Some(doors) = doors {\n        let count = doors.params.0.iter().find(|(name, _)| name == "count").map(|(_, value)| value.as_str()).unwrap_or("?");\n        result = result.with("doors", count);\n    }\n    Some(result.with("count", &notices.len().to_string()).with("objects.en", &summary(notices, false)).with("objects.de", &summary(notices, true)))');
const test=`
#[test]
fn door_loss_is_counted_beyond_truncated_names_and_direct_import_refuses() {
    use crate::natural_file::{fault_notices, report_notice, stream, REPORT_DOORS_CODE};
    let mut notes: Vec<_> = (0..9).map(|i| export::report::notice("test.prior", "Surface", &"界".repeat(120), format!("earlier {i}"), format!("früher {i}"))).collect();
    notes.push(semio_framework_diagnostic::notice::Notice::new(semio_s_artifact_energy_model_import::gbxml::UNSUPPORTED_DOORS_CODE, &[("kind", "gbXML".to_string()), ("name", "site".to_string()), ("count", "2".to_string())], "doors omitted", "Türen ausgelassen"));
    let notice = report_notice(&notes).unwrap();
    assert_eq!(notice.code, REPORT_DOORS_CODE);
    assert_eq!(notice.severity, semio_framework::Severity::Warning);
    assert_eq!(notice.params.iter().find(|(name, _)| name == "doors").map(|(_, value)| value.as_str()), Some("2"));
    assert!(notice.params.iter().all(|(_, value)| value.len() <= 256 && value.is_char_boundary(value.len())));\n    assert!(!notice.params.iter().find(|(name, _)| name == "objects.en").unwrap().1.contains("doors omitted"));
    for code in [REPORT_DOORS_CODE, crate::natural_file::UNSUPPORTED_DOORS_REFUSAL_CODE] {\n        let (_, label) = fault_notices().iter().find(|(known, _)| *known == code).unwrap();\n        assert!(!label.has_blank_cell());\n    }
    let text = include_str!("../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml");
    assert!(matches!(semio_s_artifact_energy_model_import::gbxml::deserialize_bytes_without_doors(text.as_bytes()), Err(semio_s_artifact_energy_model_import::gbxml::StrictGbxmlImportError::UnsupportedDoors)));\n    assert!(decode(text.as_bytes()).err().unwrap().to_string().contains(crate::natural_file::UNSUPPORTED_DOORS_REFUSAL_CODE));
    let mut decoder = stream();
    for chunk in text.as_bytes().chunks(127) { decoder.push(chunk).unwrap(); }
    assert!(decoder.finish().unwrap().is_some());
    let notice = decoder.take_notice().unwrap();
    assert_eq!(notice.code, REPORT_DOORS_CODE);
    assert_eq!(notice.params.iter().find(|(name, _)| name == "doors").map(|(_, value)| value.as_str()), Some("1"));
    let start = text.find("<Opening id=\\"op-d\\"").unwrap();\n    let end = start + text[start..].find("</Opening>").unwrap() + "</Opening>".len();\n    let window = [&text[..start], &text[end..]].concat();
    assert!(decode(window.as_bytes()).is_ok());
    let sliding = text.replacen("openingType=\\"FixedWindow\\"", "openingType=\\"SlidingDoor\\"", 1);
    let mut decoder = stream(); decoder.push(sliding.as_bytes()).unwrap();
    assert!(decoder.finish().unwrap().is_some());
    let notice = decoder.take_notice().unwrap();
    assert_eq!(notice.params.iter().find(|(name, _)| name == "doors").map(|(_, value)| value.as_str()), Some("2"));
}
`;next[3]+=test;
for(const i of [4,5])once(i,'    <EnergyModelEditor as ArtifactEditor>::decode_natural_file(gbxml.as_bytes()).expect("a gbXML file opens");','    assert!(<EnergyModelEditor as ArtifactEditor>::decode_natural_file(gbxml.as_bytes()).is_err());\n    let start = gbxml.find("<Opening id=\\"op-d\\"").unwrap();\n    let end = start + gbxml[start..].find("</Opening>").unwrap() + "</Opening>".len();\n    let windows = [&gbxml[..start], &gbxml[end..]].concat();\n    <EnergyModelEditor as ArtifactEditor>::decode_natural_file(windows.as_bytes()).expect("gbXML without doors opens");');
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));for(let i=0;i<paths.length;i++){const tree=parser.parse(next[i]);assert.ok(!tree.rootNode.hasError(),paths[i]);}
const fixture=await Bun.file(new URL("./gbxml-door-disposition.json",import.meta.url)).json();const schema=await Bun.file(new URL("./gbxml-door-disposition.schema.json",import.meta.url)).json();const valid=new Ajv({allErrors:true}).compile(schema);assert.ok(valid(fixture),JSON.stringify(valid.errors));
for(const c of fixture.cases){const xml="<gbXML><Campus><Surface>"+c.types.map((t:string,i:number)=>'<Opening id="'+i+'" openingType="'+t+'"/>').join("")+"</Surface></Campus></gbXML>";const kinds:string[]=[];const p=new SaxesParser();p.on("opentag",tag=>{if(tag.name==="Opening")kinds.push(String(tag.attributes.openingType));});p.write(xml).close();const n=kinds.filter(t=>t==="SlidingDoor"||t==="NonSlidingDoor").length;assert.equal(n,c.doors);assert.equal(kinds.filter(t=>t==="FixedWindow").length,c.windows);assert.equal(n?"refuse":"accept",c.direct);assert.equal(n?"warning":"accept",c.controlled);if(c.priorNotes>8)assert.ok(Buffer.byteLength(c.unicodeName)>256);}
const existing=await Bun.file(gb+"🧪️tests/🧫️fixtures/imperial-two-rooms.xml").text();const readKinds=(xml:string)=>{const out:string[]=[];const parser=new SaxesParser();parser.on("opentag",tag=>{if(tag.name==="Opening")out.push(String(tag.attributes.openingType));});parser.write(xml).close();return out};assert.deepEqual(readKinds(existing),["FixedWindow","NonSlidingDoor"]);assert.deepEqual(readKinds(existing.replace('openingType="FixedWindow"','openingType="SlidingDoor"')),["SlidingDoor","NonSlidingDoor"]);assert.deepEqual(readKinds(existing.replace('openingType="NonSlidingDoor"','openingType="FixedWindow"')),["FixedWindow","FixedWindow"]);
once(5,
  '    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("unprefixed");',
  '    let xml = xml.replace("openingType=\\"NonSlidingDoor\\"", "openingType=\\"FixedWindow\\"");\n    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("unprefixed");');
once(5,
  '        .replace("Two rooms", "Räum 🌿");',
  '        .replace("openingType=\\"NonSlidingDoor\\"", "openingType=\\"FixedWindow\\"").replace("Two rooms", "Räum 🌿");');
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");let patch="";const files=[];for(let i=0;i<paths.length;i++){const p=paths[i],a=old[i],b=next[i];const d=createTwoFilesPatch("a/"+p,"b/"+p,a,b,"","",{context:3}).replace(/^={3,}\n/u,`diff --git a/${p} b/${p}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(a,d,{fuzzFactor:0}),b);patch+=d;files.push({path:p,pre:hash(a),post:hash(b)});}
const ticket=import.meta.dir;await writeFile(join(ticket,"gbxml-door-disposition.patch"),patch);const dir=join(ticket,"🗑️generated","gbxml-door-disposition");await mkdir(dir,{recursive:true});await writeFile(join(dir,"candidate.patch"),patch);await writeFile(join(dir,"patch-stage.json"),JSON.stringify({version:1,lane:"gbxml",patch:"candidate.patch",patchSha256:hash(patch),files},null,2)+"\n");const stage=readPatchStageV1(process.cwd(),dir,readLandPolicyV1());stage.verify();assert.equal(stage.changeset.entries.length,files.length);const overlay=new Map(paths.map((p,i)=>[resolve(p),Buffer.from(process.env.SEMIO_DOOR_PREFLIGHT_BASELINE === "1" ? old[i] : next[i])]));const roots=[{dir:root+"🚪️io/📥️import/",name:"semio-s-artifact-energy-model-import"},{dir:root+"✏️editor/🔀️file-transfer/",name:"semio-s-artifact-energy-model-editor-file-transfer"},{dir:root+"✏️editor/",name:"semio-s-artifact-energy-model-editor"}];const counts=[];for(const unit of roots){const manifestPath=resolve(unit.dir+"📦️packages/🦀️rust/Cargo.toml"),manifest=Bun.TOML.parse(await Bun.file(manifestPath).text()) as any;assert.equal(manifest.package.name,unit.name);for(const target of ["library","unit-test",...(unit.name==="semio-s-artifact-energy-model-editor"?["natural_file_law"]:[])]){const isTest=target!=="library";const path=target==="natural_file_law"?manifest.test.find((x:any)=>x.name===target).path:manifest.lib.path;const features=new Set<string>();const pending=manifest.features?.default?["default"]:[];while(pending.length){const f=pending.pop()!;if(features.has(f)||!(f in (manifest.features??{})))continue;features.add(f);pending.push(...manifest.features[f].filter((x:string)=>!x.includes("/")&&!x.includes(":")))}const cfg=[...(isTest?["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","proc_macro","test","debug_assertions"]:["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_vendor=unknown","target_pointer_width=32"]),"target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(s=>"target_has_atomic="+s),...[...features].map(f=>"feature="+f)];const dir=dirname(manifestPath);try{const inputs=await readRustSourceClosureV1([resolve(dir,path)],process.cwd(),cfg,async path=>overlay.get(resolve(path))??await readFile(path).catch(e=>{if(e.code==="ENOENT")return null;throw e}),{manifestDirectory:dir,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);const c=rustSourceCountsV1(inputs);const max=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,manifest.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(process.cwd(),manifestPath).split("\\").join("/"),packageName:unit.name,target:target==="natural_file_law"?target:unit.name.replaceAll("-","_"),kind:isTest?"test":"library"});counts.push({unit:unit.name,target,counts:c,maximum:max,exceeded:c.bytes>max.maxSourceBytes||c.files>max.maxSourceFiles||c.lines>max.maxActiveLines||c.embedded.bytes>rustEmbeddedCeilingV1.bytes||c.embedded.files>rustEmbeddedCeilingV1.files});}catch(error){counts.push({unit:unit.name,target,error:String(error)})}}}console.log(JSON.stringify({parser:"tree-sitter-rust",oracle:"saxes and ajv",cases:fixture.cases.length,files,patchSha256:hash(patch),sourcePreflight:counts}));
