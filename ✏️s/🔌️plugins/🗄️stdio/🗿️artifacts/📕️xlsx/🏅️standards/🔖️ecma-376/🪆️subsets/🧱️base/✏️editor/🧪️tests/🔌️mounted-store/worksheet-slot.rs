//! 🧪 The worksheet slot seed is issued by the original mounted workbook.

use super::*;
use semio_plugin::{retained_command::ArtifactCommandSnapshotRead, AppOperationContext};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::worksheet_name::slot::{
    RetainedWorksheetSlot, WorksheetSlotSeed,
};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::WorksheetReadCapture;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    WorksheetRelationshipChoice, WorksheetRelationshipDialect,
};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use semio_ui_locale::Locale;
use std::{cell::RefCell, sync::Arc};
use semio_plugin::retained_command::__job::InteractiveJobCloseStep;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::worksheet_name::{
    RetainedWorksheetAppendCandidate, blank_original::RetainedBlankWorksheet,
};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::{native_source::WorksheetSnapshotSource, OriginalWorksheetRead};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::WorksheetAppendStructuralCursor;

#[semio_framework_async_macros::async_test]
async fn worksheet_slot_seed_is_paid_against_the_initiating_store() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../../📚️worksheet-name/slot-seed.json")).unwrap();
    assert!(RetainedWorksheetSlot::new(None).is_err());
    for case in fixtures.as_array().unwrap() {
        let names = case["names"].as_array().unwrap();
        let ids = case["ids"].as_array().unwrap();
        let locale = if case["locale"] == "en" { Locale::En } else { Locale::De };
        let seed = &case["expected"];
        let expected = WorksheetSlotSeed {
            stem: if locale == Locale::En { "Sheet" } else { "Tabelle" },
            suffix: seed["suffix"].as_u64().unwrap() as usize,
            sheet_id: seed["id"].as_u64().unwrap() as u32,
            part_ordinal: seed["partOrdinal"].as_u64().unwrap() as usize,
            relationship_owner: seed["relationshipOwner"].as_u64().unwrap() as usize,
            relationship: WorksheetRelationshipChoice {
                ordinal: seed["mountedRelationshipOrdinal"].as_u64().unwrap() as usize,
                dialect: WorksheetRelationshipDialect::Transitional,
            },
        };
        assert_eq!(seed["stem"], expected.stem);
        let mut app = mounted_xlsx().await;
        mounted_load_workbook_with(&mut app, &serde_json::json!({ "sheetCount": names.len() }), |snapshot| {
            let path = snapshot.workbook_part_path().unwrap();
            let root = snapshot.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
            let XmlNode::Element { children: workbook_children, .. } = root else { panic!("workbook element") };
            let sheets = workbook_children.iter_mut().find(|child| matches!(child, XmlNode::Element { name, .. } if name == "sheets")).unwrap();
            let XmlNode::Element { name, attrs, children } = sheets else { panic!("sheet list") };
            if let Some(prefix) = case["sheetsPrefix"].as_str() {
                *name = format!("{prefix}:sheets");
                attrs.push(XmlAttr { name: format!("xmlns:{prefix}"), value: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".into() });
            }
            for ((child, name), id) in children.iter_mut().zip(names).zip(ids) {
                let XmlNode::Element { attrs, .. } = child else { panic!("sheet element") };
                attrs.iter_mut().find(|attribute| attribute.name == "name").unwrap().value = name.as_str().unwrap().into();
                attrs.iter_mut().find(|attribute| attribute.name == "sheetId").unwrap().value = id.as_u64().unwrap().to_string();
            }
            if let Some(text) = case["sheetsTrailingComment"].as_str() {
                children.push(XmlNode::Comment { text: text.into() });
            }
            if let Some(active) = case["activeTab"].as_str() {
                workbook_children.push(XmlNode::Element { name: "bookViews".into(), attrs: Vec::new(), children: vec![
                    XmlNode::Element { name: "workbookView".into(), attrs: vec![XmlAttr { name: "activeTab".into(), value: active.into() }], children: Vec::new() },
                ] });
            }
            if let Some(extra) = case["extraOpaque"].as_array() {
                for name in extra {
                    snapshot.opc.set_part(name.as_str().unwrap(), "application/octet-stream", vec![42]);
                }
            }
        })
        .await;
        let store = &app.0.stores.store;
        let generation = store.generation();
        let revision = store.content_revision();
        let owner = store.snapshot_root();
        let outstanding = store.outstanding_snapshot_read_count();
        let original = RefCell::new(Some(store.snapshot_read_original().unwrap()));
        let operation = AppOperationContext {
            app_instance_id: 1,
            parent_document_id: "worksheet slot".into(),
            operation_id: 1,
            generation,
            canonical_base_revision: revision,
            retained: mounted_laws::OriginalFixtureCaller::event_stock(),
            authoring_seed: "slot seed".into(),
        };
        let mut caller = mounted_laws::OriginalFixtureCaller::admit().unwrap();
        let carrier =
            caller.host_turn(|cx| ArtifactCommandSnapshotRead::borrow_original(&original, &operation, cx).map_err(Into::into)).unwrap();
        let mut capture = WorksheetReadCapture::default();
        for _ in 0..32 {
            if caller.host_turn(|cx| capture.prepare(&carrier, generation, revision, &owner, cx)).unwrap() {
                break;
            }
        }
        let mut received = None;
        for _ in 0..32 {
            if caller.host_turn(|cx| capture.take(&carrier, generation, revision, &owner, &mut received, cx)).unwrap() {
                break;
            }
        }
        assert!(original.borrow().is_none());
        let mut read = received.expect("issued workbook read");
        let mut duplicate = None;
        assert!(!caller.host_turn(|cx| {
            let mut denied = cx.retained_grant();
            denied.maximum_copy_bytes = 0;
            cx.with_retained_loan(denied, |cx| read.duplicate_native_read(&mut duplicate, cx))
        }).unwrap());
        assert!(duplicate.is_none());
        assert!((0..32).any(|_| caller.host_turn(|cx| read.duplicate_native_read(&mut duplicate, cx)).unwrap()));
        let mut duplicate = duplicate.expect("paid duplicate read");
        assert!(read.current());
        assert_eq!(read.lease().unwrap().0, duplicate.lease().unwrap().0);
        assert_ne!(read.lease(), duplicate.lease());
        assert!(duplicate.matches(generation, revision, &owner));
        assert!(std::ptr::eq(read.snapshot(), duplicate.snapshot()));

        let mut staging = store::os_store::snapshot_read::SnapshotReadSourceStaging::default();
        assert!((0..32).any(|_| caller.host_turn(|cx| duplicate.begin_native_source(&mut staging, cx)).unwrap()));
        assert!(!duplicate.has_read());
        assert!(read.current());
        assert_eq!(staging.original_authority().unwrap().lease_identity(), duplicate.lease());
        let mut returned = None;
        let mut staged_source = None;
        for _ in 0..64 {
            if staging.terminal_is_empty() { break; }
            caller.host_turn(|cx| cx.with_original_retirement(|cx| {
                let demand = staging.close_demand()?;
                semio_plugin::retained_command::__job::close_original_source_effect_step(cx, demand, |effect| {
                    let turn = staging.close_step(&mut returned, &mut staged_source, effect);
                    semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                        result: turn.result,
                        work: turn.work,
                    })
                })
            })).unwrap();
        }
        assert!(staging.terminal_is_empty());
        assert!(staged_source.is_none());
        assert!((0..32).any(|_| caller.host_turn(|cx| cx.with_original_retirement(|cx| duplicate.resume_native_read(&mut returned, cx))).unwrap()));
        assert!(returned.is_none());
        let mut duplicate_close = None;
        assert!((0..32).any(|_| caller.host_turn(|cx| cx.with_original_retirement(|cx| duplicate.begin_close(&mut duplicate_close, cx))).unwrap()));
        let mut duplicate_close = duplicate_close.unwrap();
        for _ in 0..64 {
            if duplicate_close.is_empty() { break; }
            caller.host_turn(|cx| cx.with_original_retirement(|cx| duplicate_close.close_step(cx))).unwrap();
        }
        assert!(duplicate_close.is_empty());
        assert!(read.current());


        for cut in [1, 2, 4] {
            let mut source = WorksheetSnapshotSource::default();
            for _ in 0..cut {
                assert!(!caller.host_turn(|cx| source.advance(&read, cx)).unwrap());
            }
            assert!(caller.host_turn(|cx| source.borrow(&read, cx).map(|_| ()).map_err(Into::into)).is_err());
            for _ in 0..96 {
                if source.is_empty() { break; }
                caller.host_turn(|cx| cx.with_original_retirement(|cx| source.close_step(&read, cx))).unwrap();
            }
            assert!(source.is_empty());
            assert!(read.current());
        }

        let mut source=WorksheetSnapshotSource::default();
        assert!((0..256).any(|_| caller.host_turn(|cx| source.advance(&read,cx)).unwrap()));
        caller.host_turn(|cx|{
            let alias=source.borrow(&read,cx)?;
            assert!(std::ptr::eq(read.snapshot(),alias.get()));
            assert!(read.matches(generation,revision,&owner));
            Ok(())
        }).unwrap();
        close_snapshot_source(&mut caller,&read,&mut source,256);
        assert!(read.current());
        let mut work = RetainedWorksheetSlot::new(Some(locale)).unwrap();
        assert!(caller.host_turn(|cx| work.advance(&read, &owner, generation + 1, revision, cx)).is_err());
        let result = (0..4096)
            .find_map(|_| {
                caller
                    .host_turn(|cx| {
                        let mut grant = cx.retained_grant();
                        grant.maximum_items = 1;
                        let demand = work.demand(1)?;
                        grant.maximum_copy_bytes = demand.copy_bytes;
                        grant.maximum_capacity_bytes = demand.capacity_bytes;
                        grant.maximum_release_bytes = demand.release_bytes;
                        let before = cx.retained_progress().copied_items;
                        let answer = cx.with_retained_loan(grant, |cx| work.advance(&read, &owner, generation, revision, cx))?;
                        assert!(cx.retained_progress().copied_items - before <= 1);
                        Ok(answer)
                    })
                    .unwrap()
            })
            .expect("seed finishes within the mounted turn budget");
        assert_eq!(result, expected);
        caller.host_turn(|cx| {
            let append = work.append_target(&read, cx)?;
            assert_eq!(append.workbook_path, b"xl/workbook.xml");
            assert_eq!(append.workbook_parent, b"xl/");
            assert_eq!(append.worksheet_count, names.len());
            let view_edits = usize::from(case["activeTab"].as_str().is_some_and(|active| active.parse::<usize>().unwrap() >= names.len()));
            assert_eq!(append.view_metadata_edits, view_edits);
            assert_eq!(append.relationship_target.to_string(), format!("worksheets/sheet{}.xml", expected.part_ordinal));
            assert_eq!(append.physical_index, names.len() + usize::from(case["sheetsTrailingComment"].is_string()));
            assert_eq!(append.last_sheet_child, names.len().checked_sub(1));
            let workbook = &read.snapshot().opc.relationships.as_rows()[result.relationship_owner].1;
            let last_id = format!("rId{}", names.len());
            assert_eq!(append.relationship_index, workbook.iter().position(|edge| edge.id == last_id).unwrap() + 1);
            let previous_part = format!("xl/worksheets/sheet{}.xml", names.len());
            assert_eq!(append.part_index, read.snapshot().xml_parts.iter().position(|part| part.path == previous_part).unwrap() + 1);
            let override_path = format!("/{previous_part}");
            assert_eq!(append.override_index, read.snapshot().opc.content_types.overrides.iter().position(|(name, _)| *name == override_path).unwrap() + 1);
            let prefix = case["sheetsPrefix"].as_str().unwrap_or_default();
            assert_eq!(append.sheets_prefix, prefix);
            let name = if prefix.is_empty() { "sheets".to_string() } else { format!("{prefix}:sheets") };
            assert_eq!(append.sheets_name, name);
            assert_eq!(append.namespace, "http://schemas.openxmlformats.org/spreadsheetml/2006/main");
            let part = &read.snapshot().xml_parts[append.workbook_part];
            assert_eq!(part.path, "xl/workbook.xml");
            let Some(XmlNode::Element { children, .. }) = &part.document.root else { panic!("workbook element") };
            assert!(matches!(&children[append.sheets_child], XmlNode::Element { name, .. } if name == append.sheets_name));
            Ok(())
        }).unwrap();
        for _ in 0..32 {
            caller.host_turn(|cx| cx.with_original_retirement(|cx| work.close_step(&read, cx))).unwrap();
            if work.close_demand().unwrap().depth == 0 {
                break;
            }
        }
        assert_eq!(work.close_demand().unwrap().release_bytes, 0);
        drop(work);
        check_prepared_append(&mut caller, &read, &owner, generation, revision, locale, expected);
        let mut closing = None;
        for _ in 0..32 {
            if caller.host_turn(|cx| cx.with_original_retirement(|cx| read.begin_close(&mut closing, cx))).unwrap() {
                break;
            }
        }
        drop(read);
        let mut closing = closing.expect("read transferred back to its Store");
        for _ in 0..64 {
            if closing.is_empty() {
                break;
            }
            caller.host_turn(|cx| cx.with_original_retirement(|cx| closing.close_step(cx))).unwrap();
        }
        assert!(closing.is_empty());
        assert_eq!(store.outstanding_snapshot_read_count(), outstanding);
        assert_eq!(store.content_revision(), revision);
    }
}

fn check_prepared_append(
    caller: &mut mounted_laws::OriginalFixtureCaller, read: &OriginalWorksheetRead, owner: &Arc<XlsxSnapshot>,
    generation: u64, revision: [u8; 32], locale: Locale, expected: WorksheetSlotSeed,
) {
    let mut blank = None;
    assert!((0..32).any(|_| caller.host_turn(|cx| {
        RetainedBlankWorksheet::receive(read, owner, generation, revision, Some(locale), &mut blank, cx)
    }).unwrap()));
    let mut blank = blank.expect("original worksheet payload owner");
    assert!((0..8192).any(|_| caller.host_turn(|cx| blank.advance(read, owner, generation, revision, cx)).unwrap()));
    let workbook_part = caller.host_turn(|cx| Ok(blank.append_target(read, cx)?.workbook_part)).unwrap();

    let mut candidate = None;
    assert!((0..32).any(|_| caller.host_turn(|cx| RetainedWorksheetAppendCandidate::receive(&blank, read, &mut candidate, cx)).unwrap()));
    let mut candidate = candidate.expect("source-bound worksheet candidate");
    assert!((0..16384).any(|_| caller.host_turn(|cx| candidate.advance(&blank, read, cx)).unwrap()));
    let mut authored = None;
    assert!((0..32).any(|_| caller.host_turn(|cx| candidate.take(&blank, read, &mut authored, cx)).unwrap()));
    let authored = authored.expect("complete prepared append diff");
    let mut structure = WorksheetAppendStructuralCursor::default();
    let proof = (0..4096).find_map(|_| structure.advance(read.snapshot(), workbook_part, &authored, 7).unwrap().1)
        .expect("the actual editor candidate satisfied structural preflight");
    assert!(proof.matches(read.snapshot(), workbook_part, &authored));
    assert_eq!(proof.inventory().part_ordinal, expected.part_ordinal);
    let next = semio_os_kernel::apply_diff_cold(&authored, read.snapshot()).unwrap();

    let mut original_payload = None;
    assert!((0..32).any(|_| caller.host_turn(|cx| blank.take(read, owner, generation, revision, &mut original_payload, cx)).unwrap()));
    let (original, override_path) = original_payload.expect("complete original payload after candidate transfer");
    let title = format!("{}{}", expected.stem, expected.suffix);
    assert_eq!(original.sheet.name, title);
    let slot = original.slot.as_ref().expect("original worksheet still has its authored slot");
    assert!(slot.document.root.is_some());
    assert_eq!(override_path, format!("/{}", slot.part_path));
    assert!(next.xml_part(&slot.part_path).is_some());
    assert_eq!(next.worksheet_part_paths().len(), proof.roster().sheet_count + 1);

    assert!((0..32).any(|_| matches!(caller.host_turn(|cx| cx.with_original_retirement(|cx| candidate.begin_close(read, cx))).unwrap(), InteractiveJobCloseStep::Complete { .. })));
    for _ in 0..8192 {
        if candidate.is_empty() { break; }
        caller.host_turn(|cx| cx.with_original_retirement(|cx| candidate.close_step(read, cx))).unwrap();
    }
    assert!(candidate.is_empty());
    assert!((0..32).any(|_| matches!(caller.host_turn(|cx| cx.with_original_retirement(|cx| blank.begin_close(read, cx))).unwrap(), InteractiveJobCloseStep::Complete { .. })));
    for _ in 0..8192 {
        if blank.is_empty() { break; }
        caller.host_turn(|cx| cx.with_original_retirement(|cx| blank.close_step(read, cx))).unwrap();
    }
    assert!(blank.is_empty());
}

pub(super) fn close_snapshot_source(
    caller:&mut mounted_laws::OriginalFixtureCaller,
    read:&OriginalWorksheetRead,
    source:&mut WorksheetSnapshotSource,
    maximum:usize,
){
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
    use semio_plugin::retained_command::__job::receive_original_retained_work;
    for _ in 0..maximum{
        if source.is_empty(){break;}
        let birth=source.requires_original_birth();
        let control=source.requires_original_control();
        caller.host_turn(|cx|cx.with_original_retirement(|cx|{
            if !birth&&!control{source.close_step(read,cx)?;return Ok(());}
            let body=cx.retained_grant().maximum_copy_bytes;
            let demand=source.close_demand(body)?;
            if cx.retirement_should_yield()||!cx.retained_work_can_enter(demand){return Ok(());}
            let grant=cx.retained_grant();
            let Some((poll,performed))=cx.with_original_source_effect(grant,|cx,effect|
                cx.with_native_retirement(|native|native.with_original_close(|original|Ok::<_,ValueError>(
                    if birth{source.close_original_birth(original,grant)}else{source.close_original(original,body,effect)}
                )))
            )?else{return Ok(());};
            let mut receipt=match poll?{
                RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},
                RetainedWorkPoll::Complete(turn)=>turn,
            };
            receipt.work=receipt.work.max(performed);
            receive_original_retained_work(cx,receipt)?;
            Ok(())
        })).unwrap();
    }
    assert!(source.is_empty(),"the separately leased snapshot Source must retire");
}
