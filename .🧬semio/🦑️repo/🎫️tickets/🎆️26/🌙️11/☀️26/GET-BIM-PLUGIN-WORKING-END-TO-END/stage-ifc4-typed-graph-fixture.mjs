import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-issued-ifc4-typed-link-graph-fixture-delta";
const old="f6a7dcb5ca53a5963cf62ebdacd9167fe78e0ebcf8c9f7bc5d3e5781e997b18b",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-issued-ifc4-nested-aggregate-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="#[test]\nfn exact_ifc_page_backing_retains_denial_and_releases_reserved_storage() {";
const insert=`#[cfg(not(target_arch = "wasm32"))]
#[test]
fn issued_demo_graph_typed_link_receives_material_density_under_one_item() {
    use semio_plugin::AppOperationContext;
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::IssuedIfc4TypedLink;
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::Part21Value;
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcValue, IfcTypedValue};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let snapshot = std::sync::Arc::new(demo());
    let operation = AppOperationContext {
        app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id: 1,
        generation: 1, canonical_base_revision: [7; 32], retained: CLOSE_STOCK,
        authoring_seed: String::new(),
    };
    let issued = IssuedExportRead::new(&snapshot, &operation);
    let foreign = IssuedExportRead::new(&snapshot, &operation);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), CLOSE_STOCK, || Some(1), 1000, 64);
    {
        let issued_lease = issued.slot.borrow();
        let foreign_lease = foreign.slot.borrow();
        let source = issued_lease.as_ref().unwrap();
        let other = foreign_lease.as_ref().unwrap();
        let mut writer = StagedExport::new_issued(Schema::Ifc4, source).unwrap();
        let document = (0..65536).find_map(|_| writer.step_document_from_levels_issued(source, |_| None))
            .expect("authored demo graph finishes").expect("authored demo IFC4 graph");
        let graph = document.document_for_issued_source(source).unwrap();
        let (row, entity, argument, expected_name, expected_real) = graph.instances.iter().enumerate().find_map(|(ri, row)| {
            row.entities.iter().enumerate().find_map(|(ei, (_, args))| {
                args.iter().enumerate().find_map(|(ai, value)| {
                    let Part21Value::Typed { name, items } = value else { return None; };
                    if name != "IFCMASSDENSITYMEASURE" { return None; }
                    let [Part21Value::Real(value)] = items.as_slice() else { return None; };
                    value.to_f64().map(|value| (ri, ei, ai, name.clone(), value))
                })
            })
        }).expect("demo material exports an IFC mass-density typed real");
        let one = RetainedCloneGrant { maximum_items: 1, ..CLOSE_GRANT };
        let mut link = caller.turn(one, |cx| Ok(IssuedIfc4TypedLink::new(&document, source, operation.canonical_base_revision, row, entity, argument, cx))).unwrap().unwrap();
        assert!(link.is_some());
        assert!(caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, other, cx))).unwrap().is_err());
        let mut output = None;
        for _ in 0..8192 {
            if let Some(value) = caller.turn(one, |cx| Ok(link.as_mut().unwrap().step(&document, source, cx))).unwrap().unwrap() { output = Some(value); break; }
        }
        let output = output.expect("issued typed link finishes");
        assert_eq!(output, IfcValue::TypedValue(IfcTypedValue { name: expected_name, items: vec![IfcValue::Real(expected_real)] }));
        let mut output = ControlledRetirement::retain(output);
        while !output.terminal_is_empty() {
            caller.retirement_turn(CLOSE_GRANT, |cx| {
                let demand = output.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| output.step(effect.grant().maximum_copy_bytes, effect))
            }).unwrap();
        }
        while link.is_some() {
            caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4TypedLink::close_slot(&mut link, &document, source, cx))).unwrap().unwrap();
        }
    }
    for issuer in [issued, foreign] {
        let read = issuer.slot.borrow_mut().take().unwrap();
        let mut read = ControlledRetirement::retain(read);
        while !read.terminal_is_empty() {
            caller.retirement_turn(CLOSE_GRANT, |cx| {
                let demand = read.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| read.step(effect.grant().maximum_copy_bytes, effect))
            }).unwrap();
        }
        issuer.close(&mut caller);
    }
    caller.retire(CLOSE_STOCK);
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
