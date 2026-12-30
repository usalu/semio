//! 🧪 Grant and exact one-layer conduction tests for the detached continuation.

use super::*;
use semio_framework_value::RetainedCloneGrant;

#[test]
fn denied_turns_preserve_the_owner_and_funded_turns_match_resistance() {
    let host=DoorHostScalars { door_id:8,host_id:10,zone_id:2,normal:[0.0,-1.0,0.0],tilt_deg:90.0,azimuth_deg:180.0,sun_exposed:true,wind_exposed:true,north_axis_deg:0.0 };
    let layer=DoorLayerScalars { thickness_m:2.290965,conductivity_w_m_k:1.0,density_kg_m3:0.0,specific_heat_j_kg_k:0.0,solar_absorptance:0.75,thermal_absorptance:0.9,roughness_multiplier:1.0 };
    let vertices=[[1.0,0.0,2.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[2.0,0.0,2.0]];
    let seed=DoorSeed { host:&host,layer:&layer,vertices_m:&vertices,balance_step_s:900.0 };
    let full=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1024,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1 };
    let mut work=FundedDoorWork::default();
    for _ in 0..32 {
        let before=work.clone();
        for denied in [RetainedCloneGrant{maximum_items:0,..full},RetainedCloneGrant{maximum_copy_bytes:work.next_copy_bytes().saturating_sub(1),..full},RetainedCloneGrant{maximum_depth:0,..full}] {
            let (done,progress)=work.advance(&seed,denied).unwrap();
            assert!(!done); assert_eq!(progress,Default::default()); assert_eq!(work,before);
        }
        let (done,progress)=work.advance(&seed,full).unwrap();
        assert_eq!(progress.copied_items,1); assert!(progress.copied_bytes<=full.maximum_copy_bytes);
        assert_eq!(progress.retained_capacity_bytes,0); assert_eq!(progress.released_bytes,0);
        if done { break; }
    }
    assert_eq!(work.stage,DoorWorkStage::Ready);
    assert_eq!(work.polygon,vertices); assert!((work.area_m2-2.0).abs()<1e-12);
    assert_eq!(work.segments,1); assert!((work.conductance[0]-1.0/2.290965).abs()<1e-12);
    assert_eq!(work.capacitance[0],0.0); assert_eq!(work.capacitance[1],0.0);
}
