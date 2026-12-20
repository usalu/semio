//! 🌬️ Complete DIN16798 physical entities borrowed before native typed construction.
use crate::sqlite::snapshot::*;
use semio_framework_dsl_record::{RecordValue as R, FieldValue as F};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_s_artifact_norm_contract::sqlite_native as n;
use semio_s_artifact_norm_contract::sqlite_native::Column::*;
fn unoccupied(zone:&R)->Result<Option<&R>,ValueError>{
 match n::field(zone,21)? { F::Absent=>Ok(None), value=>n::record(value).map(Some) }
}
fn hourly(zone:&R)->Result<Option<&R>,ValueError>{match n::field(zone,22)?{F::Absent=>Ok(None),value=>n::record(value).map(Some)}}
fn local(zone:&R)->Result<Option<&R>,ValueError>{match n::field(zone,23)?{F::Absent=>Ok(None),value=>n::record(value).map(Some)}}
const LOCAL_KINDS:&[&str]=&["headAirTemperatureC","ankleAirTemperatureC","floorSurfaceTemperatureC","warmCeilingAsymmetryK","coolWallAsymmetryK","coolCeilingAsymmetryK","warmWallAsymmetryK"];
fn write(root:&R,out:&mut RowWriter<'_,'_>)->Result<(),ValueError>{
 let d=n::cells(root,[Enumeration(0,&["En","De"]),Real(1),Real(2),Real(5),Real(6),Real(7),Real(8),Real(9)])?;
 out.insert_key_float("din16798_document",1,&d,DOCUMENT_FLOATS)?;
 if let F::Absent=n::field(root,10)? {} else { let e=n::record(n::field(root,10)?)?; out.insert_key_float("din16798_envelope_pressure_test",1,&n::cells(e,[Real(0),Real(1),Real(2),Real(3),Text(4)])?,PRESSURE_FLOATS)?; }
 if let F::Absent=n::field(root,11)? {} else { let e=n::record(n::field(root,11)?)?; out.insert_key_float("din16798_site_wind",1,&n::cells(e,[Real(0),Real(1),Real(2),Real(3),Real(4),Text(5),Text(6)])?,WIND_FLOATS)?; }
 if let F::Absent=n::field(root,12)? {} else { let e=n::record(n::field(root,12)?)?; out.insert_key_float("din16798_steady_pressure",1,&n::cells(e,[Text(0),Real(1),Real(2),Real(3),Real(4),Real(5),Real(6),Text(8),Text(9)])?,STEADY_FLOATS)?; for(index,value) in n::list(n::field(e,7)?)?.iter().enumerate() { n::entity(out,"din16798_steady_pressure_path",1,index,&n::cells(n::record(value)?,[Text(0),Enumeration(1,&["envelopeLeakage","vent","window"]),Real(2),Real(3),Real(4),Real(5),Text(6)])?,PATH_FLOATS)?; } }
 for(index,value)in n::list(n::field(root,3)?)?.iter().enumerate(){let r=n::record(value)?;let c=n::cells(r,[Text(0),Text(1),Text(2),Real(3),Unsigned(4,u32::MAX as u64),Text(5),Text(6),Text(7),Real(8),Real(9),Real(10),Real(11),Real(12),Real(13),Real(14),Real(15),Real(16),Real(17),Real(18),Text(19),Text(20)])?;
 let id=out.insert_float("din16798_zone",&[Cell::Integer(1),n::ordinal(index)?,c[0],c[1],c[2],c[3],c[4],c[5],c[6],c[7],c[8],c[9],c[10],c[11],c[12],c[13],c[14],c[15],c[16],c[17],c[18],c[19],c[20]],ZONE_FLOATS)?;
 if let Some(u)=unoccupied(r)?{
  out.insert_key_float("din16798_unoccupied_ventilation",id,&n::cells(u,[
   Enumeration(0,UNOCCUPIED_OPERATIONS),Real(1),Real(2),Real(3),Real(4),Real(5),
  ])?,UNOCCUPIED_FLOATS)?;
 }
 if let Some(e)=local(r)?{
  out.insert_key_float("din16798_local_thermal_comfort",id,&n::cells(e,[Text(0)])?,&[])?;
  for (index,kind) in LOCAL_KINDS.iter().enumerate(){let value=n::field(e,(index+1) as u16)?;if !matches!(value,F::Absent){out.insert_float("din16798_local_thermal_measurement",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(n::real(value)?)],LOCAL_FLOATS)?;}}
 }
 if let Some(e)=hourly(r)?{
  let samples=n::list(n::field(e,7)?)?;if samples.len()!=HOURS{return Err(invalid("DIN16798 hourly comfort requires 8760 samples"));}
  out.insert_key_float("din16798_hourly_comfort",id,&n::cells(e,[Text(0),Text(1),Text(2),Text(5),Boolean(3),Boolean(6),Real(4)])?,COMFORT_FLOATS)?;
  for(index,sample)in samples.iter().enumerate(){n::entity(out,"din16798_hourly_comfort_sample",id,index,&n::cells(n::record(sample)?,[Real(0),Real(1),Real(2)])?,SAMPLE_FLOATS)?;}
 }
 }
 for(index,value)in n::list(n::field(root,4)?)?.iter().enumerate(){let r=n::record(value)?;let c=n::cells(r,[Text(0),Text(1),Text(2),Real(3),Unsigned(4,u8::MAX as u64),Real(5),Text(6),Text(7),Unsigned(8,u32::MAX as u64),Real(9),Real(10),Real(11),Real(12),Text(13),Real(14),Real(15),Real(16)])?;
 let id=out.insert_float("din16798_vent_system",&[Cell::Integer(1),n::ordinal(index)?,c[0],c[1],c[2],c[3],c[4],c[5],c[6],c[7],c[8],c[9],c[10],c[11],c[12],c[13],c[14],c[15],c[16]],SYSTEM_FLOATS)?;
 if let F::Absent=n::field(r,17)?{}else{let e=n::record(n::field(r,17)?)?;let cells=n::cells(e,[Text(0),Text(1),Text(2),Text(3),Text(4),Text(5),Text(6),Text(7),Text(8),Text(9),Text(11),Text(13),Text(14),Text(15),Text(16)])?;if let (Cell::Text(original),Cell::Text(alterations))=(cells[0],cells[1]){inspection_states(original,alterations)?;}out.insert_key_float("din16798_inspection_evidence",id,&cells,&[])?;
  for(index,kind) in [(10,"supply"),(12,"extract"),(17,"fanPower")] { let value=n::field(e,index)?;if !matches!(value,F::Absent){out.insert_float("din16798_inspection_airflow",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(n::real(value)?)],MEASUREMENT_FLOATS)?;} }
  for(index,kind) in [(18,"fanPowerReference"),(19,"filterFindings")] { let value=n::field(e,index)?;if !matches!(value,F::Absent){out.insert_float("din16798_inspection_optional_text",&[Cell::Integer(id),Cell::Text(kind),Cell::Text(n::text(value)?)],&[])?;} }
 }
 if let F::Absent=n::field(r,18)?{}else{let e=n::record(n::field(r,18)?)?;out.insert_key_float("din16798_monthly_fan_evidence",id,&n::cells(e,[Text(0),Text(1),Unsigned(2,u32::MAX as u64)])?,&[])?;for(index,kind)in MONTHLY_KINDS.iter().enumerate(){let value=n::field(e,(index+3) as u16)?;if !matches!(value,F::Absent){out.insert_float("din16798_monthly_fan_measurement",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(n::real(value)?)],MEASUREMENT_FLOATS)?;}}}
 }Ok(())
}
/// 🛂️ Complete semantic census under the original native archive limits.
pub fn admit(root:&R,native:&mut NativeDecodeControl<'_>,limits:store::sqlite_snapshot::SqliteDatabaseLimits)->Result<(),ValueError>{
 let zones=n::list(n::field(root,3)?)?;
 let mut rows=n::add(n::add(1,zones.len())?,n::list(n::field(root,4)?)?.len())?;
 for zone in zones {
  let zone=n::record(zone)?;if unoccupied(zone)?.is_some(){rows=n::add(rows,1)?;}if let Some(e)=local(zone)?{rows=n::add(rows,1)?;for index in 1..=7 {if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}if let Some(e)=hourly(zone)?{rows=n::add(n::add(rows,1)?,n::list(n::field(e,7)?)?.len())?;}
 }
 for system in n::list(n::field(root,4)?)?{let system=n::record(system)?;if !matches!(n::field(system,17)?,F::Absent){let e=n::record(n::field(system,17)?)?;rows=n::add(rows,1)?;for index in [10,12,17,18,19]{if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}if !matches!(n::field(system,18)?,F::Absent){let e=n::record(n::field(system,18)?)?;rows=n::add(rows,1)?;for index in 3..=17{if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}}
 n::admit(root,native,limits,Din16798Snapshot::SQLITE_SCHEMA,13,48,rows,write)
}
