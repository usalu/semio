//! 💎️ Tangent wire loop, axle-Z sheaves and guarded carriage preview.

use semio_s_artifact_process_process3d_inferences::diamond_wire::{DiamondWirePlan,DiamondWireRig};
use std::f64::consts::{FRAC_PI_2,PI,TAU};

/// 🖼️ One physical or conservative-envelope edge in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiamondWirePreviewSegment {
    pub from:[f64;3],
    pub to:[f64;3],
    pub role:&'static str,
}

fn edge(from:[f64;3],to:[f64;3],role:&'static str,out:&mut Vec<DiamondWirePreviewSegment>) {
    out.push(DiamondWirePreviewSegment {from,to,role});
}

fn box_edges(bounds:[[f64;3];2],role:&'static str,out:&mut Vec<DiamondWirePreviewSegment>) {
    let [lo,hi]=bounds;
    let v:[[f64;3];8]=std::array::from_fn(|i|[
        if i&1==0 {lo[0]} else {hi[0]},if i&2==0 {lo[1]} else {hi[1]},if i&4==0 {lo[2]} else {hi[2]},
    ]);
    for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {edge(v[a],v[b],role,out);}
}

/// 🪢️ Shows two full tangent loop stations, true sheaves and separate guarded swept envelopes.
pub fn diamond_wire_preview_segments(rig:DiamondWireRig,plan:&DiamondWirePlan)->Option<Vec<DiamondWirePreviewSegment>> {
    let w=rig.wire_diameter/2.0;
    let [a,b]=rig.guide_y;
    let [lower,upper,upper_return,drive]=plan.sheaves;
    let (s,t)=(rig.station,rig.return_x);
    if ![w,a,b,s,t,rig.approach_z,rig.finish_z].into_iter().all(f64::is_finite) || w<=0.0 {return None;}
    let mut out=Vec::new();
    for z in [rig.approach_z,rig.finish_z] {
        for side in [-w,w] {
            edge([s+side,a,z],[s+side,b,z],"diamondCutWire",&mut out);
            edge([t+side,drive.center[1],z],[t+side,b,z],"diamondReturnWire",&mut out);
            edge([lower.center[0],a-lower.pitch_radius+side,z],[drive.center[0],a-lower.pitch_radius+side,z],"diamondConnector",&mut out);
            edge([upper.center[0],b+upper.pitch_radius+side,z],[upper_return.center[0],b+upper.pitch_radius+side,z],"diamondConnector",&mut out);
        }
        for (wheel,begin,end) in [
            (lower,-FRAC_PI_2,-PI),(upper,PI,FRAC_PI_2),
            (upper_return,FRAC_PI_2,0.0),(drive,0.0,-FRAC_PI_2),
        ] {
            for side in [-w,w] {
                let radius=wheel.pitch_radius+side;
                if !radius.is_finite() || radius<=0.0 {return None;}
                let point=|theta:f64|[wheel.center[0]+radius*theta.cos(),wheel.center[1]+radius*theta.sin(),z];
                for i in 0..8 {
                    let x=begin+(end-begin)*f64::from(i)/8.0;
                    let y=begin+(end-begin)*f64::from(i+1)/8.0;
                    edge(point(x),point(y),"diamondWrappedWire",&mut out);
                }
            }
            let radius=wheel.pitch_radius-w;
            for side in [-wheel.width/2.0,wheel.width/2.0] {
                let point=|theta:f64|[wheel.center[0]+radius*theta.cos(),wheel.center[1]+radius*theta.sin(),z+side];
                for i in 0..12 {
                    let x=TAU*f64::from(i)/12.0;let y=TAU*f64::from(i+1)/12.0;
                    edge(point(x),point(y),if wheel.driven {"diamondDriveSheave"} else {"diamondGuideSheave"},&mut out);
                }
            }
        }
    }
    box_edges(plan.cut_wire,"diamondCutSweep",&mut out);
    box_edges(plan.return_wire,"diamondReturnSweep",&mut out);
    for bounds in plan.connectors {box_edges(bounds,"diamondConnectorSweep",&mut out);}
    for bounds in plan.sheave_sweeps {box_edges(bounds,"diamondSheaveSweep",&mut out);}
    box_edges(plan.drive_housing_sweep,"diamondMotorSweep",&mut out);
    for bounds in plan.rails {box_edges(bounds,"diamondRail",&mut out);}
    Some(out)
}
