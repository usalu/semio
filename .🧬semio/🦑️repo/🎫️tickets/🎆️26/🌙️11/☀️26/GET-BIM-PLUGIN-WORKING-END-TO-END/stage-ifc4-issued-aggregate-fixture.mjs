import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-issued-ifc4-nested-aggregate-fixture-delta";
const old="4e35eb1a4477e7b31f25c37575abb338f57d87933f63eee35a026341427a11e8",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"hosted-stdio-ifc4-native-text-link-fixture-1101-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="            let expected: Vec<u64> = graph.instances.iter().map(|row| row.id).collect();";
const insert=`            #[cfg(not(target_arch = "wasm32"))]
            {
                use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IssuedIfc4ValuePath, Part21Value};
                use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{Ifc4AggregateReceiver, IfcValue, receive_part21_fixed_leaf};
                use semio_framework_value::retirement::controlled::ControlledRetirement;
                let one = RetainedCloneGrant { maximum_items: 1, ..CLOSE_GRANT };
                let (row, entity, argument, expected) = graph.instances.iter().enumerate().find_map(|(ri, row)| {
                    row.entities.iter().enumerate().find_map(|(ei, (_, args))| {
                        args.iter().enumerate().find_map(|(ai, value)| {
                            let Part21Value::List(items) = value else { return None; };
                            if items.is_empty() || items.len() > 64 { return None; }
                            let expected: Option<Vec<IfcValue>> = items.iter().map(|value| match value {
                                Part21Value::Unset => Some(IfcValue::Unset),
                                Part21Value::Derived => Some(IfcValue::Derived),
                                Part21Value::Int(value) => Some(IfcValue::Integer(*value)),
                                Part21Value::Ref(value) => Some(IfcValue::Reference(*value)),
                                _ => None,
                            }).collect();
                            expected.map(|expected| (ri, ei, ai, expected))
                        })
                    })
                }).expect("issued graph contains a supported nonempty aggregate");
                let mut path = caller.turn(one, |cx| Ok(IssuedIfc4ValuePath::new(&document, source, operation.canonical_base_revision, row, entity, argument, cx))).unwrap().unwrap();
                let mut aggregate = caller.turn(one, |cx| Ok(Ifc4AggregateReceiver::new(expected.len(), cx))).unwrap().unwrap();
                assert!(path.is_some() && aggregate.is_some());
                for _ in 0..8 { if caller.turn(one, |cx| Ok(aggregate.as_mut().unwrap().reserve(cx))).unwrap().unwrap() { break; } }
                assert!(caller.turn(one, |cx| Ok(path.as_ref().unwrap().loan(&document, other, cx).map(|value| value.is_some()))).unwrap().is_err());
                for index in 0..expected.len() {
                    assert!(caller.turn(one, |cx| Ok(path.as_mut().unwrap().descend(&document, source, index, cx))).unwrap().unwrap());
                    let mut child = None;
                    assert!(caller.turn(one, |cx| {
                        let value = path.as_ref().unwrap().loan(&document, source, cx).unwrap().expect("paid child loan");
                        Ok(receive_part21_fixed_leaf(value, &mut child, cx))
                    }).unwrap().unwrap());
                    assert!(caller.turn(one, |cx| Ok(aggregate.as_mut().unwrap().push(&mut child, cx))).unwrap().unwrap());
                    assert!(caller.turn(one, |cx| Ok(path.as_mut().unwrap().ascend(&document, source, cx))).unwrap().unwrap());
                }
                let actual = caller.turn(one, |cx| Ok(aggregate.as_mut().unwrap().take(cx))).unwrap().unwrap().expect("complete IFC4 aggregate");
                assert_eq!(actual, IfcValue::Aggregate(expected));
                let mut actual = ControlledRetirement::retain(actual);
                while !actual.terminal_is_empty() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| {
                        let demand = actual.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                        semio_framework_job::close_original_effect_step(cx, demand, |effect| actual.step(effect.grant().maximum_copy_bytes, effect))
                    }).unwrap();
                }
                while aggregate.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(Ifc4AggregateReceiver::close_slot(&mut aggregate, cx))).unwrap().unwrap(); }
                while path.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4ValuePath::close_slot(&mut path, &document, source, cx))).unwrap().unwrap(); }
            }
`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
