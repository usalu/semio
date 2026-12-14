import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-native-text-link-fixture-1101-delta";
const old="83f3ab9747bf832cfa024f8a41ce2a465412a123519a55288401dca4bc7ca3df",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-stdio-ifc4-issued-text-after-zone-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="            let expected: Vec<u64> = graph.instances.iter().map(|row| row.id).collect();";
const insert=`            #[cfg(not(target_arch = \"wasm32\"))]\n            {
                use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::{IssuedIfc4TextLink, IssuedIfc4OwnedText};
                use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::IssuedIfc4TextKind;
                use semio_framework_value::retirement::controlled::ControlledRetirement;
                let one = RetainedCloneGrant { maximum_items: 1, ..CLOSE_GRANT };
                let expected_name = graph.instances.first().unwrap().entities.first().unwrap().0.as_str();
                let mut link = caller.turn(one, |cx| Ok(IssuedIfc4TextLink::new(&document, source, operation.canonical_base_revision, 0, 0, 0, IssuedIfc4TextKind::EntityName, cx))).unwrap().unwrap();
                assert!(link.is_some());
                let mut twin_writer = StagedExport::new_issued(Schema::Ifc4, source).unwrap();
                let twin = (0..128).find_map(|_| twin_writer.step_document_from_levels_issued(source, |_| None)).expect("second graph completes").unwrap();
                assert!(caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&twin, source, cx))).unwrap().is_err());
                assert!(caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, other, cx))).unwrap().is_err());
                let mut value = None;
                for _ in 0..1024 {
                    if let Some(result) = caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, source, cx))).unwrap().unwrap() { value = Some(result); break; }
                }
                let IssuedIfc4OwnedText::Name(value) = value.expect("complete owned IFC4 name") else { panic!("unexpected IFC4 field"); };
                assert_eq!(value, expected_name);
                let mut value = ControlledRetirement::retain(value);
                while !value.terminal_is_empty() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| {
                        let demand = value.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                        semio_framework_job::close_original_effect_step(cx, demand, |effect| value.step(effect.grant().maximum_copy_bytes, effect))
                    }).unwrap();
                }
                while link.is_some() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4TextLink::close_slot(&mut link, &document, source, cx))).unwrap().unwrap();
                }
            }
`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
