import {readFileSync, writeFileSync, mkdirSync} from "node:fs";
import {resolve, relative} from "node:path";
import {createHash} from "node:crypto";
import {parsePatch, applyPatch, createTwoFilesPatch} from "diff";

const root=process.cwd(), ticket=import.meta.dir, source=readFileSync(resolve(ticket,"ventilation-isolated-draft.patch"),"utf8"), sections=parsePatch(source);
const overlay=new Map<string,string>(), leaf=new Map<string,string>();
for(const section of sections) {
  const file=section.newFileName!.replace(/^b\//,"");
  if(file.endsWith("Cargo.toml") || file.includes("🧪️tests/💨️ventilation")) continue;
  const isNew=section.oldFileName==="/dev/null", original=isNew ? "" : readFileSync(resolve(root,file),"utf8");
  const updated=applyPatch(original,section,{fuzzFactor:0});
  if(updated===false) throw Error(`Preimage mismatch: ${file}`);
  (isNew ? leaf : overlay).set(file,updated);
}
if(leaf.size!==2) throw Error(`Expected two ventilation modules: ${leaf.size}`);
for(const [file,text] of [...overlay]) {
  const name=file.includes("📤️export") ? "ventilation" : "ventilation_decoder";
  const marker=`#[path = "💨️ventilation/🦀️.rs"]\nmod ${name};`;
  if(!text.includes(marker)) continue;
  const entry=[...leaf].find(([p])=>p.includes(file.includes("📤️export") ? "📤️export" : "📥️import"));
  if(!entry) throw Error("Missing leaf");
  const body=entry[1].replace(/^\/\/!.*\n\n/u,"");
  overlay.set(file,text.replace(marker,`mod ${name} {\n${body}}`));
}
const testPath="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️round-trip/🦀️.rs";
const test=String.raw`

#[test]
fn mechanical_ventilation_bestest_authored_roundtrip_and_refusal() {
    for model in [examples::bestest_650::model(), examples::bestest_950::model()] {
        let (document, notices) = crate::export::epjson::encode_model_with_diagnostics(&model);
        assert!(!notices.iter().any(|notice| notice.code.as_str() == "epjson.mechanical-ventilation-unsupported"));
        let imported = crate::import::epjson::decode_model(&document).expect("epJSON").model;
        let before = &model.mechanical_ventilations[0];
        let after = &imported.mechanical_ventilations[0];
        assert_eq!((before.id.0, before.zone_id.0, before.schedule_id.0), (64, 1, 7));
        assert_eq!((before.design_flow_m3_s, before.fan_delta_pressure_pa, before.fan_total_efficiency), (0.4731, 0.0, 1.0));
        assert_eq!(model.schedules.daily.iter().find(|s| s.id == before.schedule_id).unwrap().hourly_values, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!((after.id, after.zone_id, after.schedule_id), (before.id, before.zone_id, before.schedule_id));
        assert_eq!((after.design_flow_m3_s, after.fan_delta_pressure_pa, after.fan_total_efficiency), (before.design_flow_m3_s, before.fan_delta_pressure_pa, before.fan_total_efficiency));
        assert_eq!(imported.schedules.daily.iter().find(|s| s.id == after.schedule_id).unwrap().hourly_values, model.schedules.daily.iter().find(|s| s.id == before.schedule_id).unwrap().hourly_values);
        assert_eq!(imported.schedules.daily.iter().find(|s| s.id == after.schedule_id), model.schedules.daily.iter().find(|s| s.id == before.schedule_id));
        let records = crate::export::idf::epjson_to_records(&document, crate::export::idf::DICTIONARY).expect("IDF records");
        let text = crate::export::idf::write_records(&records).expect("IDF text");
        let idf = crate::import::idf::import_bytes(text.as_bytes()).expect("IDF import").model;
        assert!(crate::import::idf::import_bytes(text.replace("ZoneVentilation:DesignFlowRate", "ZoneVentilation:WindandStackOpenArea").as_bytes()).is_err());
        for (index, bad) in [(2, "Schedule 999"), (8, "Balanced"), (10, "0"), (19, "2"), (26, "Indoor")] {
            let mut altered = records.clone();
            let vent = altered.iter_mut().find(|r| r.kind == "ZoneVentilation:DesignFlowRate").unwrap();
            vent.fields[index] = bad.into();
            let invalid = crate::export::idf::write_records(&altered).unwrap();
            assert!(crate::import::idf::import_bytes(invalid.as_bytes()).is_err(), "field {index}");
        }
        let mut repeated = records.clone();
        let mut second = repeated.iter().find(|r| r.kind == "ZoneVentilation:DesignFlowRate").unwrap().clone();
        second.fields[0] = second.fields[0].to_ascii_lowercase();
        repeated.push(second);
        assert!(crate::import::idf::import_bytes(crate::export::idf::write_records(&repeated).unwrap().as_bytes()).is_err());
        let after = &idf.mechanical_ventilations[0];
        assert_eq!((after.id, after.zone_id, after.schedule_id), (before.id, before.zone_id, before.schedule_id));
        assert_eq!((after.design_flow_m3_s, after.fan_delta_pressure_pa, after.fan_total_efficiency), (before.design_flow_m3_s, before.fan_delta_pressure_pa, before.fan_total_efficiency));
        assert_eq!(idf.schedules.daily.iter().find(|s| s.id == after.schedule_id).unwrap().hourly_values, model.schedules.daily.iter().find(|s| s.id == before.schedule_id).unwrap().hourly_values);
        assert_eq!(idf.schedules.daily.iter().find(|s| s.id == after.schedule_id), model.schedules.daily.iter().find(|s| s.id == before.schedule_id));
        let mut fan_model = model.clone();
        fan_model.mechanical_ventilations[0].fan_delta_pressure_pa = 300.0;
        fan_model.mechanical_ventilations[0].fan_total_efficiency = 0.6;
        let (fan_doc, _) = crate::export::epjson::encode_model_with_diagnostics(&fan_model);
        let fan_result = crate::import::epjson::decode_model(&fan_doc).expect("fan").model;
        assert_eq!((fan_result.mechanical_ventilations[0].fan_delta_pressure_pa, fan_result.mechanical_ventilations[0].fan_total_efficiency), (300.0, 0.6));
        let fan_records = crate::export::idf::epjson_to_records(&fan_doc, crate::export::idf::DICTIONARY).expect("fan IDF records");
        let fan_idf = crate::import::idf::import_bytes(crate::export::idf::write_records(&fan_records).unwrap().as_bytes()).expect("fan IDF import").model;
        assert_eq!((fan_idf.mechanical_ventilations[0].fan_delta_pressure_pa, fan_idf.mechanical_ventilations[0].fan_total_efficiency), (300.0, 0.6));
        for (field, invalid) in [("ventilation_type", "Balanced"), ("density_basis", "Indoor"), ("design_flow_rate_calculation_method", "Flow/Area")] {
            let mut changed = document.clone();
            changed.as_object_mut().unwrap().get_mut("ZoneVentilation:DesignFlowRate").unwrap().as_object_mut().unwrap().get_mut("MechanicalVentilation 64").unwrap().as_object_mut().unwrap().insert(field, invalid.into());
            assert!(crate::import::epjson::decode_model(&changed).is_err(), "epJSON {field}");
        }
        {
            let mut changed = document.clone();
            changed.as_object_mut().unwrap().get_mut("ZoneVentilation:DesignFlowRate").unwrap().as_object_mut().unwrap().get_mut("MechanicalVentilation 64").unwrap().as_object_mut().unwrap().insert("delta_temperature", 2.0.into());
            assert!(crate::import::epjson::decode_model(&changed).is_err(), "epJSON cutoff");
        }
        for (kind, original, duplicate_name) in [("ZoneVentilation:DesignFlowRate", "MechanicalVentilation 64", "mechanicalventilation 64"), ("Schedule:Compact", "Schedule 7", "SCHEDULE 7")] {
            let mut changed = document.clone();
            let group = changed.as_object_mut().unwrap().get_mut(kind).unwrap().as_object_mut().unwrap();
            let duplicate = group.get(original).unwrap().clone();
            group.insert(duplicate_name, duplicate);
            assert!(crate::import::epjson::decode_model(&changed).is_err(), "epJSON duplicate {kind}");
        }
        {
            let mut changed = document.clone();
            let root = changed.as_object_mut().unwrap();
            let unsupported = root.get("ZoneVentilation:DesignFlowRate").unwrap().clone();
            root.insert("ZoneVentilation:WindandStackOpenArea", unsupported);
            assert!(crate::import::epjson::decode_model(&changed).is_err(), "epJSON unsupported ventilation");
        }
        let mut duplicate = model.clone();
        duplicate.mechanical_ventilations.push(before.clone());
        let (refused, diagnostics) = crate::export::epjson::encode_model_with_diagnostics(&duplicate);
        assert!(diagnostics.iter().any(|n| n.code.as_str() == "epjson.mechanical-ventilation-unsupported"));
        assert!(refused.as_object().unwrap().get("ZoneVentilation:DesignFlowRate").is_none());
        let invalid = EnergyModelSnapshot::from_model(&duplicate).unwrap();
        assert!(crate::export::epjson::serialize_bytes_noticed(&invalid).is_err());
        assert!(crate::export::idf::serialize(&invalid).is_err());
    }
}
`;
let originalTest=readFileSync(resolve(root,testPath),"utf8");
const macro=/macro_rules! bim_export \{[\s\S]*?\n\}\n\n/u;
if(macro.test(originalTest)) {
  originalTest=originalTest.replace(macro,"");
  originalTest=originalTest.replace(/bim_export!\("([^"]+)"\)/gu,(_all,path)=>`include_str!("../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️energy/${path}")`);
}
if(originalTest.includes("bim_export!")) throw Error("Unexpanded BIM fixture");
overlay.set(testPath,originalTest+test);
const refusalPath="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧫️fixtures/night-ventilation-refusal.json";
let refusal=readFileSync(resolve(root,refusalPath),"utf8");
for(const name of ["650","950"]) {const before=`{ "case": "${name}", "refuse": true }`;if(!refusal.includes(before))throw Error(`Missing refusal row ${name}`);refusal=refusal.replace(before,`{ "case": "${name}", "refuse": false }`)}
overlay.set(refusalPath,refusal);
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"), files:any[]=[], patches:string[]=[];
for(const [path,after] of overlay){const before=readFileSync(resolve(root,path),"utf8");files.push({path,pre:sha(before),post:sha(after)}); patches.push(createTwoFilesPatch(`a/${path}`,`b/${path}`,before,after,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"));}
const output=resolve(ticket,"🗑️generated/ventilation-io"), patch=patches.join(""); mkdirSync(output,{recursive:true}); writeFileSync(resolve(output,"changes.patch"),patch); writeFileSync(resolve(output,"patch-stage.json"),JSON.stringify({version:1,lane:"ventilation-io",patch:"changes.patch",patchSha256:sha(patch),files,inputs:[]},null,2)+"\n");
console.log(JSON.stringify({files:files.length,stage:relative(root,output)}));
