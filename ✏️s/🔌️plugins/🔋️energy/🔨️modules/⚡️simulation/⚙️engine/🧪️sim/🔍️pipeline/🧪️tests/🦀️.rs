//! 🧪️ Zone multipliers book central-air purchases once without turning them into ideal energy.
use super::*;
use crate::results::ledger::{carrier_kwh,end_use_kwh,EndUse};

#[test]
fn central_air_zone_and_facility_results_do_not_double_book_purchases() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let rows=law["zones"].as_array().unwrap();
 let mut model=crate::model::test_model_single_zone();model.zones[0].multiplier=2;let mut zone=model.zones[0].clone();zone.id=crate::model::EntityId(2);zone.multiplier=3;model.zones.push(zone);let mut ideal=model.ideal_loads[0].clone();ideal.zone_id=crate::model::EntityId(2);model.ideal_loads.push(ideal);
 let plan=LedgerPlan::from_model(&model,&[1.0,1.0],"fixture",false,(2026,1,1),1);let mut ledger=Ledger::admit(&plan).unwrap();ledger.begin_hour(1,20.0);
 for(index,row)in rows.iter().enumerate(){let number=|key:&str|row[key].as_f64().unwrap_or(0.0);let mut state=ZoneState::new(20.0,0.008);state.delivered.heating_w=number("heating_w");state.delivered.equipment_heating_w=number("equipment_heating_w");state.delivered.cooling_w=number("cooling_w");state.delivered.equipment_cooling_w=number("equipment_cooling_w");state.delivered.fan_w=number("fan_w");state.delivered.heating_electric_w=number("heating_electric_w");state.delivered.heating_gas_w=number("heating_gas_w");state.delivered.cooling_electric_w=number("cooling_electric_w");record_zone_hour(&mut ledger,index,row["multiplier"].as_u64().unwrap() as u32,&state);}
 for(carrier,end_use,watts)in crate::kernel::DeliveredEnergy::default().facility_purchases(){ledger.book(carrier,end_use,watts);}ledger.end_hour();let expected=&law["expected_kwh"];let near=|actual:f64,key:&str|assert!((actual-expected[key].as_f64().unwrap()).abs()<1e-8,"{key}: {actual}");
 near(carrier_kwh(ledger.bytes(),Carrier::Electricity),"electricity");near(carrier_kwh(ledger.bytes(),Carrier::NaturalGas),"gas");near(carrier_kwh(ledger.bytes(),Carrier::IdealHeating),"ideal_heating");near(carrier_kwh(ledger.bytes(),Carrier::IdealCooling),"ideal_cooling");near(end_use_kwh(ledger.bytes(),EndUse::Fans),"fan");near(end_use_kwh(ledger.bytes(),EndUse::Heating),"heating");near(end_use_kwh(ledger.bytes(),EndUse::Cooling),"cooling");
}
