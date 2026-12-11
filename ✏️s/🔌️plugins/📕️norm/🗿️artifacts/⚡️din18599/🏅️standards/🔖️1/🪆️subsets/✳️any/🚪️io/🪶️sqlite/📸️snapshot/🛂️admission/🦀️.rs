//! ⚡️ Borrowed building, climate and actual child-reference cells before typed ownership.
use crate::sqlite::snapshot::*;
use semio_framework_dsl_record::{RecordValue as R,FieldValue as F};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_s_artifact_norm_contract::sqlite_native as n;
use semio_s_artifact_norm_contract::sqlite_native::Column::*;
fn plant(root:&R)->Result<Option<&R>,ValueError>{let cooling=n::record(n::field(root,14)?)?;match n::field(cooling,0)?{F::Absent=>Ok(None),value=>n::record(value).map(Some)}}
fn pv_evidence(root: &R) -> Result<Option<&R>, ValueError> {
    let renewables = n::record(n::field(root, 16)?)?;
    match n::field(renewables, 3)? {
        F::Absent => Ok(None),
        value => n::record(value).map(Some),
    }
}
fn bridge_evidence(root: &R) -> Result<Option<&R>, ValueError> {
    match n::field(root, 19)? { F::Absent => Ok(None), value => n::record(value).map(Some) }
}
fn air_evidence(root:&R)->Result<Option<&R>,ValueError>{match n::field(root,20)?{F::Absent=>Ok(None),value=>n::record(value).map(Some)}}
fn count(root:&R)->Result<usize,ValueError>{let rows=n::add(20,n::list(n::field(root,9)?)?.len())?;n::add(n::add(rows,n::list(n::field(root,10)?)?.len())?,usize::from(air_evidence(root)?.is_some())+usize::from(plant(root)?.is_some())+13*usize::from(pv_evidence(root)?.is_some())+bridge_evidence(root)?.map_or(Ok(0), |e| n::add(1,n::list(n::field(e,2)?)?.len()))?)}
fn write(root:&R,out:&mut RowWriter<'_,'_>)->Result<(),ValueError>{
 out.insert_key_float("din18599_document",1,&n::cells(root,[Enumeration(0,&["Residential","NonResidential"]),Enumeration(1,&["Detached","SemiDetached","EndTerrace","MidTerrace"]),Enumeration(2,&["Residential","Office","School","ResidentialUpToTwoDwellings","ResidentialMultifamily"]),Enumeration(3,&["DetailedMonthly","Tabular"]),Real(4),Real(5),Real(6),Real(7),Enumeration(8,&["A","B","C","D"])])?,DOCUMENT_FLOATS)?;
 let climate=n::record(n::field(root,17)?)?;let theta=n::tuple(n::field(climate,0)?,12)?;let irradiance=n::tuple(n::field(climate,1)?,12)?;for(month,(theta,g))in(1i64..).zip(theta.iter().zip(irradiance)){out.insert_key_float("din18599_climate_month",month,&[Cell::Integer(1),Cell::Real(n::real(theta)?),Cell::Real(n::real(g)?)],CLIMATE_FLOATS)?;}
 let child=n::record(n::field(root,18)?)?;let target=n::record(n::field(child,1)?)?;out.insert_key("din18599_climate_child",1,&[Cell::Integer(1),Cell::Text(n::text(n::field(child,0)?)?),Cell::Text(n::text(n::field(target,0)?)?),Cell::Text(n::text(n::field(target,1)?)?),Cell::Text(n::text(n::field(target,2)?)?),Cell::Text(n::text(n::field(target,3)?)?)])?;
 for(index,z)in n::list(n::field(root,9)?)?.iter().enumerate(){let z=n::record(z)?;let mut cells=[Cell::Null;14];cells[..13].copy_from_slice(&n::cells(z,[Text(0),Text(1),Text(2),Enumeration(3,&["WFH","Office","School"]),Real(4),Real(5),Real(6),Real(7),Unsigned(8,u32::MAX as u64),Real(9),Real(10),Enumeration(11,&["Light","Medium","Heavy","Custom"]),Real(12)])?);cells[13]=match n::field(z,13)?{F::Absent=>Cell::Null,value=>Cell::Text(n::enumeration(value,&["individualOffice2018","groupOffice2018","classroomOrKindergarten2018"])?) };n::entity(out,"din18599_zone",1,index,&cells,ZONE_FLOATS)?;}
 for(index,e)in n::list(n::field(root,10)?)?.iter().enumerate(){let e=n::record(e)?;let mut cells=[Cell::Null;13];cells[..11].copy_from_slice(&n::cells(e,[Text(0),Text(1),Text(2),Enumeration(3,&["Wall","Roof","Floor","Door","Window","CurtainWall","RoofGlazing","RoofDome","GlazedDoor","GroundSlabPerimeter","GroundSlabInterior","RoofWindow","RooflightStrip"]),Text(4),Real(5),Real(6),Real(7),Real(8),Real(9),Real(10)])?);cells[11]=match n::field(e,11)?{F::Absent=>Cell::Null,value=>Cell::Real(n::real(value)?)};cells[12]=Cell::Text(n::enumeration(n::field(e,12)?,&["Outdoor","Ground","Unheated","Heated","UnheatedAttic"]) ?);n::entity(out,"din18599_element",1,index,&cells,ELEMENT_FLOATS)?;}
 n::keyed(out,"din18599_heating",1,&n::cells(n::record(n::field(root,11)?)?,[Real(0),Real(1),Real(2),Real(3),Text(4)])?,HEATING_FLOATS)?;
 n::keyed(out,"din18599_dhw",1,&n::cells(n::record(n::field(root,12)?)?,[Real(1),Real(2),Real(3),Text(4),Unsigned(0,u32::MAX as u64)])?,DHW_FLOATS)?;
 n::keyed(out,"din18599_ventilation",1,&n::cells(n::record(n::field(root,13)?)?,[Real(0),Real(1),Real(2)])?,VENTILATION_FLOATS)?;
 out.insert_key("din18599_cooling",1,&[Cell::Integer(1)])?;if let Some(plant)=plant(root)?{n::keyed(out,"din18599_cooling_plant",1,&n::cells(plant,[Real(0),Text(1)])?,PLANT_FLOATS)?;}
 n::keyed(out,"din18599_lighting",1,&n::cells(n::record(n::field(root,15)?)?,[Real(0)])?,LIGHTING_FLOATS)?;
 n::keyed(out,"din18599_renewables",1,&n::cells(n::record(n::field(root,16)?)?,[Real(0),Real(1),Real(2)])?,RENEWABLES_FLOATS)?;
    if let Some(pv) = pv_evidence(root)? {
        n::keyed(out, "din18599_pv_monthly", 1, &n::cells(pv, [Real(0), Real(1)])?, PV_MONTHLY_FLOATS)?;
        let months = n::tuple(n::field(pv, 2)?, 12)?;
        for (month, irradiation) in (1i64..).zip(months) {
            out.insert_key_float("din18599_pv_month", month, &[Cell::Integer(1), Cell::Real(n::real(irradiation)?)], PV_MONTH_FLOATS)?;
        }
    }
    if let Some(evidence) = bridge_evidence(root)? {
        n::keyed(out, "din18599_bridge_correction", 1, &n::cells(evidence, [Enumeration(0, &["A", "B"]), Boolean(1)])?, &[])?;
        for (index, bridge) in n::list(n::field(evidence, 2)?)?.iter().enumerate() {
            let bridge = n::record(bridge)?;
            let mut cells = [Cell::Null; 5];
            cells[..4].copy_from_slice(&n::cells(bridge, [Text(0), Text(1), Real(2), Real(3)])?);
            cells[4] = match n::field(bridge, 4)? { F::Absent => Cell::Null, value => Cell::Real(n::real(value)?) };
            n::entity(out, "din18599_bridge_evidence", 1, index, &cells, BRIDGE_FLOATS)?;
        }
    }
    if let Some(e) = air_evidence(root)? {
        out.insert_key_float("din18599_air_treatment",1,&[Cell::Integer(1),Cell::Text(n::text(n::field(e,0)?)?),Cell::Text(n::text(n::field(e,1)?)?),Cell::Real(n::real(n::field(e,2)?)?),Cell::Real(n::real(n::field(e,3)?)?),Cell::Text(n::text(n::field(e,4)?)?),Cell::Text(n::text(n::field(e,5)?)?),Cell::Text(n::text(n::field(e,6)?)?)],AIR_TREATMENT_FLOATS)?;
    }
    Ok(())
}
/// 🛂️ Seventeen authored SQL tables and complete copied semantic controls.
pub fn admit(root:&R,native:&mut NativeDecodeControl<'_>,limits:store::sqlite_snapshot::SqliteDatabaseLimits)->Result<(),ValueError>{n::admit(root,native,limits,Din18599Snapshot::SQLITE_SCHEMA,17,31,count(root)?,write)}
