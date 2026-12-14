import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-autonomous-typed-row-fixture-delta";
const old="463da383bb4b028a3345d1bb5af12174e53bc5726513ef28ddc293028de74ce7",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
let prior=JSON.parse(await readFile(join(g,"house-paid-stdio-header-path-after-wall-usage-delta","updates.json"),"utf8"));let row=prior.find(x=>x[3]===old);if(!row)throw Error("fixture mapping missing");let path=row[0];
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-stdio-header-path-after-wall-usage-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old mismatch");
let start=s.indexOf("fn issued_demo_graph_typed_link_receives_material_density_under_one_item()");let at=s.indexOf("    }\n    for issuer in [issued, foreign] {",start);if(start<0||at<0)throw Error("anchor missing");
let insertion=`
        {
            use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::IssuedIfc4EntityLink;
            use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcEntity;
            let (ordinal, id, expected_name, expected_args) = graph.instances.iter().enumerate().find_map(|(ordinal, row)| {
                let [(name, args)] = row.entities.as_slice() else { return None; };
                if name != "IFCPROPERTYSINGLEVALUE" || !args.iter().any(|value| matches!(value, Part21Value::Typed { name, items } if name == "IFCMASSDENSITYMEASURE" && matches!(items.as_slice(), [Part21Value::Real(_)]))) || args.is_empty() || args.len() > 64 { return None; }
                let expected: Option<Vec<IfcValue>> = args.iter().map(|value| match value {
                    Part21Value::Unset => Some(IfcValue::Unset),
                    Part21Value::Derived => Some(IfcValue::Derived),
                    Part21Value::Int(value) => Some(IfcValue::Integer(*value)),
                    Part21Value::Ref(value) => Some(IfcValue::Reference(*value)),
                    Part21Value::Str(value) => Some(IfcValue::String(value.clone())),
                    Part21Value::Enum(value) => Some(IfcValue::Enum(value.clone())),
                    Part21Value::Binary(value) => Some(IfcValue::Binary(value.clone())),
                    Part21Value::Typed { name, items } => { let [Part21Value::Real(value)] = items.as_slice() else { return None; }; value.to_f64().map(|value| IfcValue::TypedValue(IfcTypedValue { name: name.clone(), items: vec![IfcValue::Real(value)] })) },
                    _ => None,
                }).collect();
                expected.map(|args| (ordinal, row.id, name.clone(), args))
            }).expect("demo graph contains a mass-density property row");
            let mut link = caller.turn(one, |cx| Ok(IssuedIfc4EntityLink::new(&document, source, operation.canonical_base_revision, ordinal, cx))).unwrap().unwrap();
            assert!(caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, other, cx))).unwrap().is_err());
            let mut result = None;
            for _ in 0..8192 {
                if let Some(value) = caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, source, cx))).unwrap().unwrap() {
                    result = Some(value); break;
                }
            }
            let actual = result.expect("autonomous issued row completes");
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
