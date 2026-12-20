//! 🌬️ Handwritten complete building, comfort-zone and ventilation-system snapshot entities.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use crate::Din16798Snapshot;
use crate::{EnvelopePressureTestEvidence, SiteWindEvidence, SteadyPressureEvidence, SteadyPressurePath, SteadyPressurePathKind, MonthlyFanEvidence, VentilationInspectionEvidence, LocalThermalComfortEvidence, HourlyComfortEvidence, HourlyComfortSample, UnoccupiedVentilation, UnoccupiedVentilationOperation as Operation, ZoneDocument, VentSystemDocument};
use semio_s_plugin_norm_compliance::AnnexChoice;
use std::collections::BTreeMap;
use store::{os_store::serialization::ArtifactSqliteSnapshotHost,sqlite_snapshot::{SnapshotEncoding,SqliteDatabase,SqliteSnapshotControl,SqliteSnapshotPhase,validate_sqlite_database_schema,artifact::{Cell,FloatColumn,FloatRow,NativeEncodingBound,RowWriter,reconstruct_text}}};
use semio_framework_value::{ValueError, ValueRefusalKind};
fn invalid(message: impl Into<String>) -> ValueError { ValueError::new(ValueRefusalKind::InvalidValue, message) }

const DOCUMENT_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8)];
const PRESSURE_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(1),FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4)];
const WIND_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(1),FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5)];
const STEADY_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7)];
const PATH_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8)];
const ZONE_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(6),FloatColumn::Binary64(11),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(14),FloatColumn::Binary64(15),FloatColumn::Binary64(16),FloatColumn::Binary64(17),FloatColumn::Binary64(18),FloatColumn::Binary64(19),FloatColumn::Binary64(20),FloatColumn::Binary64(21)];
const SYSTEM_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(6),FloatColumn::Binary64(8),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(14),FloatColumn::Binary64(15),FloatColumn::Binary64(17),FloatColumn::Binary64(18),FloatColumn::Binary64(19)];
const UNOCCUPIED_FLOATS: &[FloatColumn] = &[
    FloatColumn::Binary64(2), FloatColumn::Binary64(3), FloatColumn::Binary64(4),
    FloatColumn::Binary64(5), FloatColumn::Binary64(6),
];
const COMFORT_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(7)];
const SAMPLE_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3), FloatColumn::Binary64(4), FloatColumn::Binary64(5)];
const LOCAL_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3)];
const MEASUREMENT_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3)];
const MONTHLY_KINDS: &[&str] = &["m01Hours","m02Hours","m03Hours","m04Hours","m05Hours","m06Hours","m07Hours","m08Hours","m09Hours","m10Hours","m11Hours","m12Hours","supplyPowerKw","extractPowerKw","controlFactor"];
const HOURS: usize = 8760;
fn inspection_states(original:&str,alterations:&str)->Result<(),ValueError>{if !["unknown","noneAvailable","availableUnassessed","reviewed"].contains(&original)||!["unknown","noneKnown","noneAvailable","availableUnassessed","reviewed"].contains(&alterations){return Err(invalid("DIN16798 invalid inspection evidence state"));}Ok(())}

const UNOCCUPIED_OPERATIONS: &[&str] = &[
    "nonResidentialPurge", "nonResidentialReduced", "residentialReduced", "residentialShutdown",
];
type Entities<'a>=BTreeMap<i64,FloatRow<'a>>;

fn annex(value:AnnexChoice)-> &'static str{match value{AnnexChoice::En=>"En",AnnexChoice::De=>"De"}}
fn read_annex(value:&str)->Result<AnnexChoice, ValueError>{match value{"En"=>Ok(AnnexChoice::En),"De"=>Ok(AnnexChoice::De),_=>Err(invalid("DIN16798 unsupported annex"))}}
fn ordinal(value:usize)->Result<Cell<'static>, ValueError>{Ok(Cell::Integer(i64::try_from(value).map_err(|error| invalid(error.to_string()))?))}
fn checkpoint(control:&mut SqliteSnapshotControl<'_>,position:usize,total:usize)->Result<(), ValueError>{if position%256==0{control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,position,total)?;}Ok(())}
fn entities<'a>(database:&'a SqliteDatabase,table:&str,columns:usize,floats:&'static[FloatColumn],control:&mut SqliteSnapshotControl<'_>)->Result<Entities<'a>, ValueError>{let rows=&database.table(table)?.rows;let mut result=Entities::new();for(position,row)in rows.iter().enumerate(){checkpoint(control,position,rows.len())?;let row=FloatRow::new(row,floats)?;if row.values.len()!=columns||row.rowid<=0||row.integer(0)?!=row.rowid||result.insert(row.rowid,row).is_some(){return Err(invalid(format!("{table} requires exact fields and unique positive aliased identities")));}}Ok(result)}
fn ordered<'a>(rows:impl Iterator<Item=FloatRow<'a>>,control:&mut SqliteSnapshotControl<'_>)->Result<Vec<FloatRow<'a>>, ValueError>{let mut result=BTreeMap::new();for(position,row)in rows.enumerate(){checkpoint(control,position,0)?;let ordinal=usize::try_from(row.integer(2)?).map_err(|error| invalid(error.to_string()))?;if row.integer(1)?!=1||result.insert(ordinal,row).is_some(){return Err(invalid("DIN16798 entity has a foreign document or duplicate ordinal"));}}for(position,ordinal)in result.keys().copied().enumerate(){checkpoint(control,position,result.len())?;if position!=ordinal{return Err(invalid("DIN16798 ordinals must be dense"));}}Ok(result.into_values().collect())}
fn read_u32(row:FloatRow<'_>,column:usize)->Result<u32, ValueError>{u32::try_from(row.integer(column)?).map_err(|error| invalid(error.to_string()))}
fn read_u8(row:FloatRow<'_>,column:usize)->Result<u8, ValueError>{u8::try_from(row.integer(column)?).map_err(|error| invalid(error.to_string()))}
fn read_bool(row:FloatRow<'_>,column:usize)->Result<bool,ValueError>{match row.integer(column)?{0=>Ok(false),1=>Ok(true),_=>Err(invalid("DIN16798 invalid boolean"))}}

fn operation(value: Operation) -> &'static str {
    match value {
        Operation::NonResidentialPurge => "nonResidentialPurge",
        Operation::NonResidentialReduced => "nonResidentialReduced",
        Operation::ResidentialReduced => "residentialReduced",
        Operation::ResidentialShutdown => "residentialShutdown",
    }
}

fn read_unoccupied(row: FloatRow<'_>) -> Result<UnoccupiedVentilation, ValueError> {
    let operation = match row.text(1)? {
        "nonResidentialPurge" => Operation::NonResidentialPurge,
        "nonResidentialReduced" => Operation::NonResidentialReduced,
        "residentialReduced" => Operation::ResidentialReduced,
        "residentialShutdown" => Operation::ResidentialShutdown,
        _ => return Err(invalid("DIN16798 unsupported unoccupied ventilation operation")),
    };
    Ok(UnoccupiedVentilation {
        operation,
        assessed_area_m2: row.real(2)?,
        zone_volume_m3: row.real(3)?,
        minutes_before_occupancy: row.real(4)?,
        residential_design_rate_l_per_s_m2: row.real(5)?,
        outdoor_air_m3_h: row.real(6)?,
    })
}

fn read_hourly(row:FloatRow<'_>, samples:BTreeMap<usize,HourlyComfortSample>,control:&mut SqliteSnapshotControl<'_>)->Result<HourlyComfortEvidence,ValueError>{
    if samples.len()!=HOURS || samples.keys().copied().enumerate().any(|(index,ordinal)|index!=ordinal){return Err(invalid("DIN16798 hourly comfort requires 8760 ordered samples"));}
    Ok(HourlyComfortEvidence{simulation_validation:reconstruct_text(control,row.text(1)?)?,test_reference_year:reconstruct_text(control,row.text(2)?)?,reference_point:reconstruct_text(control,row.text(3)?)?,reference_height_justification:reconstruct_text(control,row.text(4)?)?,temperature_stratified:read_bool(row,5)?,adjustable_clothing:read_bool(row,6)?,reference_height_m:row.real(7)?,samples:samples.into_values().collect()})
}

fn read_local(row:FloatRow<'_>, values:BTreeMap<String,f64>, control:&mut SqliteSnapshotControl<'_>)->Result<LocalThermalComfortEvidence,ValueError>{
    Ok(LocalThermalComfortEvidence { occupied_zone_basis:reconstruct_text(control,row.text(1)?)?,head_air_temperature_c:values.get("headAirTemperatureC").copied(),ankle_air_temperature_c:values.get("ankleAirTemperatureC").copied(),floor_surface_temperature_c:values.get("floorSurfaceTemperatureC").copied(),warm_ceiling_asymmetry_k:values.get("warmCeilingAsymmetryK").copied(),cool_wall_asymmetry_k:values.get("coolWallAsymmetryK").copied(),cool_ceiling_asymmetry_k:values.get("coolCeilingAsymmetryK").copied(),warm_wall_asymmetry_k:values.get("warmWallAsymmetryK").copied() })
}

impl Din16798Snapshot {
    fn write_sqlite_rows(&self, out: &mut RowWriter<'_,'_>) -> Result<(), ValueError> {
        out.insert_key_float("din16798_document",1,&[Cell::Text(annex(self.annex)),Cell::Real(self.theta_rm_c),Cell::Real(self.outdoor_co2_ppm),Cell::Real(self.envelope_n50_h_inv),Cell::Real(self.envelope_volume_m3),Cell::Real(self.cellar_area_m2),Cell::Real(self.cellar_ventilation_m3_h),Cell::Real(self.night_setback_k)],DOCUMENT_FLOATS)?;
        if let Some(e) = &self.envelope_pressure_test { out.insert_key_float("din16798_envelope_pressure_test",1,&[Cell::Real(e.permeability_m3_h_m2),Cell::Real(e.reference_area_m2),Cell::Real(e.reference_pressure_pa),Cell::Real(e.pressure_exponent),Cell::Text(&e.test_reference)],PRESSURE_FLOATS)?; }
        if let Some(e) = &self.site_wind { out.insert_key_float("din16798_site_wind",1,&[Cell::Real(e.reference_wind_speed_mps),Cell::Real(e.site_roughness_factor),Cell::Real(e.site_topography_factor),Cell::Real(e.meteorological_roughness_factor),Cell::Real(e.meteorological_topography_factor),Cell::Text(&e.weather_reference),Cell::Text(&e.exposure_reference)],WIND_FLOATS)?; }
        if let Some(e) = &self.steady_pressure {
            out.insert_key_float("din16798_steady_pressure",1,&[Cell::Text(&e.zone_id),Cell::Real(e.reference_temperature_k),Cell::Real(e.reference_density_kg_m3),Cell::Real(e.outside_temperature_k),Cell::Real(e.inside_temperature_k),Cell::Real(e.supply_kg_h),Cell::Real(e.extract_kg_h),Cell::Text(&e.condition_reference),Cell::Text(&e.site_wind_weather_reference)],STEADY_FLOATS)?;
            for (index,p) in e.paths.iter().enumerate() { let kind=match p.kind { SteadyPressurePathKind::EnvelopeLeakage=>"envelopeLeakage",SteadyPressurePathKind::Vent=>"vent",SteadyPressurePathKind::Window=>"window" }; out.insert_float("din16798_steady_pressure_path",&[Cell::Integer(1),ordinal(index)?,Cell::Text(&p.id),Cell::Text(kind),Cell::Real(p.height_m),Cell::Real(p.wind_pressure_coefficient),Cell::Real(p.flow_coefficient_m3_h_pa_n),Cell::Real(p.pressure_exponent),Cell::Text(&p.reference)],PATH_FLOATS)?; }
        }
        for(position,z)in self.zones.iter().enumerate(){
            let id=out.insert_float("din16798_zone",&[Cell::Integer(1),ordinal(position)?,Cell::Text(&z.id),Cell::Text(&z.name),Cell::Text(&z.usage_type),Cell::Real(z.floor_area_m2),Cell::Integer(i64::from(z.occupants)),Cell::Text(&z.comfort_category),Cell::Text(&z.pollution_class),Cell::Text(&z.comfort_model),Cell::Real(z.t_op_winter_c),Cell::Real(z.t_op_summer_c),Cell::Real(z.air_speed_m_s),Cell::Real(z.clothing_clo),Cell::Real(z.metabolic_rate_met),Cell::Real(z.rh_percent),Cell::Real(z.outdoor_air_supplied_m3_h),Cell::Real(z.co2_ppm),Cell::Real(z.illuminance_lx),Cell::Real(z.noise_db),Cell::Real(z.turbulence_intensity_percent),Cell::Text(&z.vent_method),Cell::Text(&z.vent_system_id)],ZONE_FLOATS)?;
            if let Some(u) = &z.unoccupied_ventilation {
                out.insert_key_float("din16798_unoccupied_ventilation", id, &[
                    Cell::Text(operation(u.operation)), Cell::Real(u.assessed_area_m2),
                    Cell::Real(u.zone_volume_m3), Cell::Real(u.minutes_before_occupancy),
                    Cell::Real(u.residential_design_rate_l_per_s_m2), Cell::Real(u.outdoor_air_m3_h),
                ], UNOCCUPIED_FLOATS)?;
            }
            if let Some(e) = &z.local_thermal_comfort {
                out.insert_key_float("din16798_local_thermal_comfort",id,&[Cell::Text(&e.occupied_zone_basis)],&[])?;
                for (kind,value) in [("headAirTemperatureC",e.head_air_temperature_c),("ankleAirTemperatureC",e.ankle_air_temperature_c),("floorSurfaceTemperatureC",e.floor_surface_temperature_c),("warmCeilingAsymmetryK",e.warm_ceiling_asymmetry_k),("coolWallAsymmetryK",e.cool_wall_asymmetry_k),("coolCeilingAsymmetryK",e.cool_ceiling_asymmetry_k),("warmWallAsymmetryK",e.warm_wall_asymmetry_k)] { if let Some(value)=value { out.insert_float("din16798_local_thermal_measurement",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(value)],LOCAL_FLOATS)?; } }
            }
            if let Some(e) = &z.hourly_comfort {
                if e.samples.len()!=HOURS{return Err(invalid("DIN16798 hourly comfort requires 8760 samples"));}
                out.insert_key_float("din16798_hourly_comfort",id,&[Cell::Text(&e.simulation_validation),Cell::Text(&e.test_reference_year),Cell::Text(&e.reference_point),Cell::Text(&e.reference_height_justification),Cell::Integer(i64::from(e.temperature_stratified)),Cell::Integer(i64::from(e.adjustable_clothing)),Cell::Real(e.reference_height_m)],COMFORT_FLOATS)?;
                for(index,s)in e.samples.iter().enumerate(){out.insert_float("din16798_hourly_comfort_sample",&[Cell::Integer(id),ordinal(index)?,Cell::Real(s.outdoor_mean_c),Cell::Real(s.operative_c),Cell::Real(s.occupied_fraction)],SAMPLE_FLOATS)?;}
            }
        }
        for(position,v)in self.vent_systems.iter().enumerate(){let id=out.insert_float("din16798_vent_system",&[Cell::Integer(1),ordinal(position)?,Cell::Text(&v.id),Cell::Text(&v.name),Cell::Text(&v.system_type),Cell::Real(v.sfp_w_m3_s),Cell::Integer(i64::from(v.sfp_required_class)),Cell::Real(v.heat_recovery_eta),Cell::Text(&v.oda_class),Cell::Text(&v.filter_sup_class),Cell::Integer(i64::from(v.years_since_inspection)),Cell::Real(v.humidification_required_kg_h),Cell::Real(v.humidification_provided_kg_h),Cell::Real(v.fan_q_v_m3_s),Cell::Real(v.fan_t_run_h),Cell::Text(&v.duct_class),Cell::Real(v.duct_test_pressure_pa),Cell::Real(v.duct_leakage_m3_s_m2),Cell::Real(v.design_airflow_m3_h)],SYSTEM_FLOATS)?;if let Some(e)=&v.inspection_evidence{inspection_states(&e.original_documents,&e.subsequent_alterations)?;out.insert_key_float("din16798_inspection_evidence",id,&[Cell::Text(&e.original_documents),Cell::Text(&e.subsequent_alterations),Cell::Text(&e.original_documents_basis),Cell::Text(&e.subsequent_alterations_basis),Cell::Text(&e.design_documentation),Cell::Text(&e.system_characteristics),Cell::Text(&e.operations_and_maintenance),Cell::Text(&e.visual_survey),Cell::Text(&e.inspection_report),Cell::Text(&e.recommendations),Cell::Text(&e.supply_airflow_reference),Cell::Text(&e.extract_airflow_reference),Cell::Text(&e.building_use_periods),Cell::Text(&e.control_operating_periods),Cell::Text(&e.operating_period_comparison)],&[])?;
            for(kind,value) in [("supply",e.supply_airflow_m3_h),("extract",e.extract_airflow_m3_h),("fanPower",e.fan_power_kw)] { if let Some(value)=value { out.insert_float("din16798_inspection_airflow",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(value)],MEASUREMENT_FLOATS)?; } }
            for(kind,value) in [("fanPowerReference",e.fan_power_reference.as_deref()),("filterFindings",e.filter_findings.as_deref())] { if let Some(value)=value { out.insert_float("din16798_inspection_optional_text",&[Cell::Integer(id),Cell::Text(kind),Cell::Text(value)],&[])?; } }
        }
        if let Some(e)=&v.monthly_fan_evidence { out.insert_key_float("din16798_monthly_fan_evidence",id,&[Cell::Text(&e.scope),Cell::Text(&e.reference),Cell::Integer(i64::from(e.year))],&[])?;
            let values=[e.m01_hours,e.m02_hours,e.m03_hours,e.m04_hours,e.m05_hours,e.m06_hours,e.m07_hours,e.m08_hours,e.m09_hours,e.m10_hours,e.m11_hours,e.m12_hours,e.supply_power_kw,e.extract_power_kw,e.control_factor];
            for(kind,value) in MONTHLY_KINDS.iter().zip(values) { if let Some(value)=value { out.insert_float("din16798_monthly_fan_measurement",&[Cell::Integer(id),Cell::Text(kind),Cell::Real(value)],MEASUREMENT_FLOATS)?; } }
        }}
        Ok(())
    }
    fn admit_sqlite_values(&self, control: &mut SqliteSnapshotControl<'_>, phase: SqliteSnapshotPhase) -> Result<(), ValueError> {semio_s_artifact_norm_contract::sqlite_native::schema(Din16798Snapshot::SQLITE_SCHEMA,17,48,control)?; let mut out = RowWriter::borrowed(control, phase)?; self.write_sqlite_rows(&mut out)?; out.finish_borrowed() }
}
impl ArtifactSqliteSnapshotHost for Din16798Snapshot{
 fn decode_sqlite_snapshot_native(payload:&store::io::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {let limits=control.limits();store::decode_sqlite_snapshot_record_native(payload,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(), &mut |record,snapshot_output,native| { let constructed: Result<_, ValueError> = (|| {admission::admit(record,native,limits)?;Self::__dsl_from_record_controlled(record,native)})(); *snapshot_output = Some(constructed?); Ok(()) },control,native_control,output)}
    
    fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {let add=|count:usize,size:usize|count.checked_add(size).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "Native semantic row count overflow"));if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{
  control.checkpoint(SqliteSnapshotPhase::EncodeNative,0,0)?;let mut rows=add(add(1,self.zones.len())?,self.vent_systems.len())?;for zone in &self.zones{if zone.unoccupied_ventilation.is_some(){rows=add(rows,1)?;}if let Some(e)=&zone.local_thermal_comfort{rows=add(rows,1)?;rows=add(rows,[e.head_air_temperature_c,e.ankle_air_temperature_c,e.floor_surface_temperature_c,e.warm_ceiling_asymmetry_k,e.cool_wall_asymmetry_k,e.cool_ceiling_asymmetry_k,e.warm_wall_asymmetry_k].iter().filter(|v|v.is_some()).count())?;}if let Some(e)=&zone.hourly_comfort{rows=add(add(rows,1)?,e.samples.len())?;}}for system in &self.vent_systems{if let Some(e)=&system.inspection_evidence{rows=add(rows,1)?;rows=add(rows,[e.supply_airflow_m3_h,e.extract_airflow_m3_h,e.fan_power_kw].iter().filter(|v|v.is_some()).count())?;rows=add(rows,[e.fan_power_reference.as_ref(),e.filter_findings.as_ref()].iter().filter(|v|v.is_some()).count())?;}if let Some(e)=&system.monthly_fan_evidence{rows=add(rows,1)?;rows=add(rows,e.monthly_hours().iter().filter(|v|v.is_some()).count())?;rows=add(rows,[e.supply_power_kw,e.extract_power_kw,e.control_factor].iter().filter(|v|v.is_some()).count())?;}}control.check_rows(rows)?;
  self.admit_sqlite_values(control,SqliteSnapshotPhase::EncodeNative)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::encode_sqlite_snapshot_record_native(encoding,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(), &mut |native|self.__dsl_to_record_controlled(native),control,native_owner,output)}

 fn preflight_sqlite_snapshot_encoding(&self,_:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(), ValueError>{self.admit_sqlite_values(control,SqliteSnapshotPhase::EncodeNative)?;
        let mut bound=NativeEncodingBound::file_only(control)?;bound.add(16384)?;
        for zone in &self.zones{bound.add(16384)?;if zone.unoccupied_ventilation.is_some(){bound.add(16384)?;}if let Some(e)=&zone.local_thermal_comfort{bound.add(131072)?;bound.repeated(e.occupied_zone_basis.len(),24)?;}if let Some(e)=&zone.hourly_comfort{bound.add(16384)?;for _ in &e.samples{bound.add(512)?;}for text in [&e.simulation_validation,&e.test_reference_year,&e.reference_point,&e.reference_height_justification]{bound.repeated(text.len(),24)?;}}for text in [&zone.id,&zone.name,&zone.usage_type,&zone.comfort_category,&zone.pollution_class,&zone.comfort_model,&zone.vent_method,&zone.vent_system_id]{bound.repeated(text.len(),24)?;}}
        for system in &self.vent_systems{bound.add(16384)?;if let Some(e)=&system.inspection_evidence{bound.add(16384)?;for text in [&e.original_documents,&e.subsequent_alterations,&e.original_documents_basis,&e.subsequent_alterations_basis,&e.design_documentation,&e.system_characteristics,&e.operations_and_maintenance,&e.visual_survey,&e.inspection_report,&e.recommendations,&e.supply_airflow_reference,&e.extract_airflow_reference,&e.building_use_periods,&e.control_operating_periods,&e.operating_period_comparison]{bound.repeated(text.len(),24)?;}for text in [e.fan_power_reference.as_ref(),e.filter_findings.as_ref()].into_iter().flatten(){bound.repeated(text.len(),24)?;}bound.add(81920)?;}if let Some(e)=&system.monthly_fan_evidence{bound.add(262144)?;bound.repeated(e.scope.len(),24)?;bound.repeated(e.reference.len(),24)?;}for text in [&system.id,&system.name,&system.system_type,&system.oda_class,&system.filter_sup_class,&system.duct_class]{bound.repeated(text.len(),24)?;}}
        bound.finish()
    }
    

    
}
impl pack::snapshot::ArtifactSqliteSnapshot for Din16798Snapshot {
const SQLITE_SCHEMA:&'static str=include_str!("🗄️.sql");
fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> { let mut out = RowWriter::new(Self::SQLITE_SCHEMA, control)?; self.write_sqlite_rows(&mut out)?; out.finish() }
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self, ValueError>{
        validate_sqlite_database_schema(database,Self::SQLITE_SCHEMA,control.limits())?;control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;
        let documents=entities(database,"din16798_document",9,DOCUMENT_FLOATS,control)?;if documents.len()!=1||!documents.contains_key(&1){return Err(invalid("DIN16798 requires exactly document identity one"));}let d=documents[&1];
        let pressure=entities(database,"din16798_envelope_pressure_test",6,PRESSURE_FLOATS,control)?;
        let wind=entities(database,"din16798_site_wind",8,WIND_FLOATS,control)?;
        if wind.keys().any(|id| *id != 1) { return Err(invalid("DIN16798 site wind has a foreign document")); }
        let site_wind=wind.get(&1).map(|r| Ok::<_,ValueError>(SiteWindEvidence { reference_wind_speed_mps:r.real(1)?,site_roughness_factor:r.real(2)?,site_topography_factor:r.real(3)?,meteorological_roughness_factor:r.real(4)?,meteorological_topography_factor:r.real(5)?,weather_reference:reconstruct_text(control,r.text(6)?)?,exposure_reference:reconstruct_text(control,r.text(7)?)? })).transpose()?;
        let steady=entities(database,"din16798_steady_pressure",10,STEADY_FLOATS,control)?;
        if steady.keys().any(|id| *id != 1) { return Err(invalid("DIN16798 steady pressure has a foreign document")); }
        let path_rows=ordered(entities(database,"din16798_steady_pressure_path",10,PATH_FLOATS,control)?.into_values(),control)?;
        if !path_rows.is_empty() && !steady.contains_key(&1) { return Err(invalid("DIN16798 pressure path has a foreign condition")); }
        let mut paths=Vec::new(); for r in path_rows { let kind=match r.text(4)? { "envelopeLeakage"=>SteadyPressurePathKind::EnvelopeLeakage,"vent"=>SteadyPressurePathKind::Vent,"window"=>SteadyPressurePathKind::Window,_=>return Err(invalid("DIN16798 invalid pressure path kind")) }; paths.push(SteadyPressurePath { id:reconstruct_text(control,r.text(3)?)?,kind,height_m:r.real(5)?,wind_pressure_coefficient:r.real(6)?,flow_coefficient_m3_h_pa_n:r.real(7)?,pressure_exponent:r.real(8)?,reference:reconstruct_text(control,r.text(9)?)? }); }
        let steady_pressure=steady.get(&1).map(|r| Ok::<_,ValueError>(SteadyPressureEvidence { zone_id:reconstruct_text(control,r.text(1)?)?,reference_temperature_k:r.real(2)?,reference_density_kg_m3:r.real(3)?,outside_temperature_k:r.real(4)?,inside_temperature_k:r.real(5)?,supply_kg_h:r.real(6)?,extract_kg_h:r.real(7)?,paths,condition_reference:reconstruct_text(control,r.text(8)?)?,site_wind_weather_reference:reconstruct_text(control,r.text(9)?)? })).transpose()?;
        if pressure.keys().any(|id| *id != 1) { return Err(invalid("DIN16798 pressure test has a foreign document")); }
        let envelope_pressure_test=pressure.get(&1).map(|row| Ok::<_,ValueError>(EnvelopePressureTestEvidence { permeability_m3_h_m2:row.real(1)?, reference_area_m2:row.real(2)?, reference_pressure_pa:row.real(3)?, pressure_exponent:row.real(4)?, test_reference:reconstruct_text(control,row.text(5)?)? })).transpose()?;
        let mut unoccupied=entities(database,"din16798_unoccupied_ventilation",7,UNOCCUPIED_FLOATS,control)?;
        let mut locals=entities(database,"din16798_local_thermal_comfort",2,&[],control)?;
        let mut local_values:BTreeMap<i64,BTreeMap<String,f64>>=BTreeMap::new();
        for (index,row) in entities(database,"din16798_local_thermal_measurement",4,LOCAL_FLOATS,control)?.into_values().enumerate(){checkpoint(control,index,0)?;let parent=row.integer(1)?;let kind=row.text(2)?;if !locals.contains_key(&parent)||!["headAirTemperatureC","ankleAirTemperatureC","floorSurfaceTemperatureC","warmCeilingAsymmetryK","coolWallAsymmetryK","coolCeilingAsymmetryK","warmWallAsymmetryK"].contains(&kind)||local_values.entry(parent).or_default().insert(kind.to_owned(),row.real(3)?).is_some(){return Err(invalid("DIN16798 invalid local thermal comfort measurement"));}}
        let mut comforts=entities(database,"din16798_hourly_comfort",8,COMFORT_FLOATS,control)?;
        let mut samples:BTreeMap<i64,BTreeMap<usize,HourlyComfortSample>>=BTreeMap::new();
        for(index,s)in entities(database,"din16798_hourly_comfort_sample",6,SAMPLE_FLOATS,control)?.into_values().enumerate(){checkpoint(control,index,0)?;let parent=s.integer(1)?;let ordinal=usize::try_from(s.integer(2)?).map_err(|error|invalid(error.to_string()))?;if !comforts.contains_key(&parent)||samples.entry(parent).or_default().insert(ordinal,HourlyComfortSample{outdoor_mean_c:s.real(3)?,operative_c:s.real(4)?,occupied_fraction:s.real(5)?}).is_some(){return Err(invalid("DIN16798 invalid hourly sample parent or ordinal"));}}
        let mut zones=Vec::new();for z in ordered(entities(database,"din16798_zone",24,ZONE_FLOATS,control)?.into_values(),control)?{checkpoint(control,zones.len(),0)?;let hourly_comfort=comforts.remove(&z.rowid).map(|row|read_hourly(row,samples.remove(&z.rowid).unwrap_or_default(),control)).transpose()?;zones.push(ZoneDocument{id:reconstruct_text(control,z.text(3)?)?,name:reconstruct_text(control,z.text(4)?)?,usage_type:reconstruct_text(control,z.text(5)?)?,floor_area_m2:z.real(6)?,occupants:read_u32(z,7)?,comfort_category:reconstruct_text(control,z.text(8)?)?,pollution_class:reconstruct_text(control,z.text(9)?)?,comfort_model:reconstruct_text(control,z.text(10)?)?,t_op_winter_c:z.real(11)?,t_op_summer_c:z.real(12)?,air_speed_m_s:z.real(13)?,clothing_clo:z.real(14)?,metabolic_rate_met:z.real(15)?,rh_percent:z.real(16)?,outdoor_air_supplied_m3_h:z.real(17)?,co2_ppm:z.real(18)?,illuminance_lx:z.real(19)?,noise_db:z.real(20)?,turbulence_intensity_percent:z.real(21)?,vent_method:reconstruct_text(control,z.text(22)?)?,vent_system_id:reconstruct_text(control,z.text(23)?)?,unoccupied_ventilation:unoccupied.remove(&z.rowid).map(read_unoccupied).transpose()?,hourly_comfort,local_thermal_comfort:locals.remove(&z.rowid).map(|row|read_local(row,local_values.remove(&z.rowid).unwrap_or_default(),control)).transpose()?});}
        if !unoccupied.is_empty(){return Err(invalid("DIN16798 unoccupied ventilation has a foreign zone"));}
        if !locals.is_empty()||!local_values.is_empty(){return Err(invalid("DIN16798 local thermal comfort has a foreign zone"));}
        if !comforts.is_empty()||!samples.is_empty(){return Err(invalid("DIN16798 hourly comfort has a foreign zone"));}
        let mut inspections=entities(database,"din16798_inspection_evidence",16,&[],control)?;
        let mut inspection_values:BTreeMap<i64,BTreeMap<String,f64>>=BTreeMap::new();
        for row in entities(database,"din16798_inspection_airflow",4,MEASUREMENT_FLOATS,control)?.into_values(){let parent=row.integer(1)?;let kind=row.text(2)?;if !inspections.contains_key(&parent)||!["supply","extract","fanPower"].contains(&kind)||inspection_values.entry(parent).or_default().insert(kind.into(),row.real(3)?).is_some(){return Err(invalid("DIN16798 invalid inspection measurement"));}}
        let mut inspection_texts:BTreeMap<i64,BTreeMap<String,String>>=BTreeMap::new();
        for row in entities(database,"din16798_inspection_optional_text",4,&[],control)?.into_values(){let parent=row.integer(1)?;let kind=row.text(2)?;if !inspections.contains_key(&parent)||!["fanPowerReference","filterFindings"].contains(&kind)||inspection_texts.entry(parent).or_default().insert(kind.into(),reconstruct_text(control,row.text(3)?)?).is_some(){return Err(invalid("DIN16798 invalid inspection text"));}}
        let mut monthly=entities(database,"din16798_monthly_fan_evidence",4,&[],control)?;
        let mut monthly_values:BTreeMap<i64,BTreeMap<String,f64>>=BTreeMap::new();
        for row in entities(database,"din16798_monthly_fan_measurement",4,MEASUREMENT_FLOATS,control)?.into_values(){let parent=row.integer(1)?;let kind=row.text(2)?;if !monthly.contains_key(&parent)||!MONTHLY_KINDS.contains(&kind)||monthly_values.entry(parent).or_default().insert(kind.into(),row.real(3)?).is_some(){return Err(invalid("DIN16798 invalid monthly fan measurement"));}}
        let mut vent_systems=Vec::new();for v in ordered(entities(database,"din16798_vent_system",20,SYSTEM_FLOATS,control)?.into_values(),control)?{checkpoint(control,vent_systems.len(),0)?;vent_systems.push(VentSystemDocument{id:reconstruct_text(control,v.text(3)?)?,name:reconstruct_text(control,v.text(4)?)?,system_type:reconstruct_text(control,v.text(5)?)?,sfp_w_m3_s:v.real(6)?,sfp_required_class:read_u8(v,7)?,heat_recovery_eta:v.real(8)?,oda_class:reconstruct_text(control,v.text(9)?)?,filter_sup_class:reconstruct_text(control,v.text(10)?)?,years_since_inspection:read_u32(v,11)?,humidification_required_kg_h:v.real(12)?,humidification_provided_kg_h:v.real(13)?,fan_q_v_m3_s:v.real(14)?,fan_t_run_h:v.real(15)?,duct_class:reconstruct_text(control,v.text(16)?)?,duct_test_pressure_pa:v.real(17)?,duct_leakage_m3_s_m2:v.real(18)?,design_airflow_m3_h:v.real(19)?,inspection_evidence:inspections.remove(&v.rowid).map(|row|{let values=inspection_values.remove(&v.rowid).unwrap_or_default();let mut texts=inspection_texts.remove(&v.rowid).unwrap_or_default();inspection_states(row.text(1)?,row.text(2)?)?;Ok::<_,ValueError>(VentilationInspectionEvidence{original_documents:reconstruct_text(control,row.text(1)?)?,subsequent_alterations:reconstruct_text(control,row.text(2)?)?,original_documents_basis:reconstruct_text(control,row.text(3)?)?,subsequent_alterations_basis:reconstruct_text(control,row.text(4)?)?,design_documentation:reconstruct_text(control,row.text(5)?)?,system_characteristics:reconstruct_text(control,row.text(6)?)?,operations_and_maintenance:reconstruct_text(control,row.text(7)?)?,visual_survey:reconstruct_text(control,row.text(8)?)?,inspection_report:reconstruct_text(control,row.text(9)?)?,recommendations:reconstruct_text(control,row.text(10)?)?,supply_airflow_reference:reconstruct_text(control,row.text(11)?)?,extract_airflow_reference:reconstruct_text(control,row.text(12)?)?,building_use_periods:reconstruct_text(control,row.text(13)?)?,control_operating_periods:reconstruct_text(control,row.text(14)?)?,operating_period_comparison:reconstruct_text(control,row.text(15)?)?,supply_airflow_m3_h:values.get("supply").copied(),extract_airflow_m3_h:values.get("extract").copied(),fan_power_kw:values.get("fanPower").copied(),fan_power_reference:texts.remove("fanPowerReference"),filter_findings:texts.remove("filterFindings")})}).transpose()?,monthly_fan_evidence:monthly.remove(&v.rowid).map(|row|{let values=monthly_values.remove(&v.rowid).unwrap_or_default();Ok::<_,ValueError>(MonthlyFanEvidence{scope:reconstruct_text(control,row.text(1)?)?,reference:reconstruct_text(control,row.text(2)?)?,year:read_u32(row,3)?,m01_hours:values.get("m01Hours").copied(),m02_hours:values.get("m02Hours").copied(),m03_hours:values.get("m03Hours").copied(),m04_hours:values.get("m04Hours").copied(),m05_hours:values.get("m05Hours").copied(),m06_hours:values.get("m06Hours").copied(),m07_hours:values.get("m07Hours").copied(),m08_hours:values.get("m08Hours").copied(),m09_hours:values.get("m09Hours").copied(),m10_hours:values.get("m10Hours").copied(),m11_hours:values.get("m11Hours").copied(),m12_hours:values.get("m12Hours").copied(),supply_power_kw:values.get("supplyPowerKw").copied(),extract_power_kw:values.get("extractPowerKw").copied(),control_factor:values.get("controlFactor").copied()})}).transpose()?});}if !monthly.is_empty()||!monthly_values.is_empty(){return Err(invalid("DIN16798 monthly fan evidence has a foreign system"));}if !inspections.is_empty()||!inspection_values.is_empty()||!inspection_texts.is_empty(){return Err(invalid("DIN16798 inspection evidence has a foreign system"));}
        let snapshot=Self{annex:read_annex(d.text(1)?)?,theta_rm_c:d.real(2)?,outdoor_co2_ppm:d.real(3)?,zones,vent_systems,envelope_n50_h_inv:d.real(4)?,envelope_volume_m3:d.real(5)?,cellar_area_m2:d.real(6)?,cellar_ventilation_m3_h:d.real(7)?,night_setback_k:d.real(8)?,envelope_pressure_test,site_wind,steady_pressure};control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?;Ok(snapshot)
    }
}

pub fn sqlite_codec()->store::os_store::serialization::ArtifactSqliteSnapshotCodec{<Din16798Snapshot as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec()}

#[path="🛂️admission/🦀️.rs"]
pub mod admission;

