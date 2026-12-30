//! ⚡️ Complete handwritten building, system, monthly climate and derived climate-table identity entities.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use crate::{Din18599Snapshot, StatedZero};
use crate::{Adjacency, Attachment, AutomationClass, BuildingCategory, CalculationMethod, ConstructionState, CoolingPlant, CoolingSystem, DhwSystem, Din18599ClimateChild, ElementKind, EnvelopeElement, FanOperatingSchedule, OccupancyProfile, HeatingSystem, LightingSystem, MonthlyClimate, PvMonthlyEvidence, PvOperatingMode, Renewables, ThermalMassClass, ThermalZone, UsageProfile, UseClass, VentilationSystem, ThermalBridgeCategory, ThermalBridgeEvidence, ThermalBridgeCorrectionEvidence, AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope, WindPowerClass, WindProductionEvidence, HeatLedCogenerationEvidence, FacadeDaylightEvidence, LightingRoomIndexEvidence};
use std::collections::BTreeMap;
use store::{os_store::serialization::ArtifactSqliteSnapshotHost,sqlite_snapshot::{SnapshotEncoding,SqliteDatabase,SqliteSnapshotControl,SqliteSnapshotPhase,validate_sqlite_database_schema,artifact::{Cell,FloatColumn,FloatRow,NativeEncodingBound,RowWriter,reconstruct_text}}};
use semio_framework_value::{ValueError, ValueRefusalKind};
fn invalid(message: impl Into<String>) -> ValueError { ValueError::new(ValueRefusalKind::InvalidValue, message) }

const DOCUMENT_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8)];
const ZONE_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9),FloatColumn::Binary64(10),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(15)];
const ELEMENT_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(8),FloatColumn::Binary64(9),FloatColumn::Binary64(10),FloatColumn::Binary64(11),FloatColumn::Binary64(12),FloatColumn::Binary64(13),FloatColumn::Binary64(14)];
const HEATING_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5)];
const DHW_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4)];
const VENTILATION_FLOATS:&[FloatColumn]=DHW_FLOATS;
const PLANT_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2)];
const LIGHTING_FLOATS:&[FloatColumn]=PLANT_FLOATS;
const RENEWABLES_FLOATS:&[FloatColumn]=DHW_FLOATS;
const CLIMATE_FLOATS:&[FloatColumn]=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3)];
const PV_MONTHLY_FLOATS: &[FloatColumn] = CLIMATE_FLOATS;
const AIR_TREATMENT_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(4), FloatColumn::Binary64(5)];
const BRIDGE_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(5), FloatColumn::Binary64(6), FloatColumn::Binary64(7)];
const PV_MONTH_FLOATS: &[FloatColumn] = PLANT_FLOATS;
const COGENERATION_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6),FloatColumn::Binary64(7),FloatColumn::Binary64(8)];
const WIND_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3), FloatColumn::Binary64(4), FloatColumn::Binary64(5)];
const WIND_CLASS_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(3), FloatColumn::Binary64(4)];
const FACADE_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5),FloatColumn::Binary64(6)];
const ROOM_INDEX_FLOATS: &[FloatColumn] = &[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4),FloatColumn::Binary64(5)];
type Entities<'a>=BTreeMap<i64,FloatRow<'a>>;

macro_rules! choice_codec{($encode:ident,$decode:ident,$ty:ident,[$($variant:ident),+])=>{fn $encode(value:$ty)-> &'static str{match value{$($ty::$variant=>stringify!($variant)),+}}fn $decode(value:&str)->Result<$ty, ValueError>{match value{$(stringify!($variant)=>Ok($ty::$variant)),+,_=>Err(invalid(concat!("DIN18599 unsupported ",stringify!($ty))))}}};}
choice_codec!(bridge_category,read_bridge_category,ThermalBridgeCategory,[A,B]);
choice_codec!(category,read_category,BuildingCategory,[Residential,NonResidential]);
choice_codec!(attachment,read_attachment,Attachment,[Detached,SemiDetached,EndTerrace,MidTerrace]);
choice_codec!(construction_state,read_construction_state,ConstructionState,[NewBuilding,ExistingBuilding]);
choice_codec!(use_class,read_use_class,UseClass,[Residential,Office,School,ResidentialUpToTwoDwellings,ResidentialMultifamily]);
choice_codec!(method,read_method,CalculationMethod,[DetailedMonthly,Tabular]);
choice_codec!(automation,read_automation,AutomationClass,[A,B,C,D]);
choice_codec!(profile,read_profile,UsageProfile,[WFH,Office,School]);
choice_codec!(thermal_mass,read_thermal_mass,ThermalMassClass,[Light,Medium,Heavy,Custom]);
choice_codec!(kind,read_kind,ElementKind,[Wall,Roof,Floor,Door,Window,CurtainWall,RoofGlazing,RoofDome,GlazedDoor,GroundSlabPerimeter,GroundSlabInterior,RoofWindow,RooflightStrip]);
choice_codec!(adjacency,read_adjacency,Adjacency,[Outdoor,Ground,Unheated,Heated,UnheatedAttic]);

fn pv_operating_mode(value: PvOperatingMode) -> &'static str { match value { PvOperatingMode::SiteUse => "siteUse", PvOperatingMode::FullGridExport => "fullGridExport" } }
fn read_pv_operating_mode(value: &str) -> Result<PvOperatingMode, ValueError> { match value { "siteUse" => Ok(PvOperatingMode::SiteUse), "fullGridExport" => Ok(PvOperatingMode::FullGridExport), _ => Err(invalid("DIN18599 unsupported PV operating mode")) } }
fn occupancy_profile(value: OccupancyProfile) -> &'static str { match value { OccupancyProfile::IndividualOffice2018 => "individualOffice2018", OccupancyProfile::GroupOffice2018 => "groupOffice2018", OccupancyProfile::OpenPlanOffice2018 => "openPlanOffice2018", OccupancyProfile::MeetingAndSeminar2018 => "meetingAndSeminar2018", OccupancyProfile::ServiceCounterHall2018 => "serviceCounterHall2018", OccupancyProfile::Retail2018 => "retail2018", OccupancyProfile::RefrigeratedFoodRetail2018 => "refrigeratedFoodRetail2018", OccupancyProfile::SchoolClassroom2018 => "schoolClassroom2018", OccupancyProfile::LectureHallAuditorium2018 => "lectureHallAuditorium2018", OccupancyProfile::PatientBedroom2018 => "patientBedroom2018", OccupancyProfile::HotelRoom2018 => "hotelRoom2018", OccupancyProfile::Canteen2018 => "canteen2018", OccupancyProfile::Restaurant2018 => "restaurant2018", OccupancyProfile::CommercialKitchen2018 => "commercialKitchen2018", OccupancyProfile::KitchenSupport2018 => "kitchenSupport2018", OccupancyProfile::Washrooms2018 => "washrooms2018", OccupancyProfile::OtherOccupiedRoom2018 => "otherOccupiedRoom2018", OccupancyProfile::AncillaryRoom2018 => "ancillaryRoom2018", OccupancyProfile::Circulation2018 => "circulation2018", OccupancyProfile::StorageTechnicalArchive2018 => "storageTechnicalArchive2018", OccupancyProfile::DataCentre2018 => "dataCentre2018", OccupancyProfile::IndustrialHeavyWork2018 => "industrialHeavyWork2018", OccupancyProfile::IndustrialMediumWork2018 => "industrialMediumWork2018", OccupancyProfile::IndustrialLightWork2018 => "industrialLightWork2018", OccupancyProfile::SpectatorArea2018 => "spectatorArea2018", OccupancyProfile::TheatreFoyer2018 => "theatreFoyer2018", OccupancyProfile::TheatreStage2018 => "theatreStage2018", OccupancyProfile::ExhibitionAndCongress2018 => "exhibitionAndCongress2018", OccupancyProfile::MuseumConservation2018 => "museumConservation2018", OccupancyProfile::LibraryReading2018 => "libraryReading2018", OccupancyProfile::LibraryOpenAccess2018 => "libraryOpenAccess2018", OccupancyProfile::LibraryStorage2018 => "libraryStorage2018", OccupancyProfile::SportsHall2018 => "sportsHall2018", OccupancyProfile::PrivateCarPark2018 => "privateCarPark2018", OccupancyProfile::PublicCarPark2018 => "publicCarPark2018", OccupancyProfile::Sauna2018 => "sauna2018", OccupancyProfile::Fitness2018 => "fitness2018", OccupancyProfile::Laboratory2018 => "laboratory2018", OccupancyProfile::DiagnosisTreatment2018 => "diagnosisTreatment2018", OccupancyProfile::SpecialistCare2018 => "specialistCare2018", OccupancyProfile::GeneralCareCirculation2018 => "generalCareCirculation2018", OccupancyProfile::HealthcarePractice2018 => "healthcarePractice2018", OccupancyProfile::LogisticsHall2018 => "logisticsHall2018" } }
fn read_occupancy_profile(value: &str) -> Result<OccupancyProfile, ValueError> { match value { "individualOffice2018" => Ok(OccupancyProfile::IndividualOffice2018), "groupOffice2018" => Ok(OccupancyProfile::GroupOffice2018), "openPlanOffice2018" => Ok(OccupancyProfile::OpenPlanOffice2018), "meetingAndSeminar2018" => Ok(OccupancyProfile::MeetingAndSeminar2018), "serviceCounterHall2018" => Ok(OccupancyProfile::ServiceCounterHall2018), "retail2018" => Ok(OccupancyProfile::Retail2018), "refrigeratedFoodRetail2018" => Ok(OccupancyProfile::RefrigeratedFoodRetail2018), "schoolClassroom2018" => Ok(OccupancyProfile::SchoolClassroom2018), "lectureHallAuditorium2018" => Ok(OccupancyProfile::LectureHallAuditorium2018), "patientBedroom2018" => Ok(OccupancyProfile::PatientBedroom2018), "hotelRoom2018" => Ok(OccupancyProfile::HotelRoom2018), "canteen2018" => Ok(OccupancyProfile::Canteen2018), "restaurant2018" => Ok(OccupancyProfile::Restaurant2018), "commercialKitchen2018" => Ok(OccupancyProfile::CommercialKitchen2018), "kitchenSupport2018" => Ok(OccupancyProfile::KitchenSupport2018), "washrooms2018" => Ok(OccupancyProfile::Washrooms2018), "otherOccupiedRoom2018" => Ok(OccupancyProfile::OtherOccupiedRoom2018), "ancillaryRoom2018" => Ok(OccupancyProfile::AncillaryRoom2018), "circulation2018" => Ok(OccupancyProfile::Circulation2018), "storageTechnicalArchive2018" => Ok(OccupancyProfile::StorageTechnicalArchive2018), "dataCentre2018" => Ok(OccupancyProfile::DataCentre2018), "industrialHeavyWork2018" => Ok(OccupancyProfile::IndustrialHeavyWork2018), "industrialMediumWork2018" => Ok(OccupancyProfile::IndustrialMediumWork2018), "industrialLightWork2018" => Ok(OccupancyProfile::IndustrialLightWork2018), "spectatorArea2018" => Ok(OccupancyProfile::SpectatorArea2018), "theatreFoyer2018" => Ok(OccupancyProfile::TheatreFoyer2018), "theatreStage2018" => Ok(OccupancyProfile::TheatreStage2018), "exhibitionAndCongress2018" => Ok(OccupancyProfile::ExhibitionAndCongress2018), "museumConservation2018" => Ok(OccupancyProfile::MuseumConservation2018), "libraryReading2018" => Ok(OccupancyProfile::LibraryReading2018), "libraryOpenAccess2018" => Ok(OccupancyProfile::LibraryOpenAccess2018), "libraryStorage2018" => Ok(OccupancyProfile::LibraryStorage2018), "sportsHall2018" => Ok(OccupancyProfile::SportsHall2018), "privateCarPark2018" => Ok(OccupancyProfile::PrivateCarPark2018), "publicCarPark2018" => Ok(OccupancyProfile::PublicCarPark2018), "sauna2018" => Ok(OccupancyProfile::Sauna2018), "fitness2018" => Ok(OccupancyProfile::Fitness2018), "laboratory2018" => Ok(OccupancyProfile::Laboratory2018), "diagnosisTreatment2018" => Ok(OccupancyProfile::DiagnosisTreatment2018), "specialistCare2018" => Ok(OccupancyProfile::SpecialistCare2018), "generalCareCirculation2018" => Ok(OccupancyProfile::GeneralCareCirculation2018), "healthcarePractice2018" => Ok(OccupancyProfile::HealthcarePractice2018), "logisticsHall2018" => Ok(OccupancyProfile::LogisticsHall2018), _ => Err(invalid("DIN18599 unsupported occupancy profile")) } }
fn fan_schedule(value: FanOperatingSchedule) -> &'static str { match value { FanOperatingSchedule::IndividualOffice2018 => "individualOffice2018", FanOperatingSchedule::GroupOffice2018 => "groupOffice2018", FanOperatingSchedule::ClassroomOrKindergarten2018 => "classroomOrKindergarten2018" } }
fn read_fan_schedule(value: &str) -> Result<FanOperatingSchedule, ValueError> { match value { "individualOffice2018" => Ok(FanOperatingSchedule::IndividualOffice2018), "groupOffice2018" => Ok(FanOperatingSchedule::GroupOffice2018), "classroomOrKindergarten2018" => Ok(FanOperatingSchedule::ClassroomOrKindergarten2018), _ => Err(invalid("DIN18599 unsupported fan schedule")) } }
fn ordinal(value:usize)->Result<Cell<'static>, ValueError>{Ok(Cell::Integer(i64::try_from(value).map_err(|error| invalid(error.to_string()))?))}
fn checkpoint(control:&mut SqliteSnapshotControl<'_>,position:usize,total:usize)->Result<(), ValueError>{if position%256==0{control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,position,total)?;}Ok(())}
fn entities<'a>(database:&'a SqliteDatabase,table:&str,columns:usize,floats:&'static[FloatColumn],control:&mut SqliteSnapshotControl<'_>)->Result<Entities<'a>, ValueError>{let rows=&database.table(table)?.rows;let mut result=Entities::new();for(position,row)in rows.iter().enumerate(){checkpoint(control,position,rows.len())?;let row=FloatRow::new(row,floats)?;if row.values.len()!=columns||row.rowid<=0||row.integer(0)?!=row.rowid||result.insert(row.rowid,row).is_some(){return Err(invalid(format!("{table} requires exact fields and unique positive aliased identities")));}}Ok(result)}
fn one<'a>(database:&'a SqliteDatabase,table:&str,columns:usize,floats:&'static[FloatColumn],document:bool,control:&mut SqliteSnapshotControl<'_>)->Result<FloatRow<'a>, ValueError>{let rows=entities(database,table,columns,floats,control)?;if rows.len()!=1||!rows.contains_key(&1){return Err(invalid(format!("{table} mandatory singleton identity must be one")));}let row=rows[&1];if document&&row.integer(1)?!=1{return Err(invalid(format!("{table} singleton has a foreign parent")));}Ok(row)}
fn ordered<'a>(rows:impl Iterator<Item=FloatRow<'a>>,control:&mut SqliteSnapshotControl<'_>)->Result<Vec<FloatRow<'a>>, ValueError>{let mut result=BTreeMap::new();for(position,row)in rows.enumerate(){checkpoint(control,position,0)?;let ordinal=usize::try_from(row.integer(2)?).map_err(|error| invalid(error.to_string()))?;if row.integer(1)?!=1||result.insert(ordinal,row).is_some(){return Err(invalid("DIN18599 entity has a foreign document or duplicate ordinal"));}}for(position,ordinal)in result.keys().copied().enumerate(){checkpoint(control,position,result.len())?;if position!=ordinal{return Err(invalid("DIN18599 ordinals must be dense"));}}Ok(result.into_values().collect())}

impl Din18599Snapshot {
    fn write_sqlite_rows(&self, out: &mut RowWriter<'_,'_>) -> Result<(), ValueError> {
        out.insert_key_float("din18599_document",1,&[Cell::Text(category(self.building_category)),Cell::Text(attachment(self.attachment)),Cell::Text(use_class(self.use_class)),Cell::Text(method(self.method)),Cell::Real(self.net_floor_area_m2),Cell::Real(self.heated_volume_m3),Cell::Real(self.geg_qp_factor),Cell::Real(self.delta_u_wb_w_m2k),Cell::Text(automation(self.automation_class)),Cell::Text(construction_state(self.construction_state))],DOCUMENT_FLOATS)?;
        for(month,(theta,g))in(1i64..).zip(self.climate.theta_e_c.iter().zip(self.climate.g_h_w_m2.iter())){out.insert_key_float("din18599_climate_month",month,&[Cell::Integer(1),Cell::Real(*theta),Cell::Real(*g)],CLIMATE_FLOATS)?;}
        let c=&self.climate_table;out.insert_key_float("din18599_climate_child",1,&[Cell::Integer(1),Cell::Text(&c.child_id),Cell::Text(&c.target.artifact_id),Cell::Text(&c.target.dialect.artifact_kind),Cell::Text(&c.target.dialect.standard),Cell::Text(&c.target.dialect.subset)],&[])?;
        for(position,z)in self.zones.iter().enumerate(){out.insert_float("din18599_zone",&[Cell::Integer(1),ordinal(position)?,Cell::Text(&z.id),Cell::Text(&z.label_en),Cell::Text(&z.label_de),Cell::Text(profile(z.usage_profile)),Cell::Real(z.area_m2),Cell::Real(z.volume_m3),Cell::Real(z.theta_i_heat_c),Cell::Real(z.theta_i_cool_c),Cell::Integer(i64::from(z.occupants)),Cell::Real(z.internal_gains_w_m2),Cell::Real(z.lighting_power_w_m2),Cell::Text(thermal_mass(z.thermal_mass_class)),Cell::Real(z.c_wirk_wh_m2k),z.fan_schedule.map_or(Cell::Null,|v|Cell::Text(fan_schedule(v))),z.occupancy_profile.map_or(Cell::Null,|v|Cell::Text(occupancy_profile(v)))],ZONE_FLOATS)?;}
        for(position,e)in self.elements.iter().enumerate(){out.insert_float("din18599_element",&[Cell::Integer(1),ordinal(position)?,Cell::Text(&e.id),Cell::Text(&e.label_en),Cell::Text(&e.label_de),Cell::Text(kind(e.kind)),Cell::Text(&e.zone_id),Cell::Real(e.area_m2),Cell::Real(e.u_value_w_m2k),Cell::Real(e.orientation_deg),Cell::Real(e.tilt_deg),Cell::Real(e.g_value),Cell::Real(e.fc),e.transparent_area_ratio.map_or(Cell::Null,Cell::Real),Cell::Text(adjacency(e.adjacency))],ELEMENT_FLOATS)?;}
        let h=&self.heating;out.insert_key_float("din18599_heating",1,&[Cell::Integer(1),Cell::Real(h.generation_efficiency),Cell::Real(h.distribution_efficiency),Cell::Real(h.storage_efficiency),Cell::Real(h.transfer_efficiency),Cell::Text(&h.energy_carrier)],HEATING_FLOATS)?;let d=&self.dhw;out.insert_key_float("din18599_dhw",1,&[Cell::Integer(1),Cell::Real(d.specific_demand_kwh_person_a),Cell::Real(d.storage_loss_kwh_a),Cell::Real(d.distribution_loss_kwh_a),Cell::Text(&d.energy_carrier),Cell::Integer(i64::from(d.dwelling_count))],DHW_FLOATS)?;let v=&self.ventilation;out.insert_key_float("din18599_ventilation",1,&[Cell::Integer(1),Cell::Real(v.airflow_m3_h),Cell::Real(v.heat_recovery_eta),Cell::Real(v.fan_power_w)],VENTILATION_FLOATS)?;
        out.insert_key_float("din18599_cooling",1,&[Cell::Integer(1)],&[])?;if let Some(p)=&self.cooling.plant{out.insert_key_float("din18599_cooling_plant",1,&[Cell::Integer(1),Cell::Real(p.eer),Cell::Text(&p.energy_carrier)],PLANT_FLOATS)?;}out.insert_key_float("din18599_lighting",1,&[Cell::Integer(1),Cell::Real(self.lighting.control_factor)],LIGHTING_FLOATS)?;let r=&self.renewables;out.insert_key_float("din18599_renewables",1,&[Cell::Integer(1),Cell::Real(r.pv_area_m2),Cell::Real(r.pv_efficiency),Cell::Real(r.solar_thermal_kwh_a)],RENEWABLES_FLOATS)?;
        for (position, zone) in self.zones.iter().enumerate() {
            let id=i64::try_from(position).ok().and_then(|v|v.checked_add(1)).ok_or_else(||invalid("DIN18599 zone identity overflow"))?;
            if let Some(e)=&zone.facade_daylight {
                out.insert_key_float("din18599_facade_daylight",id,&[Cell::Integer(id),Cell::Real(e.room_depth_m),Cell::Real(e.room_width_m),Cell::Real(e.opening_width_m),Cell::Real(e.lintel_height_m),Cell::Real(e.work_plane_height_m),Cell::Integer(i64::from(e.allow_extended_depth)),Cell::Text(&e.reference)],FACADE_FLOATS)?;
            }
            if let Some(e)=&zone.lighting_room_index {
                out.insert_key_float("din18599_lighting_room_index",id,&[Cell::Integer(id),Cell::Real(e.room_length_m),Cell::Real(e.room_width_m),Cell::Real(e.luminaire_height_m),Cell::Real(e.work_plane_height_m),Cell::Text(&e.reference)],ROOM_INDEX_FLOATS)?;
            }
        }
        if let Some(e) = &r.heat_led_cogeneration {
            out.insert_key_float("din18599_cogeneration",1,&[Cell::Integer(1),Cell::Integer(i64::from(e.heat_led)),Cell::Real(e.annual_delivered_heat_kwh),Cell::Real(e.network_efficiency),Cell::Real(e.cogeneration_heat_share),Cell::Real(e.electricity_to_heat_ratio),Cell::Real(e.cogeneration_total_efficiency),Cell::Real(e.peak_heat_efficiency),Cell::Text(&e.reference)],COGENERATION_FLOATS)?;
        }
        if let Some(wind) = &r.wind_production {
            out.insert_key_float("din18599_wind_production", 1, &[Cell::Integer(1), Cell::Integer(i64::from(wind.near_building)), Cell::Real(wind.hub_height_m), Cell::Real(wind.height_exponent), Cell::Real(wind.rated_power_kw), Cell::Text(&wind.wind_source), Cell::Text(&wind.power_source)], WIND_FLOATS)?;
            for (month, speed) in (1i64..).zip(wind.wind_speed_at_10m_mps) {
                out.insert_key_float("din18599_wind_month", month, &[Cell::Integer(1), Cell::Real(speed)], PV_MONTH_FLOATS)?;
            }
            for (position, class) in wind.power_classes.iter().enumerate() {
                out.insert_float("din18599_wind_class", &[Cell::Integer(1), ordinal(position)?, class.upper_mps.map_or(Cell::Null, Cell::Real), Cell::Real(class.net_power_kw)], WIND_CLASS_FLOATS)?;
            }
        }
        if let Some(pv) = &r.pv_monthly {
            out.insert_key_float("din18599_pv_monthly", 1, &[Cell::Integer(1), Cell::Real(pv.mean_peak_power_kw), Cell::Real(pv.performance_factor), Cell::Text(pv_operating_mode(pv.operating_mode))], PV_MONTHLY_FLOATS)?;
            for (month, irradiation) in (1i64..).zip(pv.plane_irradiation_kwh_m2) {
                out.insert_key_float("din18599_pv_month", month, &[Cell::Integer(1), Cell::Real(irradiation)], PV_MONTH_FLOATS)?;
            }
        }
        if let Some(evidence) = &self.thermal_bridge_correction {
            out.insert_key("din18599_bridge_correction", 1, &[Cell::Integer(1), Cell::Text(bridge_category(evidence.category)), Cell::Integer(i64::from(evidence.coverage_confirmed))])?;
            for (position, bridge) in evidence.bridges.iter().enumerate() {
                out.insert_float("din18599_bridge_evidence", &[Cell::Integer(1), ordinal(position)?, Cell::Text(&bridge.id), Cell::Text(&bridge.source), Cell::Real(bridge.length_m), Cell::Real(bridge.actual_psi_w_mk), bridge.reference_psi_w_mk.map_or(Cell::Null, Cell::Real)], BRIDGE_FLOATS)?;
            }
        }
        for (position, statement) in self.stated_zeros.iter().flatten().enumerate() {
            out.insert_float("din18599_stated_zero", &[Cell::Integer(1), ordinal(position)?, Cell::Text(&statement.path), Cell::Text(&statement.reason)], &[])?;
        }
        if let Some(e) = &self.air_treatment_evidence {
            out.insert_key_float("din18599_air_treatment", 1, &[Cell::Integer(1), Cell::Text(e.period.wire()), Cell::Text(e.process.wire()), Cell::Real(e.indicator_kwh_per_m3_h), Cell::Real(e.airflow_m3_h), Cell::Text(&e.indicator_reference), Cell::Text(&e.airflow_reference), Cell::Text(e.scope.wire())], AIR_TREATMENT_FLOATS)?;
        }
        Ok(())
    }
    fn admit_sqlite_values(&self, control: &mut SqliteSnapshotControl<'_>, phase: SqliteSnapshotPhase) -> Result<(), ValueError> {semio_s_artifact_norm_contract::sqlite_native::schema(Din18599Snapshot::SQLITE_SCHEMA,24,32,control)?; let mut out = RowWriter::borrowed(control, phase)?; self.write_sqlite_rows(&mut out)?; out.finish_borrowed() }
}
impl ArtifactSqliteSnapshotHost for Din18599Snapshot{
 fn decode_sqlite_snapshot_native(payload:&store::io::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {let limits=control.limits();store::decode_sqlite_snapshot_record_native(payload,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(), &mut |record,snapshot_output,native| { let constructed: Result<_, ValueError> = (|| {admission::admit(record,native,limits)?;Self::__dsl_from_record_controlled(record,native)})(); *snapshot_output = Some(constructed?); Ok(()) },control,native_control,output)}
    
    fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {let add=|count:usize,size:usize|count.checked_add(size).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "Native semantic row count overflow"));if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{
  control.checkpoint(SqliteSnapshotPhase::EncodeNative,0,0)?;let wind_rows=match &self.renewables.wind_production { Some(wind)=>add(13,wind.power_classes.len())?,None=>0 };let rows=add(add(add(add(20,self.zones.len())?,self.elements.len())?,usize::from(self.cooling.plant.is_some())+13*usize::from(self.renewables.pv_monthly.is_some())+self.thermal_bridge_correction.as_ref().map_or(0, |e| 1 + e.bridges.len())+usize::from(self.air_treatment_evidence.is_some()))?,add(wind_rows,self.stated_zeros.as_ref().map_or(0,Vec::len))?)?;let mut rows=rows;for zone in &self.zones {rows=add(rows,usize::from(zone.facade_daylight.is_some())+usize::from(zone.lighting_room_index.is_some()))?;}control.check_rows(rows)?;
  self.admit_sqlite_values(control,SqliteSnapshotPhase::EncodeNative)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::encode_sqlite_snapshot_record_native(encoding,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(), &mut |native|self.__dsl_to_record_controlled(native),control,native_owner,output)}

 fn preflight_sqlite_snapshot_encoding(&self,_:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(), ValueError>{self.admit_sqlite_values(control,SqliteSnapshotPhase::EncodeNative)?;
        let mut bound=NativeEncodingBound::file_only(control)?;bound.repeated(16384,20+13*usize::from(self.renewables.pv_monthly.is_some())+self.thermal_bridge_correction.as_ref().map_or(0, |e| 1 + e.bridges.len()))?;for text in [&self.heating.energy_carrier,&self.dhw.energy_carrier,&self.climate_table.child_id,&self.climate_table.target.artifact_id,&self.climate_table.target.dialect.artifact_kind,&self.climate_table.target.dialect.standard,&self.climate_table.target.dialect.subset]{bound.repeated(text.len(),24)?;}
        if let Some(e)=&self.renewables.heat_led_cogeneration { bound.add(16384)?; bound.repeated(e.reference.len(),24)?; }
        if let Some(wind)=&self.renewables.wind_production { bound.repeated(16384,13usize.checked_add(wind.power_classes.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit,"wind row count overflow"))?)?; for text in [&wind.wind_source,&wind.power_source] { bound.repeated(text.len(),24)?; } }
        for zone in &self.zones{bound.add(16384)?;for text in [&zone.id,&zone.label_en,&zone.label_de]{bound.repeated(text.len(),24)?;}if let Some(e)=&zone.facade_daylight {bound.add(16384)?;bound.repeated(e.reference.len(),24)?;}if let Some(e)=&zone.lighting_room_index {bound.add(16384)?;bound.repeated(e.reference.len(),24)?;}}
        for element in &self.elements{bound.add(16384)?;for text in [&element.id,&element.label_en,&element.label_de,&element.zone_id]{bound.repeated(text.len(),24)?;}}
        for statement in self.stated_zeros.iter().flatten() { bound.add(16384)?; for text in [&statement.path, &statement.reason] { bound.repeated(text.len(),24)?; } }
        if let Some(e) = &self.air_treatment_evidence { bound.add(16384)?; for text in [e.period.wire(), e.process.wire(), e.indicator_reference.as_str(), e.airflow_reference.as_str(), e.scope.wire()] { bound.repeated(text.len(),24)?; } }
        if let Some(evidence) = &self.thermal_bridge_correction { for bridge in &evidence.bridges { bound.repeated(bridge.id.len(),24)?; bound.repeated(bridge.source.len(),24)?; } }
        if let Some(plant)=&self.cooling.plant{bound.add(16384)?;bound.repeated(plant.energy_carrier.len(),24)?;}bound.finish()
    }

    
    
}
impl pack::snapshot::ArtifactSqliteSnapshot for Din18599Snapshot {
const SQLITE_SCHEMA:&'static str=include_str!("🗄️.sql");
fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> { let mut out = RowWriter::new(Self::SQLITE_SCHEMA, control)?; self.write_sqlite_rows(&mut out)?; out.finish() }
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self, ValueError>{
        validate_sqlite_database_schema(database,Self::SQLITE_SCHEMA,control.limits())?;control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;
        let d=one(database,"din18599_document",11,DOCUMENT_FLOATS,false,control)?;let c=one(database,"din18599_climate_child",7,&[],true,control)?;let months=entities(database,"din18599_climate_month",4,CLIMATE_FLOATS,control)?;if months.len()!=12||(1..=12).any(|month|!months.contains_key(&month)){return Err(invalid("DIN18599 climate requires exactly the twelve calendar months"));}let mut climate=MonthlyClimate{theta_e_c:[0.0;12],g_h_w_m2:[0.0;12]};for(month,row)in&months{if row.integer(1)?!=1{return Err(invalid("DIN18599 climate month has a foreign document"));}let index=usize::try_from(month-1).map_err(|error| invalid(error.to_string()))?;climate.theta_e_c[index]=row.real(2)?;climate.g_h_w_m2[index]=row.real(3)?;}let h=one(database,"din18599_heating",7,HEATING_FLOATS,true,control)?;let w=one(database,"din18599_dhw",7,DHW_FLOATS,true,control)?;let v=one(database,"din18599_ventilation",5,VENTILATION_FLOATS,true,control)?;one(database,"din18599_cooling",2,&[],true,control)?;let plants=entities(database,"din18599_cooling_plant",4,PLANT_FLOATS,control)?;if plants.len()>1||!plants.is_empty()&&!plants.contains_key(&1){return Err(invalid("DIN18599 optional plant must have identity one"));}let plant=plants.get(&1).copied();if let Some(p)=plant{if p.integer(1)?!=1{return Err(invalid("DIN18599 plant has a foreign cooling system"));}}let l=one(database,"din18599_lighting",3,LIGHTING_FLOATS,true,control)?;let r=one(database,"din18599_renewables",5,RENEWABLES_FLOATS,true,control)?;
        let pv = entities(database, "din18599_pv_monthly", 5, PV_MONTHLY_FLOATS, control)?;
        let pv_months = entities(database, "din18599_pv_month", 3, PV_MONTH_FLOATS, control)?;
        let pv_monthly = if pv.is_empty() && pv_months.is_empty() {
            None
        } else {
            let parent = pv.get(&1).filter(|_| pv.len() == 1).ok_or_else(|| invalid("DIN18599 PV evidence requires one source record"))?;
            if parent.integer(1)? != 1 || pv_months.len() != 12 {
                return Err(invalid("DIN18599 PV evidence requires exactly twelve calendar months and a valid renewables owner"));
            }
            let mut plane_irradiation_kwh_m2 = [0.0; 12];
            for (month, irradiation) in (1i64..).zip(&mut plane_irradiation_kwh_m2) {
                let row = pv_months.get(&month).ok_or_else(|| invalid("DIN18599 PV calendar month is missing"))?;
                if row.integer(1)? != 1 { return Err(invalid("DIN18599 PV calendar month has a foreign owner")); }
                *irradiation = row.real(2)?;
            }
            Some(PvMonthlyEvidence { mean_peak_power_kw: parent.real(2)?, performance_factor: parent.real(3)?, plane_irradiation_kwh_m2, operating_mode: read_pv_operating_mode(parent.text(4)?)? })
        };
        let cogenerations=entities(database,"din18599_cogeneration",10,COGENERATION_FLOATS,control)?;
        let heat_led_cogeneration=if cogenerations.is_empty(){None}else{let e=cogenerations.get(&1).filter(|_|cogenerations.len()==1).ok_or_else(||invalid("DIN18599 cogeneration evidence requires one owner"))?;if e.integer(1)?!=1{return Err(invalid("DIN18599 cogeneration evidence has a foreign owner"))}let heat_led=match e.integer(2)?{0=>false,1=>true,_=>return Err(invalid("DIN18599 cogeneration scope is not boolean"))};Some(HeatLedCogenerationEvidence{heat_led,annual_delivered_heat_kwh:e.real(3)?,network_efficiency:e.real(4)?,cogeneration_heat_share:e.real(5)?,electricity_to_heat_ratio:e.real(6)?,cogeneration_total_efficiency:e.real(7)?,peak_heat_efficiency:e.real(8)?,reference:reconstruct_text(control,e.text(9)?)?})};
        let winds = entities(database, "din18599_wind_production", 8, WIND_FLOATS, control)?;
        let wind_months = entities(database, "din18599_wind_month", 3, PV_MONTH_FLOATS, control)?;
        let wind_classes = entities(database, "din18599_wind_class", 5, WIND_CLASS_FLOATS, control)?;
        let wind_production = if winds.is_empty() && wind_months.is_empty() && wind_classes.is_empty() { None } else {
            let parent = winds.get(&1).filter(|_| winds.len() == 1).ok_or_else(|| invalid("DIN18599 wind evidence requires one owner"))?;
            if parent.integer(1)? != 1 || wind_months.len() != 12 { return Err(invalid("DIN18599 wind evidence requires twelve months and its original owner")); }
            let near_building = match parent.integer(2)? { 0 => false, 1 => true, _ => return Err(invalid("DIN18599 wind scope is not boolean")) };
            let mut wind_speed_at_10m_mps = [0.0; 12];
            for (month, speed) in (1i64..).zip(&mut wind_speed_at_10m_mps) {
                let row = wind_months.get(&month).ok_or_else(|| invalid("DIN18599 wind month is missing"))?;
                if row.integer(1)? != 1 { return Err(invalid("DIN18599 wind month has a foreign owner")); }
                *speed = row.real(2)?;
            }
            let mut power_classes = Vec::new();
            for row in ordered(wind_classes.into_values(), control)? {
                power_classes.push(WindPowerClass { upper_mps: if row.is_null(3)? { None } else { Some(row.real(3)?) }, net_power_kw: row.real(4)? });
            }
            Some(WindProductionEvidence { near_building, hub_height_m: parent.real(3)?, height_exponent: parent.real(4)?, rated_power_kw: parent.real(5)?, wind_speed_at_10m_mps, wind_source: reconstruct_text(control, parent.text(6)?)?, power_source: reconstruct_text(control, parent.text(7)?)?, power_classes })
        };
        let bridge_parents = entities(database, "din18599_bridge_correction", 4, &[], control)?;
        let bridge_rows = entities(database, "din18599_bridge_evidence", 8, BRIDGE_FLOATS, control)?;
        let thermal_bridge_correction = if bridge_parents.is_empty() && bridge_rows.is_empty() { None } else {
            let parent = bridge_parents.get(&1).filter(|_| bridge_parents.len() == 1).ok_or_else(|| invalid("DIN18599 bridge evidence requires one correction owner"))?;
            if parent.integer(1)? != 1 { return Err(invalid("DIN18599 bridge correction has a foreign document")); }
            let coverage_confirmed = match parent.integer(3)? { 0 => false, 1 => true, _ => return Err(invalid("DIN18599 bridge coverage is not boolean")) };
            let mut bridges = Vec::new();
            for row in ordered(bridge_rows.into_values(), control)? {
                bridges.push(ThermalBridgeEvidence { id: reconstruct_text(control, row.text(3)?)?, source: reconstruct_text(control, row.text(4)?)?, length_m: row.real(5)?, actual_psi_w_mk: row.real(6)?, reference_psi_w_mk: if row.is_null(7)? { None } else { Some(row.real(7)?) } });
            }
            Some(ThermalBridgeCorrectionEvidence { category: read_bridge_category(parent.text(2)?)?, coverage_confirmed, bridges })
        };
        let mut stated: Vec<StatedZero> = Vec::new();
        let mut paths = std::collections::BTreeSet::new();
        for row in ordered(entities(database, "din18599_stated_zero", 5, &[], control)?.into_values(), control)? {
            if !paths.insert(row.text(3)?) { return Err(invalid("DIN18599 states one zero twice")); }
            stated.push(StatedZero { path: reconstruct_text(control, row.text(3)?)?, reason: reconstruct_text(control, row.text(4)?)? });
        }
        let stated_zeros = (!stated.is_empty()).then_some(stated);
        let air_records = entities(database, "din18599_air_treatment", 9, AIR_TREATMENT_FLOATS, control)?;
        let air_treatment_evidence = if air_records.is_empty() { None } else {
            let row = air_records.get(&1).filter(|_| air_records.len() == 1).ok_or_else(|| invalid("DIN18599 air treatment requires one owner"))?;
            if row.integer(1)? != 1 { return Err(invalid("DIN18599 air treatment has a foreign document")); }
            Some(AirTreatmentEvidence { period: AirTreatmentPeriod::from_wire(row.text(2)?).ok_or_else(|| invalid("DIN18599 unsupported air-treatment period"))?, process: AirTreatmentProcess::from_wire(row.text(3)?).ok_or_else(|| invalid("DIN18599 unsupported air-treatment process"))?, indicator_kwh_per_m3_h: row.real(4)?, airflow_m3_h: row.real(5)?, indicator_reference: reconstruct_text(control,row.text(6)?)?, airflow_reference: reconstruct_text(control,row.text(7)?)?, scope: AirTreatmentScope::from_wire(row.text(8)?).ok_or_else(|| invalid("DIN18599 unsupported air-treatment scope"))? })
        };
        let mut facades=entities(database,"din18599_facade_daylight",9,FACADE_FLOATS,control)?;
        let mut room_indexes=entities(database,"din18599_lighting_room_index",7,ROOM_INDEX_FLOATS,control)?;
        let mut zones=Vec::new();for z in ordered(entities(database,"din18599_zone",18,ZONE_FLOATS,control)?.into_values(),control)?{checkpoint(control,zones.len(),0)?;zones.push(ThermalZone{id:reconstruct_text(control,z.text(3)?)?,label_en:reconstruct_text(control,z.text(4)?)?,label_de:reconstruct_text(control,z.text(5)?)?,usage_profile:read_profile(z.text(6)?)?,area_m2:z.real(7)?,volume_m3:z.real(8)?,theta_i_heat_c:z.real(9)?,theta_i_cool_c:z.real(10)?,occupants:u32::try_from(z.integer(11)?).map_err(|error| invalid(error.to_string()))?,internal_gains_w_m2:z.real(12)?,lighting_power_w_m2:z.real(13)?,thermal_mass_class:read_thermal_mass(z.text(14)?)?,c_wirk_wh_m2k:z.real(15)?,fan_schedule:z.optional_text(16)?.map(read_fan_schedule).transpose()?,occupancy_profile:z.optional_text(17)?.map(read_occupancy_profile).transpose()?,facade_daylight:match facades.remove(&z.integer(0)?) { Some(e)=>{if e.integer(1)?!=z.integer(0)? {return Err(invalid("DIN18599 façade evidence has a foreign zone"))} Some(FacadeDaylightEvidence{room_depth_m:e.real(2)?,room_width_m:e.real(3)?,opening_width_m:e.real(4)?,lintel_height_m:e.real(5)?,work_plane_height_m:e.real(6)?,allow_extended_depth:match e.integer(7)? {0=>false,1=>true,_=>return Err(invalid("DIN18599 façade extension is not boolean"))},reference:reconstruct_text(control,e.text(8)?)?})},None=>None},lighting_room_index:match room_indexes.remove(&z.integer(0)?) {Some(e)=>{if e.integer(1)?!=z.integer(0)? {return Err(invalid("DIN18599 room index has a foreign zone"))} Some(LightingRoomIndexEvidence{room_length_m:e.real(2)?,room_width_m:e.real(3)?,luminaire_height_m:e.real(4)?,work_plane_height_m:e.real(5)?,reference:reconstruct_text(control,e.text(6)?)?})},None=>None}});}if !facades.is_empty() || !room_indexes.is_empty() {return Err(invalid("DIN18599 lighting evidence has a missing zone"))}
        let mut elements=Vec::new();for e in ordered(entities(database,"din18599_element",16,ELEMENT_FLOATS,control)?.into_values(),control)?{checkpoint(control,elements.len(),0)?;elements.push(EnvelopeElement{id:reconstruct_text(control,e.text(3)?)?,label_en:reconstruct_text(control,e.text(4)?)?,label_de:reconstruct_text(control,e.text(5)?)?,kind:read_kind(e.text(6)?)?,zone_id:reconstruct_text(control,e.text(7)?)?,area_m2:e.real(8)?,u_value_w_m2k:e.real(9)?,orientation_deg:e.real(10)?,tilt_deg:e.real(11)?,g_value:e.real(12)?,fc:e.real(13)?,transparent_area_ratio:if e.is_null(14)?{None}else{Some(e.real(14)?)},adjacency:read_adjacency(e.text(15)?)?});}
        let snapshot=Self{building_category:read_category(d.text(1)?)?,attachment:read_attachment(d.text(2)?)?,use_class:read_use_class(d.text(3)?)?,method:read_method(d.text(4)?)?,net_floor_area_m2:d.real(5)?,heated_volume_m3:d.real(6)?,geg_qp_factor:d.real(7)?,delta_u_wb_w_m2k:d.real(8)?,thermal_bridge_correction,air_treatment_evidence,stated_zeros,automation_class:read_automation(d.text(9)?)?,construction_state:read_construction_state(d.text(10)?)?,zones,elements,heating:HeatingSystem{generation_efficiency:h.real(2)?,distribution_efficiency:h.real(3)?,storage_efficiency:h.real(4)?,transfer_efficiency:h.real(5)?,energy_carrier:reconstruct_text(control,h.text(6)?)?},dhw:DhwSystem{dwelling_count:u32::try_from(w.integer(6)?).map_err(|error| invalid(error.to_string()))?,specific_demand_kwh_person_a:w.real(2)?,storage_loss_kwh_a:w.real(3)?,distribution_loss_kwh_a:w.real(4)?,energy_carrier:reconstruct_text(control,w.text(5)?)?},ventilation:VentilationSystem{airflow_m3_h:v.real(2)?,heat_recovery_eta:v.real(3)?,fan_power_w:v.real(4)?},cooling:CoolingSystem{plant:plant.map(|p|Ok::<_, ValueError>(CoolingPlant{eer:p.real(2)?,energy_carrier:reconstruct_text(control,p.text(3)?)?})).transpose()?},lighting:LightingSystem{control_factor:l.real(2)?},renewables:Renewables{pv_area_m2:r.real(2)?,pv_efficiency:r.real(3)?,solar_thermal_kwh_a:r.real(4)?,pv_monthly,wind_production,heat_led_cogeneration},climate,climate_table:Din18599ClimateChild::new(reconstruct_text(control,c.text(2)?)?,semio_framework_artifact_reference::ArtifactRef{artifact_id:reconstruct_text(control,c.text(3)?)?,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:reconstruct_text(control,c.text(4)?)?,standard:reconstruct_text(control,c.text(5)?)?,subset:reconstruct_text(control,c.text(6)?)?}})};control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?;Ok(snapshot)
    }
}

pub fn sqlite_codec()->store::os_store::serialization::ArtifactSqliteSnapshotCodec{<Din18599Snapshot as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec()}

#[path="🛂️admission/🦀️.rs"]
pub mod admission;

