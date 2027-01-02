//! 🧪️ Actual registry replies, canonical EPW packs and independent CSV values drive original weather capture.
use super::*;
use pack::snapshot::ArtifactPack;
use semio_plugin_actor_host::requests::RequestRegistry;
use semio_framework::kernel::{Effect,RequestId};
use semio_s_plugin_energy_engine_sim::testing::OriginalEnergyCaller;
use semio_framework_job::{OperationId,Generation};
use semio_framework_value::ErasedSnapshotRetirement;

pub(super) fn retire_controlled<T: RetireOwned>(owner: &mut ControlledRetirement<T>, caller: &mut OriginalEnergyCaller) {
 let grant=crate::sim::ENERGY_BATCH_GRANT;
 for _ in 0..1_000_000 {
  if owner.terminal_is_empty() { break; }
  caller.turn(grant,8192,u64::MAX,|cx|cx.with_original_retirement(|cx| {
   let demand=owner.next_demand(4096)?;
   if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
   let birth=owner.requires_original_birth();
   if !birth && !owner.requires_original_control() {
    semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(4096,effect))?;
    return Ok(());
   }
   let source_grant=cx.retained_grant();
   let Some((poll,performed))=cx.with_original_source_effect(source_grant,|cx,effect| {
    cx.with_native_retirement(|native|native.with_original_close(|loan| {
     Ok(if birth { owner.close_original_birth_step(loan,source_grant) } else { owner.close_original_step(loan,4096,effect) })
    }))
   })? else { return Ok(()); };
   let turn=match poll {
    Ok(RetainedWorkPoll::Complete(turn))=>turn,
    Ok(RetainedWorkPoll::Pending { work })=>RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(Default::default())),work },
    Err(error)=>{cx.consume_work(performed);return Err(error.into());}
   };
   semio_framework_job::receive_original_retained_work(cx,turn)?;
   Ok(())
  })).expect("original weather fixture retirement");
 }
 assert!(owner.terminal_is_empty(),"weather fixture retirement did not settle");
}


static ANNUAL:std::sync::LazyLock<&'static str>=std::sync::LazyLock::new(||semio_framework_test_fixtures::fixture_text!("../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw"));
static EPW:std::sync::LazyLock<&'static str>=std::sync::LazyLock::new(||semio_framework_test_fixtures::fixture_text!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🖼️assets/🎬️demo/🧪️example/🌦️.epw"));

#[test]
fn linked_weather_uses_original_pack_and_matches_independent_csv_for_two_sources(){ capture_sources(*EPW,&[0.0,20.0],24); }

#[test]
fn annual_linked_weather_decodes_under_original_one_mib_birth_grants(){ capture_sources(*ANNUAL,&[0.0],8760); }

#[test]
fn portable_station_preview_handles_page_splits_and_invalid_headers(){
 let link=store::ArtifactLink{target:semio_framework_artifact_reference::ArtifactRef::parse_uri("linked-denver!s.stdio.epw@energyplus/*").unwrap(),pin:store::LinkPin::Checkpoint{id:"checkpoint".into()},role:"weather".into()};
 let mut text=semio_framework_value::paged::PagedUtf8::default();for piece in ["LOC", "ATION,Zü", "rich,ZH,CHE,source,066700,47.38,8.56,1,426\n"]{text.try_push_str(piece).unwrap();}
 let mut capture=crate::snapshot::portable_weather::PortableWeather{link,source:text};assert_eq!(portable::portable_station_name(&capture).as_deref(),Some("Zürich"));
 capture.source=semio_framework_value::paged::PagedUtf8::try_from_str("LOCATION,short").unwrap();assert_eq!(portable::portable_station_name(&capture),None);
 capture.source=semio_framework_value::paged::PagedUtf8::try_from_str(&format!("LOCATION,{}", "x".repeat(4097))).unwrap();assert_eq!(portable::portable_station_name(&capture),None);
}

#[test]
fn portable_annual_source_is_funded_and_matches_the_csv_and_epw_oracles(){
 let text=*ANNUAL;
 let capture=crate::snapshot::portable_weather::PortableWeather{link:store::ArtifactLink{target:semio_framework_artifact_reference::ArtifactRef::parse_uri("linked-denver!s.stdio.epw@energyplus/*").unwrap(),pin:store::LinkPin::Checkpoint{id:"checkpoint".into()},role:"weather".into()},source:semio_framework_value::paged::PagedUtf8::try_from_str(text).unwrap()};
 let expected=semio_s_plugin_energy_epw::parse(text).unwrap();
 let independent:Vec<f64>=csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(text.as_bytes()).records().skip(8).map(|row|row.unwrap()[6].parse().unwrap()).collect();
 let mut source=portable::PortableWeather::new();let mut original=OriginalEnergyCaller::new(OperationId(711),Generation(1));let grant=crate::sim::ENERGY_BATCH_GRANT;let mut output=None;
 for _ in 0..1_000_000{if original.turn(grant,32,u64::MAX,|cx|{for _ in 0..32{if cx.should_yield(){break}if source.step(cx,&capture,&mut output)?{return Ok(true)}}Ok(false)}).unwrap(){break}}
 let actual=output.as_ref().expect("portable annual source must complete");assert_eq!(actual,&expected);assert_eq!(actual.records.iter().map(|row|row.dry_bulb_c).collect::<Vec<_>>(),independent);assert_eq!(source.progress(),(text.len() as u64,8760));
 for _ in 0..1_000_000{if source.terminal_is_empty(){break}original.turn(grant,32,u64::MAX,|cx|cx.with_original_retirement(|cx|source.close_step(cx))).unwrap();}assert!(source.terminal_is_empty());
 let mut retained=ControlledRetirement::new((output.take(),capture)).ok().unwrap();retire_controlled(&mut retained,&mut original);original.finish();
}

fn capture_sources(text:&str,offsets:&[f64],records:usize){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let expected:Vec<f64>=csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(text.as_bytes()).records().skip(8).map(|row|row.unwrap()[6].parse().unwrap()).collect();
 let mut digests=Vec::new();
 for &offset in offsets {
  let mut epw=semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw(text).unwrap();
  for row in &mut epw.records { row.dry_bulb_temp=(row.dry_bulb_temp.parse::<f64>().unwrap()+offset).to_string(); }
  let bytes=epw.encode_pack();
  let pointer=bytes.as_ptr();
  let digest=semio_framework_hash::Sha256::digest(&bytes);
  let registry=RequestRegistry::new();
  let port=ToolRunJobPort::default();
  let receiver=registry.for_instance(71).request_retained(port.request_waker(),|req|Effect::LinkResolve{req,link:"captured-weather".into()}).unwrap();
  assert!(matches!(&registry.drain()[0],Effect::LinkResolve{req,link}if req.0==1&&link=="captured-weather"));
  let mut source=LinkedWeather::new(receiver,port);
  let mut original=OriginalEnergyCaller::new(OperationId(710),Generation(1));
  let grant=crate::sim::ENERGY_BATCH_GRANT;
  let mut output=None;
  original.turn(grant,1,u64::MAX,|cx|source.step(cx,&mut output)).unwrap();
  assert!(output.is_none());
  let mut reply=Some(Ok(bytes));
  assert!(registry.resolve_original(RequestId(1),&mut reply).is_ok());
  assert!(reply.is_none());
  registry.release_completed(RequestId(1));
  for _ in 0..law["maximumTurns"].as_u64().unwrap(){
   if original.turn(grant,32,u64::MAX,|cx|{
    for _ in 0..32 {if cx.should_yield(){break;}if source.step(cx,&mut output)?{return Ok(true);}}
    Ok(false)
   }).unwrap(){break;}
  }
  let result=output.as_ref().expect("the actual linked weather source must complete");
  assert_eq!(result.records.len(),records);
  assert_eq!(source.owned.wire.as_ref().unwrap().as_ptr(),pointer);
  assert_eq!(source.digest,Some(digest));
  assert_eq!(result.records.iter().map(|row|row.dry_bulb_c).collect::<Vec<_>>(),expected.iter().map(|value|value+offset).collect::<Vec<_>>());
  assert!(!result.location.is_empty());
  digests.push(source.digest.unwrap());
  for _ in 0..law["maximumTurns"].as_u64().unwrap(){if source.terminal_is_empty(){break;}original.turn(grant,32,u64::MAX,|cx|cx.with_original_retirement(|cx|source.close_step(cx))).unwrap();}
  assert!(source.terminal_is_empty());
  drop(source);
  let mut result=ControlledRetirement::new(output.take()).ok().unwrap();
  retire_controlled(&mut result,&mut original);
  drop(result);
  original.finish();
 }
 if digests.len()>1 { assert_ne!(digests[0],digests[1]); }
}
