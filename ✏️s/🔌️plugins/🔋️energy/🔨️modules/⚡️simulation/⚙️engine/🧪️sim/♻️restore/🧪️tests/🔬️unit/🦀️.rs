use super::*;
use semio_framework_job::{allocate_operation_id, Generation, OriginalTurnFailure};
use semio_framework_job_payload::{JobPayloadStream};
use std::time::Instant;
use crate::sim::ENERGY_BATCH_GRANT;
use crate::wire::EnergyJobPreview;
use crate::model::test_model_single_zone;

#[derive(Debug, PartialEq, Eq)]
enum Seen {
    Yield,
    Preview,
    Checkpoint,
    Fault,
    Cancelled,
    Complete(Vec<u8>),
}

fn page_bytes(payload: &RetainedJobPayload) -> Vec<u8> {
    (0..payload.page_count()).flat_map(|index| payload.page(index).expect("retained output page").iter().copied()).collect()
}

fn seen_step(job: &mut EnergyJob, caller: &mut OriginalEnergyCaller, grant: RetainedCloneGrant, fuel: u64, deadline_us: u64) -> Result<Seen,OriginalTurnFailure> {
    caller.step_job(job, grant, fuel, deadline_us, |outcome| match outcome {
        None | Some(JobOutcomeBorrow::Yield { .. }) => Seen::Yield,
        Some(JobOutcomeBorrow::PreviewReady { .. }) => Seen::Preview,
        Some(JobOutcomeBorrow::CheckpointReady { .. }) => Seen::Checkpoint,
        Some(JobOutcomeBorrow::Fault { .. }) => Seen::Fault,
        Some(JobOutcomeBorrow::Cancelled { .. }) => Seen::Cancelled,
        Some(JobOutcomeBorrow::Complete { output, .. }) => Seen::Complete(output.map(page_bytes).unwrap_or_default()),
    })
}

use crate::sim::testing::OriginalEnergyCaller;
fn prepare_input_identity(job:&mut EnergyJob,caller:&mut OriginalEnergyCaller){for _ in 0..1_000_000{if caller.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|Ok(job.step_input_identity(cx))).unwrap().expect("original complete input identity"){return}}panic!("original input identity remained pending")}
fn build_checkpoint_packet(job:&mut EnergyJob,caller:&mut OriginalEnergyCaller)->EnergyWirePacket{prepare_input_identity(job,caller);let hour_index = job.hour_index as u64;job.start_wire(EnergyWireKind::Checkpoint,hour_index,JobPayloadStream::CheckpointState).expect("checkpoint preflight");for _ in 0..1_000_000{if caller.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|Ok(job.step_wire_build(cx))).unwrap().expect("original checkpoint fragment"){return job.wire_ready.take().expect("sealed original checkpoint")}}panic!("original checkpoint did not seal")}
fn retained_test_packet(_operation:Operation,identity:EnergyWireIdentity,bytes:&[u8],caller:&mut OriginalEnergyCaller)->EnergyWirePacket{
 use semio_framework_job_payload::{JobPayloadPageSource,RetainedPayloadBuilder,JOB_PAYLOAD_PAGE_BYTES};
 let mut builder:Option<Box<RetainedPayloadBuilder>>=None;let mut preborn:Option<JobPayloadPageSource>=None;let mut admitted=false;let mut payload=None;let mut written=false;
 for _ in 0..4096{
  caller.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|{
   if builder.is_none(){let turn=RetainedPayloadBuilder::admit_boxed(JobPayloadStream::CheckpointState,&mut builder,&*cx);semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(())}
   let b=builder.as_mut().unwrap();
   if b.is_initialized()&&!admitted{let turn=JobPayloadPageSource::admit(JOB_PAYLOAD_PAGE_BYTES,cx.retained_grant());let turn=semio_framework_value::RetainedWorkOutcome{work:turn.work,result:turn.result.map(|page|match page{Some((page,progress))=>{preborn=Some(page);admitted=true;RetainedCloneStep::Complete(progress)}None=>RetainedCloneStep::Progress(Default::default())})};semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(())}
   let (turn,writing)=if !b.is_initialized(){(b.advance_initialization(&*cx),false)}
    else if preborn.is_some(){(b.accept_original_page(&mut preborn,cx),false)}
    else if !written&&b.staged_page_len().is_none(){(b.begin_staged_page_funded(cx),false)}
    else if !written{(b.write_staged_source_funded(cx,bytes),true)}
    else if b.staged_page_len().is_some(){(b.commit_staged_page_funded(cx),false)}
    else if b.published().is_none(){(b.seal(&*cx),false)}
    else{(b.take_finished(&mut payload,cx.retained_grant()),false)};
   let step=semio_framework_job::receive_original_retained_work(cx,turn)?;
   if writing&&matches!(step,RetainedCloneStep::Complete(_)){written=true;}
   Ok(())
  }).expect("same original checkpoint page binding and retained sealed candidate");
  if payload.is_some(){break;}
 }
 assert!(admitted&&preborn.is_none());
 EnergyWirePacket{kind:EnergyWireKind::Checkpoint,identity,payload:payload.expect("sealed original checkpoint payload"),preview:None,reservation:None}
}
fn step_restore(job:&mut EnergyRestoreJob,caller:&mut OriginalEnergyCaller)->Result<bool,EnergyWireRejection>{caller.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|Ok(job.step(cx))).expect("original restore source turn")}
fn finish_restore(job:EnergyRestoreJob,caller:&mut OriginalEnergyCaller)->Result<EnergyJob,EnergyRestoreJob>{let mut input=Some(job);let mut output=None;let copied_bytes=std::mem::size_of::<EnergyRestoreJob>()+std::mem::size_of::<EnergyJob>();for _ in 0..4096{caller.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copied_bytes||grant.maximum_depth==0{return Ok(())}output=Some(input.take().unwrap().finish(cx));cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()})?;Ok(())}).expect("original install retains candidate before receipt acceptance");if let Some(output)=output.take(){return output}}panic!("original install remained pending")}
fn close_restore(job:&mut EnergyRestoreJob,caller:&mut OriginalEnergyCaller){for _ in 0..1_000_000{if job.terminal_is_empty(){return}caller.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|cx.with_original_retirement(|cx|job.close_step(cx))).expect("same original restore close");}panic!("original restore close remained pending")}
fn close_rejected(job:&mut EnergyCheckpointRejected,caller:&mut OriginalEnergyCaller){for _ in 0..1_000_000{if job.terminal_is_empty(){return}let demand=job.close_demands().unwrap();caller.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|{crate::retirement::energy_effect_step(cx,demand,|effect|job.close_step(effect).map(|step|RetainedCloneStep::Progress(step.progress())))?;Ok(())}).expect("same original rejected restore close");}panic!("original rejected restore remained pending")}
fn drive_energy_job_with_fuel(mut job:EnergyJob,caller:&mut OriginalEnergyCaller,fuel:u64)->(EnergyJob,Vec<EnergyJobPreview>,usize,Vec<u8>,std::time::Duration){let generation=job.operation().generation;let mut previews=Vec::new();let mut checkpoints=0;let mut worst=std::time::Duration::ZERO;let mut completed_bytes=None;for _ in 0..1_000_000{let start=Instant::now();let observed=seen_step(&mut job,caller,ENERGY_BATCH_GRANT,fuel,u64::MAX).unwrap();worst=worst.max(start.elapsed());if let Some(mut lease)=job.take_commit_packet(generation).unwrap(){completed_bytes=Some(page_bytes(&lease.packet().payload));caller.close_packet(lease.packet_mut());let mut lease=Some(lease);caller.acknowledge(&mut job,&mut lease,EnergyWireKind::Commit);}match observed{Seen::Preview=>{let mut packet=job.take_preview_packet(generation).unwrap().unwrap();previews.push(packet.preview().unwrap().clone());caller.close_packet(&mut packet);},Seen::Checkpoint=>{let mut lease=job.take_checkpoint_packet(generation).unwrap().unwrap();caller.close_packet(lease.packet_mut());let mut lease=Some(lease);caller.acknowledge(&mut job,&mut lease,EnergyWireKind::Checkpoint);checkpoints+=1;},Seen::Complete(bytes)=>{caller.close_job(&mut job);return(job,previews,checkpoints,completed_bytes.unwrap_or(bytes),worst)},Seen::Yield=>{},other=>panic!("original energy replay ended with {other:?}")}}panic!("native original replay remained pending")}
fn payload_bytes(mut payload:RetainedJobPayload,caller:&mut OriginalEnergyCaller)->Vec<u8>{let bytes=(0..payload.page_count()).flat_map(|i|payload.page(i).unwrap().iter().copied()).collect();while !payload.terminal_is_empty(){let demand=payload.retirement_demands().unwrap();caller.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|{crate::retirement::energy_effect_step(cx,demand,|effect|payload.close_step(effect).result)?;Ok(())}).unwrap();}bytes}

#[test]
fn p7c2_wire_schema_maximum_plus_one_and_exact_restore_owner() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(91), Generation(7), 0x55aa);let mut caller=OriginalEnergyCaller::new(operation.operation,operation.generation);
    let mut source = EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("source admission");
    let packet = build_checkpoint_packet(&mut source,&mut caller);
    assert_eq!(packet.payload.len(), ENERGY_CHECKPOINT_BYTES);
    assert_eq!(packet.payload.page_count(), 1);
    let model = test_model_single_zone();
    let config = SimulationConfig::default();
    let pointer = model.zones.as_ptr();
    let census = EnergyNumericalCensus::observe(&model, &config).expect("restore census");
    let mut maximum = EnergyNumericalBounds::default().0;
    maximum.zones = census.zones - 1;
    let rejected = EnergyRestoreJob::admit(operation, model, config, packet, EnergyNumericalBounds(maximum)).expect_err("zone MAX+1 rejects before restore mount");
    assert_eq!(rejected.model.zones.as_ptr(), pointer);
    assert_eq!(rejected.reason, EnergyCheckpointRejectionReason::Numerical(EnergyNumericalDimension::Zones));
    let restore = rejected.retry(EnergyNumericalBounds::default()).expect("exact packet and Model+Config retry");
    drop(restore);
    let mut recovered = EnergyRestoreJob::recover_abandoned(operation).expect("drop requeues exact restore authority");
    for _ in 0..4 {

        let _ = step_restore(&mut recovered,&mut caller).expect("field decode");
    }
    drop(recovered);
    assert!(EnergyRestoreJob::recover_abandoned(Operation { generation: Generation(8), ..operation }).is_none());
    let mut recovered = EnergyRestoreJob::recover_abandoned(operation).expect("same generation recovers once");
    for _ in 0..1_000_000 {

        if step_restore(&mut recovered,&mut caller).expect("restore rebuild") {
            break;
        }
    }

    let mut restored = finish_restore(recovered,&mut caller).expect("restored authority");
    caller.close_job(&mut restored);
    caller.close_job(&mut source);
caller.finish();}

#[test]
fn p7c2_live_schema_mutations_reject_before_restore_mount() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(94), Generation(12), 0xdead);let mut caller=OriginalEnergyCaller::new(operation.operation,operation.generation);
    let mut source = EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("source admission");
    let packet = build_checkpoint_packet(&mut source,&mut caller);
    let identity = packet.identity;
    let baseline = payload_bytes(packet.payload,&mut caller);
    let mutations: [fn(&mut Vec<u8>); 8] = [
        |bytes| bytes[0] ^= 0xff,
        |bytes| bytes[8] = bytes[8].wrapping_add(1),
        |bytes| bytes[10] = 0xff,
        |bytes| bytes[32] = bytes[32].wrapping_add(1),
        |bytes| bytes[56] = bytes[56].wrapping_add(1),
        |bytes| bytes[64] = bytes[64].wrapping_add(1),
        |bytes| bytes[72] = 2,
        |bytes| bytes[76] = 2,
    ];
    for mutate in mutations {
        let mut bytes = baseline.clone();
        mutate(&mut bytes);
        let packet = retained_test_packet(operation, identity, &bytes,&mut caller);
        let mut rejected = EnergyRestoreJob::admit(operation, test_model_single_zone(), SimulationConfig::default(), packet, EnergyNumericalBounds::default()).expect_err("hostile header/cap mutation");
        close_rejected(&mut rejected,&mut caller);
    }
    let mut trailing = baseline.clone();
    trailing.push(0);
    let packet = retained_test_packet(operation, identity, &trailing,&mut caller);
    let mut rejected = EnergyRestoreJob::admit(operation, test_model_single_zone(), SimulationConfig::default(), packet, EnergyNumericalBounds::default()).expect_err("trailing byte mutation");
    close_rejected(&mut rejected,&mut caller);
    let mut ignored_digest = baseline;
    ignored_digest[156] ^= 0x80;
    let packet = retained_test_packet(operation, identity, &ignored_digest,&mut caller);
    let mut restore = EnergyRestoreJob::admit(operation, test_model_single_zone(), SimulationConfig::default(), packet, EnergyNumericalBounds::default()).expect("digest mutation passes bounded header admission");
    for _ in 0..64 {

        assert!(!step_restore(&mut restore,&mut caller).expect("digest mutation remains retained while replay proves mismatch"));
    }
    assert!(!restore.ready, "decoded numerical digest cannot be ignored by fresh-job restore");close_restore(&mut restore,&mut caller);
    for offset in [132usize, 140, 148] {
        let mut ignored_count = ignored_digest.clone();
        ignored_count[156] ^= 0x80;
        ignored_count[offset] = 1;
        let packet = retained_test_packet(operation, identity, &ignored_count,&mut caller);
        let mut restore = EnergyRestoreJob::admit(operation, test_model_single_zone(), SimulationConfig::default(), packet, EnergyNumericalBounds::default()).expect("under-cap decoded count mutation passes bounded header admission");
        for _ in 0..64 {

            assert!(!step_restore(&mut restore,&mut caller).expect("decoded count remains retained while replay proves mismatch"));
        }
        assert!(!restore.ready, "decoded table/history count cannot be cap-checked then discarded");close_restore(&mut restore,&mut caller);
    }
    caller.close_job(&mut source);
caller.finish();}

#[test]
fn p7c2_restore_stale_step_and_install_preserve_exact_replay_authority() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(95), Generation(14), 0xbeef);let mut foreign_caller=OriginalEnergyCaller::new(operation.operation,Generation(operation.generation.0+1));let mut caller=OriginalEnergyCaller::new(operation.operation,operation.generation);
    let mut source = EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("source admission");
    let packet = build_checkpoint_packet(&mut source,&mut caller);
    let mut restore = EnergyRestoreJob::admit(operation, test_model_single_zone(), SimulationConfig::default(), packet, EnergyNumericalBounds::default()).expect("restore admission");

    assert_eq!(step_restore(&mut restore,&mut foreign_caller), Err(EnergyWireRejection::Identity));
    assert_eq!(restore.field, 0);
    for _ in 0..1_000_000 {

        if step_restore(&mut restore,&mut caller).expect("bounded replay step") {
            break;
        }
    }
    assert!(restore.ready);

    let restore = finish_restore(restore,&mut foreign_caller).expect_err("stale install retains exact replay authority");

    let mut restored = finish_restore(restore,&mut caller).expect("fresh generation installs exact replay authority");
    caller.close_job(&mut restored);
    caller.close_job(&mut source);
foreign_caller.finish();caller.finish();}

#[test]
fn p7c2_restored_commit_bytes_match_one_and_four_fuel_chronology() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let operation = Operation::new(allocate_operation_id(), RevisionId(93), Generation(9), 777);let mut caller=OriginalEnergyCaller::new(operation.operation,operation.generation);
    let mut original = EnergyJob::new(operation, model.clone(), config.clone()).expect("original admission");
    let mut checkpoint_turns = 0usize;
    let packet = loop {
        checkpoint_turns += 1;
        if checkpoint_turns > 100_000 { caller.close_job(&mut original); caller.finish(); panic!("one-fuel checkpoint must make finite progress"); }
        match seen_step(&mut original,&mut caller,ENERGY_BATCH_GRANT,1,u64::MAX).expect("same original replay numerical turn") {
            Seen::Preview => {
                let mut packet = original.take_preview_packet(operation.generation).expect("fresh preview").expect("preview packet");
                caller.close_packet(&mut packet);
            }
            Seen::Checkpoint => {
                let packet = build_checkpoint_packet(&mut original,&mut caller);
                let mut lease = original.take_checkpoint_packet(operation.generation).expect("fresh checkpoint").expect("checkpoint lease");
                caller.close_packet(lease.packet_mut());
                let mut lease=Some(lease);caller.acknowledge(&mut original,&mut lease,EnergyWireKind::Checkpoint);
                break packet;
            }
            Seen::Yield => {}
            other => panic!("checkpoint expected before terminal: {other:?}"),
        }
    };
    let mut restore = EnergyRestoreJob::admit(operation, model, config, packet, EnergyNumericalBounds::default()).expect("restore admission");
    for _ in 0..100_000 {

        if step_restore(&mut restore,&mut caller).expect("restore field/rebuild") {
            break;
        }
    }

    let restored = finish_restore(restore,&mut caller).expect("restore finish");
    let (_, _, _, original_bytes, _) = drive_energy_job_with_fuel(original,&mut caller,1);
    let (_, _, _, restored_bytes, _) = drive_energy_job_with_fuel(restored,&mut caller,4);
    assert_eq!(restored_bytes, original_bytes);
caller.finish();}

use semio_s_plugin_energy_engine_site as site;
use site::WeatherRecord;
/// 🧷️ The same model and numerical census cannot admit foreign weather/calendar/run-year checkpoint authority.
#[test]
fn weather_checkpoint_rejects_foreign_config_and_preserves_same_model_authority(){
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../📍️site/📅️chronology/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let records:Vec<WeatherRecord>=serde_json::from_value(fixture["cases"][0]["records"].clone()).unwrap();let model=test_model_single_zone();let config=SimulationConfig{run_period_year:2026,run_period_start_month:1,run_period_start_day:15,run_period_end_month:1,run_period_end_day:16,warmup_days:0,weather:Some(site::WeatherData{calendar:site::WeatherCalendar::ActualDates,location:"authored48".into(),latitude_deg:52.37,longitude_deg:9.74,elevation_m:55.0,time_zone_hours:1.0,records}),..Default::default()};
 let operation=Operation::new(allocate_operation_id(),RevisionId(194),Generation(22),0xa11c);let mut caller=OriginalEnergyCaller::new(operation.operation,operation.generation);let mut original=EnergyJob::new(operation,model.clone(),config.clone()).unwrap();let packet=build_checkpoint_packet(&mut original,&mut caller);let identity=packet.identity;let baseline=payload_bytes(packet.payload,&mut caller);
 for row in fixture["authorityChanges"].as_array().unwrap(){let mut foreign=config.clone();match row["id"].as_str().unwrap(){"weather-record-value"=>foreign.weather.as_mut().unwrap().records[0].dry_bulb_c=1.25,"weather-calendar"=>foreign.weather.as_mut().unwrap().calendar=site::WeatherCalendar::TypicalYear,"run-period-year"=>foreign.run_period_year=2027,_=>panic!("unknown authored authority probe")};assert_ne!(foreign,config);assert_eq!(EnergyNumericalCensus::observe(&model,&foreign),EnergyNumericalCensus::observe(&model,&config));let packet=retained_test_packet(operation,identity,&baseline,&mut caller);match EnergyRestoreJob::admit(operation,model.clone(),foreign,packet,EnergyNumericalBounds::default()){Err(mut rejected)=>{close_rejected(&mut rejected,&mut caller);},Ok(mut restore)=>{let mut sequence=0;let mut ready=false;let mut failure=None;for _ in 0..1_000_000{let mut receipt=RetainedCloneProgress::default();match step_restore(&mut restore,&mut caller){Ok(true)=>{ready=true;break;},Ok(false)=>{},Err(error)=>{failure=Some(error);break;}}}close_restore(&mut restore,&mut caller);assert!(!ready,"foreign input config mounted same-model checkpoint: {}",row["id"]);assert_eq!(failure,Some(EnergyWireRejection::Identity),"full original input hash must actually reject the authored change");}}}
 let packet=retained_test_packet(operation,identity,&baseline,&mut caller);let mut same=EnergyRestoreJob::admit(operation,model.clone(),config.clone(),packet,EnergyNumericalBounds::default()).unwrap();let mut sequence=0;let mut ready=false;for _ in 0..1_000_000{let mut receipt=RetainedCloneProgress::default();if step_restore(&mut same,&mut caller).unwrap(){ready=true;break;}}assert!(ready,"equal-valued independently admitted original roots must restore");close_restore(&mut same,&mut caller);
 caller.close_job(&mut original);
caller.finish();}


/// ♻️ Cancelling a wire build mid-page retires the boxed payload builder only through funded close steps, and the box release is itself paid.
#[test]
fn cancelling_a_wire_build_mid_page_funds_the_whole_builder_release() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(92), Generation(7), 0x55ab);
    let mut caller = OriginalEnergyCaller::new(operation.operation, operation.generation);
    let mut job = EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("source admission");
    prepare_input_identity(&mut job, &mut caller);
    let hour_index = job.hour_index as u64;
    job.start_wire(EnergyWireKind::Checkpoint, hour_index, JobPayloadStream::CheckpointState).expect("checkpoint preflight");
    for _ in 0..4 {
        caller.turn(ENERGY_BATCH_GRANT, 1, u64::MAX, |cx| Ok(job.step_wire_build(cx))).unwrap().expect("a build turn");
    }
    assert!(job.wire_build.as_ref().is_some_and(|build| build.builder.as_ref().is_some_and(|builder| !builder.terminal_is_empty())), "the build is mid-flight");
    job.begin_close();
    let mut released = 0usize;
    let mut turns = 0usize;
    while !job.terminal_is_empty() {
        turns += 1;
        assert!(turns < 1_000_000, "finite close");
        caller.turn(ENERGY_BATCH_GRANT, 64, u64::MAX, |cx| cx.with_original_retirement(|cx| {
            let step = job.close_step(cx)?;
            released += step.progress().released_bytes;
            Ok(step)
        })).expect("funded builder close");
    }
    assert!(job.terminal_is_empty(), "a terminal job holds neither a wire build nor a retiring builder");
    assert!(released >= std::mem::size_of::<semio_framework_job_payload::RetainedPayloadBuilder>(), "the box release is paid: {released}");
    caller.finish();
}
