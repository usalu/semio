import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-issued-ifc4-entity-row-graph-fixture-delta";
const old="35f2240018d831233f773e5f1d7e54dec30939c779209a3f5e339276d0f15f08",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-issued-ifc4-typed-link-graph-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const start=s.indexOf("fn issued_demo_graph_typed_link_receives_material_density_under_one_item()");const pos=s.indexOf("    }\n    for issuer in [issued, foreign] {",start);if(start<0||pos<0)throw Error("fixture anchor");
const insert=`        {
            use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::{IssuedIfc4TextLink, IssuedIfc4OwnedText};
            use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IssuedIfc4TextKind, IssuedIfc4ValuePath};
            use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{Ifc4EntityReceiver, Ifc4AggregateReceiver, IfcEntity, receive_part21_fixed_leaf};
            let (ordinal, id, expected_name, expected_args) = graph.instances.iter().enumerate().find_map(|(ordinal, row)| {
                let [(name, args)] = row.entities.as_slice() else { return None; };
                if name != "IFCLOCALPLACEMENT" || args.is_empty() || args.len() > 64 { return None; }
                let expected: Option<Vec<IfcValue>> = args.iter().map(|value| match value {
                    Part21Value::Unset => Some(IfcValue::Unset),
                    Part21Value::Derived => Some(IfcValue::Derived),
                    Part21Value::Int(value) => Some(IfcValue::Integer(*value)),
                    Part21Value::Ref(value) => Some(IfcValue::Reference(*value)),
                    _ => None,
                }).collect();
                expected.map(|args| (ordinal, row.id, name.clone(), args))
            }).expect("demo graph contains an issued local placement row");
            let mut name_link = caller.turn(one, |cx| Ok(IssuedIfc4TextLink::new(&document, source, operation.canonical_base_revision, ordinal, 0, 0, IssuedIfc4TextKind::EntityName, cx))).unwrap().unwrap();
            let mut name = None;
            for _ in 0..8192 {
                if let Some(value) = caller.turn(one, |cx| Ok(name_link.as_mut().unwrap().step(&document, source, cx))).unwrap().unwrap() {
                    let IssuedIfc4OwnedText::Name(value) = value else { panic!("unexpected IFC4 row name"); };
                    name = Some(value); break;
                }
            }
            assert!(name.is_some());
            let mut receiver = caller.turn(one, |cx| Ok(Ifc4EntityReceiver::new(id, cx))).unwrap().unwrap();
            assert!(caller.turn(one, |cx| Ok(receiver.as_mut().unwrap().receive_name(&mut name, cx))).unwrap().unwrap());
            let mut arguments = caller.turn(one, |cx| Ok(Ifc4AggregateReceiver::new(expected_args.len(), cx))).unwrap().unwrap();
            for _ in 0..8 { if caller.turn(one, |cx| Ok(arguments.as_mut().unwrap().reserve(cx))).unwrap().unwrap() { break; } }
            for argument in 0..expected_args.len() {
                let mut path = caller.turn(one, |cx| Ok(IssuedIfc4ValuePath::new(&document, source, operation.canonical_base_revision, ordinal, 0, argument, cx))).unwrap().unwrap();
                let mut child = None;
                assert!(caller.turn(one, |cx| {
                    let value = path.as_ref().unwrap().loan(&document, source, cx).unwrap().expect("paid row argument loan");
                    Ok(receive_part21_fixed_leaf(value, &mut child, cx))
                }).unwrap().unwrap());
                assert!(caller.turn(one, |cx| Ok(arguments.as_mut().unwrap().push(&mut child, cx))).unwrap().unwrap());
                while path.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4ValuePath::close_slot(&mut path, &document, source, cx))).unwrap().unwrap(); }
            }
            let mut values = caller.turn(one, |cx| Ok(arguments.as_mut().unwrap().take(cx))).unwrap().unwrap();
            assert!(caller.turn(one, |cx| Ok(receiver.as_mut().unwrap().receive_children(&mut values, cx))).unwrap().unwrap());
            let actual = caller.turn(one, |cx| Ok(receiver.as_mut().unwrap().take(cx))).unwrap().unwrap().expect("complete IFC4 entity");
            assert_eq!(actual, IfcEntity { id, name: expected_name, args: expected_args, complex: Vec::new() });
            let mut actual = ControlledRetirement::retain(actual);
            while !actual.terminal_is_empty() {
                caller.retirement_turn(CLOSE_GRANT, |cx| {
                    let demand = actual.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| actual.step(effect.grant().maximum_copy_bytes, effect))
                }).unwrap();
            }
            while receiver.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(Ifc4EntityReceiver::close_slot(&mut receiver, cx))).unwrap().unwrap(); }
            while arguments.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(Ifc4AggregateReceiver::close_slot(&mut arguments, cx))).unwrap().unwrap(); }
            while name_link.is_some() { caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4TextLink::close_slot(&mut name_link, &document, source, cx))).unwrap().unwrap(); }
        }
`;
s=s.slice(0,pos)+insert+s.slice(pos);const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
