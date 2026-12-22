//! 🧪️ Real original fixture sources exercise linked and deduplicated asset members.
use super::*;
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;
use semio_framework_value_clone_source_testing::FixtureSource;
use std::cell::Cell;

struct Provider { first: FixtureSource<Vec<u8>>, duplicate: FixtureSource<Vec<u8>>, second: FixtureSource<Vec<u8>>, parent: u64, pending: Cell<bool>, changed: Cell<bool>, bad_reloan: Cell<bool> }
impl PackageAssetProvider for Provider {
    type Bytes = Vec<u8>;
    fn read<'a>(&'a self, request: &PackageAssetRequest<'_>, _: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, Self::Bytes>, OriginalTurnFailure> {
        if request.parent.source_identity() != self.parent || request.revision != [7;32] { return Err(ValueError::invariant("fixture snapshot identity changed").into()); }
        if self.pending.replace(false) { return Ok(PackageAssetRead::Pending); }
        Ok(match request.link_index { 0 if self.changed.get() => PackageAssetRead::Ready(self.duplicate.borrow()), 0 => PackageAssetRead::Ready(self.first.borrow()), 1 => PackageAssetRead::Ready(self.duplicate.borrow()), 2 => PackageAssetRead::Ready(self.second.borrow()), _ => PackageAssetRead::Missing })
    }
}
impl RetainedPackageAssetProvider for Provider {
    fn retained_provider_identity(&self) -> u64 { self.first.borrow().source_identity() }
    fn borrow_retained<'a>(&'a self, request: &PackageAssetRequest<'_>, identity: AssetSourceIdentity) -> Result<RetainedCloneRef<'a, Vec<u8>>, ValueError> {
        if request.parent.source_identity() != self.parent || request.revision != [7;32] { return Err(ValueError::invariant("fixture snapshot identity changed")); }
        if self.bad_reloan.get() { return Ok(self.duplicate.borrow()); }
        for source in [&self.first, &self.duplicate, &self.second] { let loan=source.borrow(); if loan.reference_identity()==identity { return Ok(loan); } }
        Err(ValueError::invariant("fixture retained source is absent"))
    }
}
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
fn fixture(first_address: Option<&str>) -> (FixtureSource<LayoutSnapshot>, Provider) {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let original = corpus["sources"][0]["address"].as_str().unwrap();
    let first = first_address.unwrap_or(original);
    let second = corpus["sources"][1]["address"].as_str().unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
    for index in 0..5 {
        snapshot.links.push(ImageLink { id: format!("link-{index}"), path: String::new(), hash: match index { 0 => first, 1 => original, 2 => second, _ => "" }.into(), width: 0, height: 0, dpi: 0, color_profile: None, state: Some(if index == 3 { "missing" } else { "ready" }.into()), proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() });
    }
    let parent = FixtureSource::from_owner(snapshot);
    let provider = Provider { first: FixtureSource::from_owner(b"hello".to_vec()), duplicate: FixtureSource::from_owner(b"hello".to_vec()), second: FixtureSource::from_owner(b"world".to_vec()), parent: parent.borrow().source_identity(), pending: Cell::new(true), changed: Cell::new(false), bad_reloan: Cell::new(false) };
    (parent, provider)
}

#[test]
fn held_source_survives_provider_change_and_cancelled_coordinator_closes() {
    let corpus:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let checks=&corpus["scopedOwnerChecks"];
    let (parent,provider)= fixture(None);let mut caller=OriginalJobFixtureCaller::admit(OperationId(3102),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
    let mut output=ChunkRope::new();let mut zip=metadata(&mut output,&mut caller);let mut archive=ZipAssetState::default();
    let coordinator=PackageAssetCoordinator::<5>::new(parent.borrow(),&provider,[7;32],OperationId(3102),Generation(1)).unwrap();
    let (parent,provider,mut coordinator)=(parent,provider,coordinator);
    for _ in 0..100 { if coordinator.member.scan.binding.is_some(){break;} caller.turn(grant(),|cx|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,cx)).unwrap(); }
    assert!(coordinator.member.scan.binding.is_some());provider.changed.set(true);
    provider.bad_reloan.set(true);
    assert_eq!(caller.turn(grant(),|cx|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,cx)).is_ok(),checks["differentReloan"].as_bool().unwrap());
    provider.bad_reloan.set(false);
    assert!(!caller.turn(grant(),|cx|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,cx)).unwrap());
    assert_eq!(coordinator.source.unwrap()==provider.first.borrow().reference_identity(),checks["sameHeldSourceAfterLinkChange"].as_bool().unwrap());
    assert_eq!(coordinator.member.scan.position(),0);
    caller.cancel().cancel_now();
    for _ in 0..100 { if caller.turn(grant(),|cx|cx.with_original_retirement(|cx|coordinator.close(cx))).unwrap(){break;} }
    assert!(caller.turn(grant(),|cx|cx.with_original_retirement(|cx|coordinator.close(cx))).unwrap());assert!(coordinator.terminal_is_empty());drop(coordinator);
    close_output(&mut output,&mut caller);while zip.pop().is_some(){}caller.retire(grant());
}
fn reserve(output: &mut ChunkRope, caller: &mut OriginalJobFixtureCaller, length: usize) {
    for _ in 0..1024 {
        if output.has_room(length) { return; }
        caller.turn(grant(), |cx| {
            let g = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(g, |_, effect| output.prepare_one(length, effect))? else { return Ok(()) };
            cx.consume_work(work); let progress = match &result { Ok(step) => step.progress(), Err(error) => error.retained_progress() }; cx.consume_retained(progress)?; result?; Ok(())
        }).unwrap();
    }
    panic!("output backing did not become ready")
}
fn metadata(output: &mut ChunkRope, caller: &mut OriginalJobFixtureCaller) -> ZipState {
    let mut metadata = ZipState::default();
    for member in [zip::PackageMember::Document, zip::PackageMember::Preflight] {
        reserve(output, caller, 128);
        caller.turn(grant(), |cx| { let mut work = OutputWork::new(cx.retained_grant()); assert!(zip::begin(&mut metadata, output, member, &mut work).unwrap()); cx.consume_retained(work.receipt())?; cx.consume_fuel(1); Ok(()) }).unwrap();
        caller.turn(grant(), |cx| { let mut work = OutputWork::new(cx.retained_grant()); assert!(zip::finish(&mut metadata, output, &mut work).unwrap()); cx.consume_retained(work.receipt())?; cx.consume_fuel(1); Ok(()) }).unwrap();
    }
    metadata
}
fn close_output(output: &mut ChunkRope, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..10000 {
        if output.terminal_is_empty() { return; }
        caller.turn(grant(), |cx| cx.with_original_retirement(|cx| {
            let g=cx.retained_grant(); let Some((result,work))=cx.with_original_source_effect(g,|_,effect|output.close_one(effect))? else { return Ok(()) }; cx.consume_work(work); let progress=match &result {Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};cx.consume_retained(progress)?;result?;Ok(())
        })).unwrap();
    }
    panic!("output did not close")
}

#[test]
fn actual_source_coordinator_deduplicates_and_retires() {
    let corpus: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (parent,provider)= fixture(None);let mut caller=OriginalJobFixtureCaller::admit(OperationId(3101),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
    let mut output=ChunkRope::new();let mut zip=metadata(&mut output,&mut caller);reserve(&mut output,&mut caller,4096);let mut archive=ZipAssetState::default();
    let mut coordinator=PackageAssetCoordinator::<5>::new(parent.borrow(),&provider,[7;32],OperationId(3101),Generation(1)).unwrap();
    assert_eq!(coordinator.current_link(), Some(0));
    assert_eq!(coordinator.required_source(), None);
    assert!(coordinator.lookup_demand(()).is_err());
    coordinator.phase = Phase::Scan;
    assert_eq!(coordinator.required_source(), Some(0));
    assert_eq!(coordinator.demand_with_source_depth(&output, 3).unwrap().depth, 3);
    coordinator.phase = Phase::Select;
    let checks=&corpus["scopedOwnerChecks"];let (foreign,other)= fixture(None);assert_eq!(coordinator.with_sources(parent.borrow(),&provider).is_ok(),checks["original"].as_bool().unwrap());assert_eq!(coordinator.with_sources(foreign.borrow(),&provider).is_ok(),checks["differentParent"].as_bool().unwrap());assert_eq!(coordinator.with_sources(parent.borrow(),&other).is_ok(),checks["differentProvider"].as_bool().unwrap());
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};let before=output.len;assert!(!caller.turn(denied,|cx|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,cx)).unwrap());assert_eq!(output.len,before);
    let mut done=false;for _ in 0..10000{let demand=coordinator.demand(&output).unwrap();let quoted=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth,..grant()};if caller.bare_turn(quoted,|cx|cx.with_original_work_loan(1,u64::MAX,|same|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,same))).unwrap(){done=true;break;}}assert!(done);
    assert_eq!(coordinator.current_link(), None);
    assert_eq!(coordinator.required_source(), None);
    let (lookup, ()) = coordinator.lookup_demand(()).unwrap();
    assert_eq!(lookup.copy_bytes, size_of::<Option<usize>>() + size_of::<Option<AssetEntry>>());
    assert_eq!(lookup.depth, 1);
    for(index,expected)in corpus["linkToMember"].as_array().unwrap().iter().enumerate(){assert_eq!(coordinator.member_for_link(index).map(|entry|entry.ordinal()as u64),expected.as_u64());}
    for(index,row)in corpus["sources"].as_array().unwrap().iter().enumerate(){let digest=coordinator.member_at(index).unwrap().digest();let actual:String=digest.iter().map(|byte|format!("{byte:02x}")).collect();assert_eq!(actual,row["sha256"].as_str().unwrap());}
    assert!(coordinator.member_at(2).is_none());
    for _ in 0..10000 { if caller.turn(grant(),|cx|cx.with_original_retirement(|cx|coordinator.close(cx))).unwrap(){break;} }
    assert!(caller.turn(grant(),|cx|cx.with_original_retirement(|cx|coordinator.close(cx))).unwrap());assert!(coordinator.terminal_is_empty());drop(coordinator);
    close_output(&mut output,&mut caller);while zip.pop().is_some(){}caller.retire(grant());
}

#[test]
fn original_asset_must_match_the_recorded_content_address() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in contract["addressCases"].as_array().unwrap() {
        let address = row["address"].as_str().unwrap();
        let accepted = row["accepted"].as_bool().unwrap();
        let (parent, provider) = fixture(Some(address));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(3104), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let mut output = ChunkRope::new();
        let mut zip = metadata(&mut output, &mut caller);
        let mut archive = ZipAssetState::default();
        let mut coordinator = PackageAssetCoordinator::<5>::new(parent.borrow(), &provider, [7;32], OperationId(3104), Generation(1)).unwrap();
        let mut observed = None;
        for _ in 0..10000 {
            let turn = caller.turn(grant(), |cx| coordinator.with_sources(parent.borrow(), &provider)?.advance(&zip, &mut archive, &mut output, cx));
            if turn.is_err() {
                assert!(coordinator.member.scan.result.is_some());
                assert_eq!(archive.asset_count(), 0);
                observed = Some(false);
                break;
            }
            if archive.asset_count() == 1 { observed = Some(true); break; }
        }
        assert_eq!(observed, Some(accepted), "{}", row["name"]);
        for _ in 0..10000 {
            if caller.turn(grant(), |cx| cx.with_original_retirement(|cx| coordinator.close(cx))).unwrap() { break; }
        }
        assert!(coordinator.terminal_is_empty());
        close_output(&mut output, &mut caller);
        while zip.pop().is_some() {}
        caller.retire(grant());
    }
}

#[test]
fn cancelled_partial_table_admission_retires_with_original_source() {
    let (parent,provider)= fixture(None);let mut caller=OriginalJobFixtureCaller::admit(OperationId(3103),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
    let mut output=ChunkRope::new();let mut zip=metadata(&mut output,&mut caller);let mut archive=ZipAssetState::default();
    let mut coordinator=PackageAssetCoordinator::<5>::new(parent.borrow(),&provider,[7;32],OperationId(3103),Generation(1)).unwrap();
    for _ in 0..3 { caller.turn(grant(),|cx|coordinator.with_sources(parent.borrow(),&provider)?.advance(&zip,&mut archive,&mut output,cx)).unwrap(); }
    assert!(!coordinator.tables.ready());assert!(!coordinator.tables.terminal_is_empty());caller.cancel().cancel_now();
    for _ in 0..100 { if coordinator.terminal_is_empty(){break;} let demand=coordinator.close_demand().unwrap();let quoted=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth,..grant()};caller.retirement_turn(quoted,|cx|cx.with_original_work_loan(1,u64::MAX,|same|coordinator.close(same))).unwrap(); }
    assert!(coordinator.terminal_is_empty());drop(coordinator);close_output(&mut output,&mut caller);while zip.pop().is_some(){}caller.retire(grant());
}
