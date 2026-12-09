//! 🧪️ Original export work exposes bounded source demand and never creates the outer owner's publications.
use super::*;
fn operation()->Operation{Operation::new(semio_framework_job::OperationId(97),semio_framework_job::RevisionId(1),semio_framework_job::Generation(2),17)}
fn fixture()->(LayoutExportJob,Arc<LayoutSnapshot>){let snapshot=Arc::new(semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document());let operation=operation();let request=LayoutExportRequest{kind:LayoutExportKind::Svg,page_id:None,snapshot:Arc::clone(&snapshot),preflight_json:None,parent_document_id:"actual-layout".into(),canonical_base_revision_hex:"1".repeat(64)};(LayoutExportJob::from_admitted(operation,(operation.operation,operation.generation),request,ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES)),snapshot)}
fn close(job:&mut LayoutExportJob){InteractiveJob::begin_close(job);let operation=operation();let mut caller=layout_export_fixture_caller(operation,operation.generation);for _ in 0..100000{if InteractiveJob::terminal_is_empty(job){break}caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|Ok(InteractiveJob::close_step(job,cx))).unwrap().unwrap();}assert!(InteractiveJob::terminal_is_empty(job));assert!(job.drawing_consumers_terminal_is_empty());caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);}
#[test]fn neutral_read_gate_requires_a_real_loan_only_for_active_drawing(){let laws:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../📖️drawing-read/🔣️.json")).unwrap();let original=String::from("actual borrowed original");for row in laws["cases"].as_array().unwrap(){let source=match row["source"]["kind"].as_str(){Some("document")=>Some(DrawingSourceAddress::Document),Some("page")=>Some(DrawingSourceAddress::Page(row["source"]["page"].as_u64().unwrap()as usize)),_=>None};let read=row["read"].as_bool().unwrap().then_some(&original);assert_eq!(require_original_drawing_read(source,read).is_ok(),row["accept"].as_bool().unwrap());if let Some(value)=require_original_drawing_read(source,read).ok().flatten(){assert!(std::ptr::eq(value,&original))}}}
#[test]fn publication_free_work_preserves_the_original_slot_and_each_cancellation_cut(){for cut in[0,1,2,3,8,16,32]{let(mut job,_snapshot)=fixture();let operation=operation();let mut caller=layout_export_fixture_caller(operation,operation.generation);for _ in 0..cut{let step=caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|Ok(job.advance_original_work(cx,None))).unwrap().unwrap();assert_ne!(step,LayoutExportWorkTurn::Pending);assert!(job.slot.publication.is_none());assert!(!job.slot.delivered);}assert_eq!(job.work_units,cut);assert_eq!(job.required_drawing_source(),None);close(&mut job);caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);}}
#[test]fn active_consumer_reports_its_exact_numeric_source_and_refuses_a_missing_original(){for source in[DrawingSourceAddress::Document,DrawingSourceAddress::Page(0)]{let(mut job,_snapshot)=fixture();job.stage=ExportStage::Plan;job.target_page=Some(0);job.drawing=Some(DrawingCompositionState::new());job.drawing.as_mut().unwrap().begin(source,DrawingPlacement::Canvas,LayoutBounds{x:0.0,y:0.0,width:200.0,height:100.0,rotation:0.0}).unwrap();job.drawing_source=Some(source);assert_eq!(job.required_drawing_source(),Some(source));assert!(!job.drawing_consumers_terminal_is_empty());let operation=operation();let mut caller=layout_export_fixture_caller(operation,operation.generation);for grant in[semio_framework_value::RetainedCloneGrant{maximum_items:1,..LAYOUT_EXPORT_FIXTURE_TURN},semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:15,..LAYOUT_EXPORT_FIXTURE_TURN},semio_framework_value::RetainedCloneGrant{maximum_depth:0,..LAYOUT_EXPORT_FIXTURE_TURN}]{let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|Ok(job.advance_original_work(cx,None))).unwrap().unwrap());assert_eq!(step,LayoutExportWorkTurn::Pending);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let error=caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|Ok(job.advance_original_work(cx,None))).unwrap().unwrap_err();assert!(error.primary.message().contains("original qualified Drawing"));assert!(job.slot.publication.is_none());assert_eq!(job.work_units,0);close(&mut job);caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);}}

#[test]
fn one_unit_original_work_does_not_double_charge_nested_work() {
 let(mut job,_snapshot)=fixture();
 let operation=operation();
 let mut caller=layout_export_fixture_caller(operation,operation.generation);
 for _ in 0..128 {
  caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|cx.with_original_work_loan(1,u64::MAX,|same|{
   job.advance_original_work(same,None)?;
   Ok(())
  })).unwrap();
  if job.required_drawing_source().is_some(){break}
 }
 close(&mut job);
 caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
}

struct FixturePackageAssets {
    bytes: Vec<u8>,
    digest: [u8; 32],
    phase: u8,
    entry: Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry>,
}

impl LayoutPackageAssets for FixturePackageAssets {
    fn owner_identity(&self) -> usize { self as *const Self as usize }
    fn demand(&self, output: &ChunkRope) -> Result<RetirementDemand, ValueError> {
        if output.has_room(512) {
            Ok(RetirementDemand { copy_bytes: 4096, depth: output.write_depth()?.max(1), ..Default::default() })
        } else {
            output.prepare_demand(512)
        }
    }

    fn advance(
        &mut self,
        metadata: &ZipState,
        archive: &mut semio_s_artifact_layout_layout_engine_export_primitives::zip::ZipAssetState,
        output: &mut ChunkRope,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_layout_layout_engine_export_primitives::{crc32_update, output::OutputWork, zip};

        let grant = cx.retained_grant();
        if !output.has_room(512) {
            let (step, work) = cx.with_original_source_effect(grant, |_, effect| output.prepare_one(512, effect))?.expect("fixture output reservation");
            cx.consume_work(work);
            cx.consume_retained(step?.progress())?;
            return Ok(false);
        }
        let mut output_work = OutputWork::new(grant);
        let ((), work) = cx.with_original_source_effect(grant, |_, effect| {
            assert!(effect.performed(1).unwrap());
            match self.phase {
                0 => assert!(zip::asset_begin(archive, metadata, output, self.digest, crc32_update(0, &self.bytes), self.bytes.len() as u32, &mut output_work).unwrap()),
                1 => assert!(zip::asset_data(archive, output, &self.bytes, &mut output_work).unwrap()),
                2 => self.entry = zip::asset_finish(archive, output, &mut output_work).unwrap(),
                _ => panic!("a finished asset should not be solicited again"),
            }
            self.phase += 1;
        })?.expect("fixture ZIP effect");
        cx.consume_work(work);
        cx.consume_retained(output_work.receipt())?;
        Ok(self.entry.is_some())
    }

    fn member_for_link(&self, link_index: usize) -> Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry> {
        (link_index == 0).then_some(self.entry).flatten()
    }

    fn member_at(&self, ordinal: usize) -> Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry> {
        (ordinal == 0).then_some(self.entry).flatten()
    }
}

struct FixturePackageTurn<'a>(&'a mut FixturePackageAssets);
impl LayoutPackageAssets for FixturePackageTurn<'_> {
    fn owner_identity(&self) -> usize { self.0.owner_identity() }
    fn demand(&self, output: &ChunkRope) -> Result<RetirementDemand, ValueError> { self.0.demand(output) }
    fn advance(&mut self, metadata: &ZipState, archive: &mut semio_s_artifact_layout_layout_engine_export_primitives::zip::ZipAssetState, output: &mut ChunkRope, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.0.advance(metadata, archive, output, cx) }
    fn member_for_link(&self, index: usize) -> Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry> { self.0.member_for_link(index) }
    fn member_at(&self, ordinal: usize) -> Option<semio_s_artifact_layout_layout_engine_export_primitives::zip::AssetEntry> { self.0.member_at(ordinal) }
}

#[test]
fn original_package_work_includes_a_native_asset_before_the_manifest() {
    use semio_s_artifact_layout_layout_engine_export_primitives::output::OutputWork;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📤️export-tool-job/🔗️asset-source/🧪️tests/🔣️.json")).unwrap();
    let hex = fixture["sha256"].as_str().unwrap();
    let mut assets = FixturePackageAssets {
        bytes: serde_json::from_value(fixture["bytes"].clone()).unwrap(),
        digest: std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()),
        phase: 0,
        entry: None,
    };
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.links[0].state = Some("ready".into());
    snapshot.links[0].artifact_ref = "tile!s.stdio.png@v1/*".into();
    let operation = operation();
    let snapshot = Arc::new(snapshot);
    let _supplier = Arc::clone(&snapshot);
    let request = LayoutExportRequest {
        kind: LayoutExportKind::Package, page_id: None, snapshot, preflight_json: None,
        parent_document_id: "actual-layout".into(), canonical_base_revision_hex: "1".repeat(64),
    };
    let mut job = LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request, ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES));
    let mut caller = layout_export_fixture_caller(operation, operation.generation);
    caller.retain_dispatch().unwrap();
    let owner_law:serde_json::Value=serde_json::from_str(include_str!("owner.json")).unwrap();
    let mut foreign=FixturePackageAssets {bytes:assets.bytes.clone(),digest:assets.digest,phase:0,entry:None};
    let original=assets.owner_identity();let moved=FixturePackageTurn(&mut assets);assert_eq!(moved.owner_identity()==original,owner_law["sameOwnerMovedAdapter"].as_bool().unwrap());drop(moved);
    assert_eq!(foreign.owner_identity()==original,owner_law["differentOwner"].as_bool().unwrap());
    let mut rejected=false;
    for _ in 0..10_000 {
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| cx.with_original_work_loan(1, u64::MAX, |same| {
            let first=FixturePackageTurn(&mut assets);let mut moved=first;
            job.advance_original_package(same, &mut moved)
        })).unwrap();
        if job.package_asset_owner.is_some() && !rejected {
            rejected=caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| cx.with_original_work_loan(1, u64::MAX, |same| {
                let mut other=FixturePackageTurn(&mut foreign);job.advance_original_package(same,&mut other)
            })).is_err();
            assert!(rejected);
        }
        if job.zip_assets.ended() { break; }
    }
    assert!(rejected);
    assert!(job.zip_assets.ended(), "Package must seal its central directory");
    assert_eq!(job.zip_assets.asset_count(), 1);
    let mut wire = vec![0; job.output.len];
    for (index, chunk) in wire.chunks_mut(512).enumerate() {
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| {
            let grant = cx.retained_grant();
            let mut output_work = OutputWork::new(grant);
            let (result, work) = cx.with_original_source_effect(grant, |_, effect| {
                assert!(effect.performed(1).unwrap());
                job.output.copy_range(index * 512, chunk, &mut output_work)
            })?.expect("fixture ZIP read");
            cx.consume_work(work);
            cx.consume_retained(output_work.receipt())?;
            result.map_err(Fault::from)?;
            Ok(())
        }).unwrap();
    }
    let member = fixture["member"].as_str().unwrap();
    let raw = wire.windows(member.len()).position(|bytes| bytes == member.as_bytes()).expect("local asset");
    assert_eq!(&wire[raw + member.len()..raw + member.len() + assets.bytes.len()], assets.bytes.as_slice());
    let json = format!(r#""member":"{member}""#);
    assert!(wire.windows(json.len()).any(|bytes| bytes == json.as_bytes()), "manifest names the written member");
    close(&mut job);
    caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
}
