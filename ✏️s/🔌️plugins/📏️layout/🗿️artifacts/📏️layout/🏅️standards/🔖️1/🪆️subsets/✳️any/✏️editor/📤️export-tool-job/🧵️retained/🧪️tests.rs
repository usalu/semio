//! 🧪️ The actual original caller transfers one real output queue once and finances its paired close.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
fn exact(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
#[test]fn original_output_hook_is_affine_across_queue_handoff_and_exact_denials(){
 let mut scope=semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();let cx=scope.cx();let mut original=None;assert!(ArtifactOutputChunks::original_birth_admit(ArtifactOutputChunks::CHUNK_BYTES,&mut original,cx).unwrap());let identity=original.as_ref().unwrap().original_identity();let operation=Operation::new(cx.operation(),RevisionId(1),cx.generation(),0);let demand=RetirementDemand{copy_bytes:2*std::mem::size_of::<LayoutOriginalExportWork>(),depth:1,..Default::default()};assert!(cx.retained_work_can_enter(demand));let(work,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||LayoutOriginalExportWork::new(LayoutExportKind::Svg,operation));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}).unwrap();let mut work=work;let demand=LayoutOriginalExportWork::transition::<ArtifactOutputChunks>();
 for axis in 0..3{let mut g=exact(demand);match axis{0=>g.maximum_items=0,1=>g.maximum_copy_bytes-=1,_=>g.maximum_depth-=1}let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(g,|same|work.receive_original_output_chunks(&mut original,same)));assert!(!result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(original.as_ref().unwrap().original_identity(),identity);assert!(!work.output_received);assert!(work.owners.original().unwrap().chunks.is_none())}
 let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(exact(demand),|same|work.receive_original_output_chunks(&mut original,same)));assert!(result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(original.is_none());assert_eq!(work.owners.original().unwrap().chunks.as_ref().unwrap().original_identity(),identity);
 let transfer=LayoutOriginalExportWork::transition::<ArtifactOutputChunks>();assert!(cx.retained_work_can_enter(transfer));let carried=work.owners.original_mut().unwrap().chunks.take();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:transfer.copy_bytes,..Default::default()}).unwrap();let before=cx.retained_progress();assert!(cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0},|same|work.receive_original_output_chunks(&mut original,same)).unwrap());assert_eq!(cx.retained_progress(),before);assert!(original.is_none());assert_eq!(carried.as_ref().unwrap().original_identity(),identity);assert!(cx.retained_work_can_enter(transfer));work.owners.original_mut().unwrap().chunks=carried;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:transfer.copy_bytes,..Default::default()}).unwrap();
 work.begin_close();for _ in 0..10000{if work.terminal_is_empty(){break}let demand=work.close_demand(cx.retained_grant().maximum_copy_bytes).unwrap();let mut g=exact(demand);if demand.copy_bytes>0{g.maximum_copy_bytes-=1}else if demand.capacity_bytes>0{g.maximum_capacity_bytes-=1}else if demand.release_bytes>0{g.maximum_release_bytes-=1}else{g.maximum_items=0}let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(g,|same|work.close_step(same)));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(exact(demand),|same|work.close_step(same)));let progress=result.unwrap().progress();assert!(progress.fits(exact(demand)));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(cx.retained_progress().retained_capacity_bytes-before.retained_capacity_bytes,progress.retained_capacity_bytes);assert_eq!(cx.retained_progress().released_bytes-before.released_bytes,progress.released_bytes)}assert!(work.terminal_is_empty());scope.retire();
}

#[test]
fn export_page_resolution_uses_one_candidate_per_turn() {
    let law: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert_eq!(
        document.pages.iter().map(|page| page.id.as_str()).collect::<Vec<_>>(),
        law["pages"].as_array().unwrap().iter().map(|page| page.as_str().unwrap()).collect::<Vec<_>>()
    );
    for row in law["cases"].as_array().unwrap() {
        let kind = match row["format"].as_str().unwrap() {
            "png" => LayoutExportKind::Png,
            "svg" => LayoutExportKind::Svg,
            "pdf" => LayoutExportKind::Pdf,
            "step" => LayoutExportKind::Step,
            "idml" => LayoutExportKind::Idml,
            "package" => LayoutExportKind::Package,
            unknown => panic!("unknown export format {unknown}"),
        };
        let explicit = row["explicit"].as_str();
        let pages = if row["empty"].as_bool().unwrap_or(false) { &document.pages[..0] } else { &document.pages[..] };
        let mut page = ExportPage::Scan(0);
        let turns = row["turns"].as_u64().unwrap();
        for _ in 0..turns {
            assert!(page.resolved(explicit, pages).is_err());
            page = page.advance(kind, explicit, row["window"].as_str(), pages);
        }
        assert_eq!(page.resolved(explicit, pages).unwrap(), row["expected"].as_str());
    }
}

#[test]
fn metadata_birth_uses_one_original_work_unit() {
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata-birth.json")).unwrap();
 let mut scope=semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
 let cx=scope.cx();
 let operation=Operation::new(cx.operation(),RevisionId(1),cx.generation(),0);
 let mut work=LayoutOriginalExportWork::new(LayoutExportKind::Svg,operation);
 let before=cx.retained_progress();
 let fuel=cx.fuel_remaining();
 cx.with_original_work_loan(law["work"].as_u64().unwrap(),u64::MAX,|same|work.admit_metadata(same)).unwrap();
 assert_eq!(fuel-cx.fuel_remaining(),law["work"].as_u64().unwrap());
 assert_eq!(cx.retained_progress().copied_items-before.copied_items,law["items"].as_u64().unwrap() as usize);
 assert_eq!(work.metadata.is_some(),law["cursorPresent"].as_bool().unwrap());
 work.begin_close();
 for _ in 0..10000 {
  if work.terminal_is_empty(){break}
  let demand=work.close_demand(cx.retained_grant().maximum_copy_bytes).unwrap();
  cx.with_retained_loan(exact(demand),|same|work.close_step(same)).unwrap();
 }
 assert!(work.terminal_is_empty());
 scope.retire();
}

#[test]
fn ready_drawing_borrow_and_action_share_one_original_unit() {
 let law:serde_json::Value=serde_json::from_str(include_str!("drawing-pair.json")).unwrap();
 assert_eq!(LayoutExportJobFactory::layout_export_contract().max_work_units_per_step,law["contractWork"].as_u64().unwrap());
 let mut scope=semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
 let cx=scope.cx();
 for row in law["cases"].as_array().unwrap() {
  let before=cx.retained_progress();let fuel=cx.fuel_remaining();
  let borrowed=RetainedCloneProgress{copied_items:1,copied_bytes:5,..Default::default()};
  let action=RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()};
  let action=row["actionWork"].as_u64().map(|work|(Ok(action),work as u128));
  cx.with_original_work_loan(1,u64::MAX,|same|drawing::settle_ready_borrow(same,borrowed,row["borrowWork"].as_u64().unwrap() as u128,action)).unwrap();
  let after=cx.retained_progress();assert_eq!(fuel-cx.fuel_remaining(),row["fuel"].as_u64().unwrap());
  assert_eq!(after.copied_items-before.copied_items,row["items"].as_u64().unwrap() as usize);
  assert_eq!(after.copied_bytes-before.copied_bytes,row["bytes"].as_u64().unwrap() as usize);
 }
 scope.retire();
}
