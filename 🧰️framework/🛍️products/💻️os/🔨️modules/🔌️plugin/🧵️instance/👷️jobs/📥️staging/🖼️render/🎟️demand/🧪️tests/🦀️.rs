//! 🧪️ Shared render demand cases include large capacity and independent refusal currencies.
use super::*;
#[test]fn neutral_original_render_quotes(){let rows:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();for row in rows["cases"].as_array().unwrap(){let d=&row["demand"];let demand=RetirementDemand{copy_bytes:d["copyBytes"].as_u64().unwrap()as usize,capacity_bytes:d["capacityBytes"].as_u64().unwrap()as usize,release_bytes:d["releaseBytes"].as_u64().unwrap()as usize,depth:d["depth"].as_u64().unwrap()as usize};let grant=|g:&serde_json::Value|RetainedCloneGrant{maximum_items:g["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:g["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:g["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:g["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:g["maximumDepth"].as_u64().unwrap()as usize};let actual=match render_readiness(demand,grant(&row["remaining"]),grant(&row["total"]),row["cancelled"].as_bool().unwrap_or(false)){RenderReadiness::Enter=>"enter",RenderReadiness::Pending=>"pending",RenderReadiness::Refused=>"refused",RenderReadiness::Cancelled=>"cancelled"};assert_eq!(actual,row["expected"].as_str().unwrap(),"{}",row["name"]);}}

#[test]
fn exact_render_turn_respects_items_fuel_and_original_stock() {
    let demand = semio_framework_job::OriginalConstructionDemand {
        items: 4, copy_bytes: 6000, capacity_bytes: 2048, release_bytes: 0, depth: 3,
    };
    let grant = RetainedCloneGrant {
        maximum_items: 4, maximum_copy_bytes: 6000, maximum_capacity_bytes: 2048,
        maximum_release_bytes: 0, maximum_depth: 3,
    };
    let quote = (demand, 8);
    let funded = (grant, 8);
    let short = (RetainedCloneGrant { maximum_items: 3, ..grant }, 8);
    assert_eq!(render_turn_readiness(quote, funded, funded, funded, false), RenderReadiness::Enter);
    assert_eq!(render_turn_readiness(quote, short, funded, funded, false), RenderReadiness::Pending);
    assert_eq!(render_turn_readiness(quote, (grant, 7), funded, funded, false), RenderReadiness::Pending);
    assert_eq!(render_turn_readiness(quote, short, short, funded, false), RenderReadiness::Refused);
    assert_eq!(render_turn_readiness(quote, short, funded, short, false), RenderReadiness::Refused);
    assert_eq!(render_turn_readiness(quote, (grant, 7), funded, (grant, 7), false), RenderReadiness::Refused);
    assert_eq!(render_turn_readiness(quote, funded, funded, funded, true), RenderReadiness::Cancelled);
}
