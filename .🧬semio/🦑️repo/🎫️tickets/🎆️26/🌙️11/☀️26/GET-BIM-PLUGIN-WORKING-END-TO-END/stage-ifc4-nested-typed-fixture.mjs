import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-nested-typed-row-fixture-delta";
const old="118eef8b20661068d1a8d224108fd256b6167ac9b60ede47010304b690b70f19",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
let prior=JSON.parse(await readFile(join(g,"house-stdio-issued-document-link-fixture-delta","updates.json"),"utf8"));let row=prior.find(x=>x[3]===old);if(!row)throw Error("fixture mapping missing");let path=row[0];
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-stdio-issued-document-link-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old mismatch");
let start=s.indexOf("fn issued_demo_graph_typed_link_receives_material_density_under_one_item()");let at=s.indexOf("    }\n    for issuer in [issued, foreign] {",start);if(start<0||at<0)throw Error("anchor missing");
let insertion=`
        {
            use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::IssuedIfc4EntityLink;
            use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcEntity;
            fn expected(value: &Part21Value) -> Option<IfcValue> {
                match value {
                    Part21Value::Unset => Some(IfcValue::Unset),
                    Part21Value::Derived => Some(IfcValue::Derived),
                    Part21Value::Int(value) => Some(IfcValue::Integer(*value)),
                    Part21Value::Ref(value) => Some(IfcValue::Reference(*value)),
                    Part21Value::Real(value) => value.to_f64().map(IfcValue::Real),
                    Part21Value::Str(value) => Some(IfcValue::String(value.clone())),
                    Part21Value::Enum(value) => Some(IfcValue::Enum(value.clone())),
                    Part21Value::Binary(value) => Some(IfcValue::Binary(value.clone())),
                    Part21Value::List(items) => Some(IfcValue::Aggregate(items.iter().map(expected).collect::<Option<Vec<_>>>()?)),
                    Part21Value::Typed { name, items } => Some(IfcValue::TypedValue(IfcTypedValue { name: name.clone(), items: items.iter().map(expected).collect::<Option<Vec<_>>>()? })),
                }
            }
            let (ordinal, id, expected_name, expected_args) = graph.instances.iter().enumerate().find_map(|(ordinal, row)| {
                let [(name, args)] = row.entities.as_slice() else { return None; };
                if name != "IFCPROPERTYENUMERATION" { return None; }
                let Some(Part21Value::List(items)) = args.get(1) else { return None; };
                if !items.iter().any(|value| matches!(value, Part21Value::Typed { name, items } if name == "IFCLABEL" && matches!(items.as_slice(), [Part21Value::Str(_)]))) { return None; }
                let args = args.iter().map(expected).collect::<Option<Vec<_>>>()?;
                Some((ordinal, row.id, name.clone(), args))
            }).expect("issued demo graph contains a nested IFC label enumeration");
            let mut link = caller.turn(one, |cx| Ok(IssuedIfc4EntityLink::new(&document, source, operation.canonical_base_revision, ordinal, cx))).unwrap().unwrap();
            assert!(caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, other, cx))).unwrap().is_err());
            let mut actual = None;
            for _ in 0..65536 {
                if let Some(value) = caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, source, cx))).unwrap().unwrap() {
                    actual = Some(value); break;
                }
            }
            let actual = actual.expect("issued nested typed row finishes");
            assert_eq!(actual, IfcEntity { id, name: expected_name, args: expected_args, complex: Vec::new() });
            let mut actual = ControlledRetirement::retain(actual);
            while !actual.terminal_is_empty() {
                caller.retirement_turn(CLOSE_GRANT, |cx| {
                    let demand = actual.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| actual.step(effect.grant().maximum_copy_bytes, effect))
                }).unwrap();
            }
            while link.is_some() {
                caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4EntityLink::close_slot(&mut link, &document, source, cx))).unwrap().unwrap();
            }
        }
`;
s=s.slice(0,at)+insertion+s.slice(at);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
