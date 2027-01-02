import {readFileSync, writeFileSync, mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {parsePatch, applyPatch, createTwoFilesPatch} from "diff";

const root=process.cwd(), ticket=import.meta.dir, base=resolve(ticket,"🗑️generated/ventilation-io-current");
const meta=JSON.parse(readFileSync(resolve(base,"patch-stage.json"),"utf8"));
const patch=readFileSync(resolve(base,"changes.patch"),"utf8");
const hash=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
if(hash(patch)!=="6afd332e647c6982f978703e7f4c4f9d0741a5a056bd2b36c328feeabb2ea650" || hash(patch)!==meta.patchSha256)throw Error("base stage changed");
const before=new Map<string,string>(), staged=new Map<string,string>();
for(const section of parsePatch(patch)) {
 const path=section.newFileName!.replace(/^b\//,"");const text=readFileSync(resolve(root,path),"utf8");
 const entry=meta.files.find((x:any)=>x.path===path);if(!entry||hash(text)!==entry.pre)throw Error(`preimage changed: ${path}`);
 const next=applyPatch(text,section,{fuzzFactor:0});if(next===false||hash(next)!==entry.post)throw Error(`base postimage changed: ${path}`);
 before.set(path,text);staged.set(path,next);
}
const ep=[...staged.keys()].find(p=>p.endsWith("📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs"))!;
const idf=[...staged.keys()].find(p=>p.endsWith("📥️import/⚡️idf/🦀️.rs"))!;
const tests=[...staged.keys()].find(p=>p.endsWith("🚪️io/🧪️tests/🔬️round-trip/🦀️.rs"))!;
function replaceOnce(path:string,old:string,next:string){const s=staged.get(path)!;if(s.split(old).length!==2)throw Error(`anchor mismatch ${path}`);staged.set(path,s.replace(old,next));}
replaceOnce(ep,'key.starts_with("energymanagementsystem:") || key.starts_with("airflownetwork:")','(key.starts_with("zoneinfiltration:") && key != "zoneinfiltration:designflowrate") || key.starts_with("energymanagementsystem:") || key.starts_with("airflownetwork:")');
replaceOnce(idf,'has_ventilation && (kind.starts_with("energymanagementsystem:")','has_ventilation && ((kind.starts_with("zoneinfiltration:") && kind != "zoneinfiltration:designflowrate") || kind.starts_with("energymanagementsystem:")');
replaceOnce(ep,'key == "spacelist" }) { return Err(fail()); }','key == "spacelist" }) { return Err("epJSON: unsupported mechanical ventilation or accompanying infiltration; the model was not imported".to_string()); }');
replaceOnce(idf,'IDF: unsupported mechanical ventilation; the model was not imported','IDF: unsupported mechanical ventilation or accompanying infiltration; the model was not imported');
const law=String.raw`        for (kind, raw) in [("ZoneInfiltration:FlowCoefficient", "ZoneInfiltration:FlowCoefficient, Extra Infiltration, Zone, Schedule 7, 0.05, 0.089, 0.67, 0.156, 0.64;"), ("ZoneInfiltration:EffectiveLeakageArea", "ZoneInfiltration:EffectiveLeakageArea, Extra Infiltration, Zone, Schedule 7, 500, 0.000145, 0.000174;")] {
            let mut changed = document.clone(); changed.as_object_mut().unwrap().insert(kind, semio_framework_pack_json::Value::Object(Default::default()));
            assert!(crate::import::epjson::decode_model(&changed).is_err(), "epJSON unsupported infiltration {kind}");
            let mut changed = records.clone(); changed.extend(crate::export::idf::parse_records(raw).unwrap());
            let bytes = crate::export::idf::write_records(&changed).unwrap();
            let Err(error) = crate::import::idf::deserialize_bytes(bytes.as_bytes()) else { panic!("IDF unsupported infiltration {kind}") };
            assert!(matches!(&error, crate::import::idf::IdfImportError::Unrepresentable(_))); assert_eq!(error.code(), "energy.idf.unrepresentable");
            assert!(error.message_en().contains("cannot represent") && error.message_de().contains("nicht darstellen"));
            let mut unrelated = model.clone(); unrelated.mechanical_ventilations.clear();
            let (plain, _) = crate::export::epjson::encode_model_with_diagnostics(&unrelated);
            let mut plain_records = crate::export::idf::epjson_to_records(&plain, crate::export::idf::DICTIONARY).unwrap(); plain_records.extend(crate::export::idf::parse_records(raw).unwrap());
            let imported = crate::import::idf::import_bytes(crate::export::idf::write_records(&plain_records).unwrap().as_bytes()).unwrap();
            assert!(imported.diagnostics.iter().any(|n| n.code.as_str() == "idf.object.unknown-type"), "unrelated IDF behavior {kind}");
        }
`;
replaceOnce(tests,'        let mut repeated = records.clone();',law+'        let mut repeated = records.clone();');
let output="";for(const [path,next] of staged){output+=createTwoFilesPatch(`a/${path}`,`b/${path}`,before.get(path)!,next,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");}
const out=resolve(ticket,"🗑️generated/ventilation-strict-infiltration");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),output);
const files=[...staged].map(([path,next])=>({path,pre:hash(before.get(path)!),post:hash(next)}));
writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"vent-infil",patch:"changes.patch",patchSha256:hash(output),files,inputs:meta.inputs},null,2)+"\n");
console.log(`staged ${files.length} files, ${hash(output)}`);
