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
/// 📏️ Native record index and SQL kind of every optional inspection measurement row.
const INSPECTION_MEASUREMENTS:&[(u16,&str)]=&[(10,"supply"),(12,"extract"),(17,"fanPower"),(24,"ahuPressureBeforePa"),(25,"ahuPressureAfterPa"),(26,"filterPressureBeforePa"),(27,"filterPressureAfterPa"),(91,"coolingSpecificLoadWm2"),(92,"coolingSpecificCapacityWm2")];
/// 🔤️ Native record index, SQL kind and closed vocabulary of every optional inspection text row.
const INSPECTION_TEXTS:&[(u16,&str,Option<&[&str]>)]=&[(18,"fanPowerReference",None),(19,"filterFindings",None),(20,"fanPerformanceTestReference",None),(21,"onSiteInspectedScope",None),(23,"onSiteSamplingReference",None),(28,"method1PressureTestReference",None),(29,"heatExchangerState",Some(crate::ObservationState::NAMES)),(30,"heatExchangerScope",None),(31,"heatExchangerCondition",None),(32,"heatExchangerCleanliness",None),(33,"heatExchangerReference",None),(34,"filterServiceFrequency",None),(35,"filterTimeSinceService",None),(36,"filterRecordComparison",None),(37,"filterServiceReference",None),(38,"airTerminalScope",None),(39,"airTerminalCleanliness",None),(40,"airTerminalFunction",None),(41,"airTerminalAdequacy",None),(42,"airDeliveryOccupantConcerns",None),(43,"airTerminalReference",None),(44,"inspectionMethod",Some(crate::InspectionMethod::NAMES)),(45,"filterGaugeStatus",Some(crate::ObservationState::NAMES)),(46,"filterGaugeFindings",None),(47,"filterWarningStatus",Some(crate::ObservationState::NAMES)),(48,"filterWarningFindings",None),(49,"filterMonitoringReference",None),(50,"gasMitigationState",Some(crate::ObservationState::NAMES)),(51,"gasMitigationOperation",Some(crate::GasMitigationOperation::NAMES)),(52,"gasMitigationScope",None),(53,"gasMitigationReference",None),(54,"documentationDeficiencies",None),(55,"documentationSitePriorities",None),(56,"documentationAsBuiltComparison",None),(57,"documentationReviewReference",None),(58,"ductworkState",Some(crate::ObservationState::NAMES)),(59,"ductworkScope",None),(60,"ductworkCondition",None),(61,"ductworkIntegrity",None),(62,"ductworkCleanliness",None),(63,"ductworkReference",None),(64,"noiseObservationState",Some(crate::ObservationState::NAMES)),(65,"noiseObservationScope",None),(66,"noiseProbableCause",None),(67,"noiseObservationReference",None),(68,"accessLimitationsState",Some(crate::ObservationState::NAMES)),(69,"accessLimitationsScope",None),(70,"accessLimitationsReason",None),(71,"accessLimitationsReference",None),(72,"maintenanceScopeState",Some(crate::ObservationState::NAMES)),(73,"maintenanceScopeAspects",None),(74,"maintenanceScopeEvidence",None),(75,"maintenanceScopeReference",None),(76,"terminalMeasurementState",Some(crate::ObservationState::NAMES)),(77,"terminalMeasurementScope",None),(78,"terminalSelectionGuidance",None),(79,"terminalSelectionReference",None),(80,"method2Level1Agreement",Some(crate::Level1Agreement::NAMES)),(81,"method2OnSiteVisit",Some(crate::OnSiteVisitState::NAMES)),(82,"method2SystemParameters",None),(83,"method2EfficiencyValues",None),(84,"method2Level1Reference",None),(85,"ahuObservationState",Some(crate::ObservationState::NAMES)),(86,"ahuObservationScope",None),(87,"ahuObservationCondition",None),(88,"ahuCasingTightness",None),(89,"ahuCleanliness",None),(90,"ahuObservationReference",None),(93,"coolingSpecificAreaBasis",None),(94,"coolingLoadReference",None),(95,"coolingCapacityReference",None),(96,"meterPresence",Some(crate::ObservationState::NAMES)),(97,"meterRecords",Some(crate::MeterRecordsState::NAMES)),(98,"meterUseConsistency",Some(crate::MeterUseConsistency::NAMES)),(99,"meterEvidenceReference",None),(100,"meterRecordingRecommendation",None),(101,"meterReductionRecommendation",None),(102,"refrigerationParameterAssessment",Some(crate::RefrigerationAssessment::NAMES)),(103,"refrigerationParameters",None),(104,"refrigerationParameterReference",None),(105,"coolingSizingApplicability",Some(crate::CoolingSizingApplicability::NAMES)),(106,"coolingSizingScope",None),(107,"coolingSizingMethod",None),(108,"coolingSizingFactors",None),(109,"coolingSizingConclusion",None),(110,"coolingSizingUncertainty",None),(111,"coolingSizingInspector",None),(112,"coolingSizingReference",None)];
fn write(root:&R,out:&mut RowWriter<'_,'_>)->Result<(),ValueError>{
 let d=n::cells(root,[Enumeration(0,&["En","De"]),Real(1),Real(2),Real(5),Real(6),Real(7),Real(8),Real(9)])?;
 out.insert_key_float("din16798_document",1,&d,DOCUMENT_FLOATS)?;
 if let F::Absent=n::field(root,10)? {} else { let e=n::record(n::field(root,10)?)?; out.insert_key_float("din16798_envelope_pressure_test",1,&n::cells(e,[Real(0),Real(1),Real(2),Real(3),Text(4)])?,PRESSURE_FLOATS)?; }
 if let F::Absent=n::field(root,11)? {} else { let e=n::record(n::field(root,11)?)?; out.insert_key_float("din16798_site_wind",1,&n::cells(e,[Real(0),Real(1),Real(2),Real(3),Real(4),Text(5),Text(6)])?,WIND_FLOATS)?; }
 if let F::Absent=n::field(root,12)? {} else { let e=n::record(n::field(root,12)?)?; out.insert_key_float("din16798_steady_pressure",1,&n::cells(e,[Text(0),Real(1),Real(2),Real(3),Real(4),Real(5),Real(6),Text(8),Text(9)])?,STEADY_FLOATS)?; for(index,value) in n::list(n::field(e,7)?)?.iter().enumerate() { n::entity(out,"din16798_steady_pressure_path",1,index,&n::cells(n::record(value)?,[Text(0),Enumeration(1,&["envelopeLeakage","vent","window"]),Real(2),Real(3),Real(4),Real(5),Text(6)])?,PATH_FLOATS)?; } }
 for(index,value)in n::list(n::field(root,3)?)?.iter().enumerate(){let r=n::record(value)?;let c=n::cells(r,[Text(0),Text(1),Text(2),Real(3),Unsigned(4,u32::MAX as u64),Text(5),Text(6),Text(7),Real(8),Real(9),Real(10),Real(11),Real(12),Real(13),Real(14),Real(15),Real(16),Real(17),Real(18),Text(19),Text(20),Enumeration(27,crate::MechanicalCooling::NAMES)])?;
 let id=out.insert_float("din16798_zone",&[Cell::Integer(1),n::ordinal(index)?,c[0],c[1],c[2],c[3],c[4],c[5],c[6],c[7],c[8],c[9],c[10],c[11],c[12],c[13],c[14],c[15],c[16],c[17],c[18],c[19],c[20],c[21]],ZONE_FLOATS)?;
 if let Some(u)=unoccupied(r)?{
  out.insert_key_float("din16798_unoccupied_ventilation",id,&n::cells(u,[
   Enumeration(0,UNOCCUPIED_OPERATIONS),Real(1),Real(2),Real(3),Real(4),Real(5),
  ])?,UNOCCUPIED_FLOATS)?;
 }
 for (index,table) in [(24,"din16798_zone_effectiveness"),(25,"din16798_zone_effectiveness_reference"),(26,"din16798_zone_local_air_temperature")]{let value=n::field(r,index)?;if !matches!(value,F::Absent){if index!=25{out.insert_key_float(table,id,&[Cell::Real(n::real(value)?)],EFFECTIVENESS_FLOATS)?;}else{out.insert_key_float(table,id,&[Cell::Text(n::text(value)?)],&[])?;}}}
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
 if let F::Absent=n::field(r,17)?{}else{let e=n::record(n::field(r,17)?)?;let cells=n::cells(e,[Enumeration(0,OriginalDocumentsState::NAMES),Enumeration(1,SubsequentAlterationsState::NAMES),Text(2),Text(3),Text(4),Text(5),Text(6),Text(7),Text(8),Text(9),Text(11),Text(13),Text(14),Text(15),Text(16)])?;let mut row=[Cell::Null;16];row[..15].copy_from_slice(&cells);if !matches!(n::field(e,22)?,F::Absent){row[15]=n::cells(e,[Unsigned(22,u32::MAX as u64)])?[0];}out.insert_key_float("din16798_inspection_evidence",id,&row,&[])?;
  for&(index,kind) in INSPECTION_MEASUREMENTS { let value=n::field(e,index)?;if !matches!(value,F::Absent){out.insert_float("din16798_inspection_airflow",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(n::real(value)?)],MEASUREMENT_FLOATS)?;} }
  for&(index,kind,names) in INSPECTION_TEXTS { let value=n::field(e,index)?;if !matches!(value,F::Absent){let value=match names{Some(names)=>n::enumeration(value,names)?,None=>n::text(value)?};out.insert_float("din16798_inspection_optional_text",&[Cell::Integer(id),Cell::Text(kind),Cell::Text(value)],&[])?;} }
 }
 if let F::Absent=n::field(r,18)?{}else{let e=n::record(n::field(r,18)?)?;out.insert_key_float("din16798_monthly_fan_evidence",id,&n::cells(e,[Text(0),Text(1),Unsigned(2,u32::MAX as u64)])?,&[])?;for(index,kind)in MONTHLY_KINDS.iter().enumerate(){let value=n::field(e,(index+3) as u16)?;if !matches!(value,F::Absent){out.insert_float("din16798_monthly_fan_measurement",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(n::real(value)?)],MEASUREMENT_FLOATS)?;}}}
 }Ok(())
}
/// 🛂️ Complete semantic census under the original native archive limits.
pub fn admit(root:&R,native:&mut NativeDecodeControl<'_>,limits:store::sqlite_snapshot::SqliteDatabaseLimits)->Result<(),ValueError>{
 let zones=n::list(n::field(root,3)?)?;
 let mut rows=n::add(n::add(1,zones.len())?,n::list(n::field(root,4)?)?.len())?;
 for zone in zones {
  let zone=n::record(zone)?;for index in [24,25,26]{if !matches!(n::field(zone,index)?,F::Absent){rows=n::add(rows,1)?;}}if unoccupied(zone)?.is_some(){rows=n::add(rows,1)?;}if let Some(e)=local(zone)?{rows=n::add(rows,1)?;for index in 1..=7 {if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}if let Some(e)=hourly(zone)?{rows=n::add(n::add(rows,1)?,n::list(n::field(e,7)?)?.len())?;}
 }
 for system in n::list(n::field(root,4)?)?{let system=n::record(system)?;if !matches!(n::field(system,17)?,F::Absent){let e=n::record(n::field(system,17)?)?;rows=n::add(rows,1)?;for index in INSPECTION_MEASUREMENTS.iter().map(|&(index,_)|index).chain(INSPECTION_TEXTS.iter().map(|&(index,..)|index)){if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}if !matches!(n::field(system,18)?,F::Absent){let e=n::record(n::field(system,18)?)?;rows=n::add(rows,1)?;for index in 3..=17{if !matches!(n::field(e,index)?,F::Absent){rows=n::add(rows,1)?;}}}}
 for index in [10,11]{if !matches!(n::field(root,index)?,F::Absent){rows=n::add(rows,1)?;}}
 if !matches!(n::field(root,12)?,F::Absent){rows=n::add(n::add(rows,1)?,n::list(n::field(n::record(n::field(root,12)?)?,7)?)?.len())?;}
 n::admit(root,native,limits,Din16798Snapshot::SQLITE_SCHEMA,20,49,rows,write)
}
