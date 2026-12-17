//! ⛓️ Physical chain-bar, chassis and full-travel preview geometry.

use semio_s_artifact_process_process3d_inferences::chain_bar::{ChainFamily, ChainPlan, ChainTool};

/// 🖼️ One visible guide, chain, machine or sweep edge in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainPreviewSegment {
    pub from: [f64;3],
    pub to: [f64;3],
    pub role: &'static str,
}

/// 📦️ Physical full-bar travel envelope anchored under the housing.
pub fn full_bar_sweep(tool: ChainTool, station: f64, feed: [f64;2], housing_bottom: f64) -> Option<[[f64;3];2]> {
    let radius=tool.bar_width/2.0;
    if ![station,feed[0],feed[1],housing_bottom,tool.bar_length,tool.kerf,radius].into_iter().all(f64::is_finite)
        || radius<=0.0 || tool.kerf<=0.0 || tool.bar_length<=2.0*radius || feed[1]<=feed[0] {return None;}
    let bounds=[[feed[0]-radius,station-tool.kerf/2.0,housing_bottom-tool.bar_length],
                [feed[1]+radius,station+tool.kerf/2.0,housing_bottom]];
    if bounds.into_iter().flatten().all(f64::is_finite) && (0..3).all(|axis|bounds[0][axis]<bounds[1][axis]) {Some(bounds)} else {None}
}

fn box_edges(bounds:[[f64;3];2],role:&'static str,segments:&mut Vec<ChainPreviewSegment>) {
    let [lo,hi]=bounds;
    let corners:[[f64;3];8]=std::array::from_fn(|i|[
        if i&1==0 {lo[0]} else {hi[0]},if i&2==0 {lo[1]} else {hi[1]},if i&4==0 {lo[2]} else {hi[2]},
    ]);
    for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {
        segments.push(ChainPreviewSegment {from:corners[a],to:corners[b],role});
    }
}

/// 🪚️ Shows both physical bar stations, distinct chassis and the conservative full-feed envelopes.
pub fn chain_saw_preview_segments(plan:&ChainPlan,tool:ChainTool,station:f64,feed:[f64;2])->Option<Vec<ChainPreviewSegment>> {
    let top=plan.housing_envelope[0][2];
    let sweep=full_bar_sweep(tool,station,feed,top)?;
    if sweep!=plan.loop_envelope {return None;}
    let blade_role=match tool.family {ChainFamily::Timber=>"timberChain",ChainFamily::Diamond=>"diamondChain"};
    let radius=tool.bar_width/2.0;
    let upper=top-radius; let lower=top-tool.bar_length+radius;
    let mut segments=Vec::new();
    for x in feed {
        let point=|side:f64,center:f64,angle:f64|[x+radius*angle.cos(),station+side,center+radius*angle.sin()];
        for side in [-tool.kerf/2.0,tool.kerf/2.0] {
            for (center,base) in [(upper,0.0),(lower,std::f64::consts::PI)] {
                for i in 0..12 {
                    let a=base+std::f64::consts::PI*f64::from(i)/12.0;
                    let b=base+std::f64::consts::PI*f64::from(i+1)/12.0;
                    segments.push(ChainPreviewSegment {from:point(side,center,a),to:point(side,center,b),role:blade_role});
                }
            }
            for sign in [-1.0,1.0] {
                segments.push(ChainPreviewSegment {from:[x+sign*radius,station+side,lower],to:[x+sign*radius,station+side,upper],role:blade_role});
                for i in 1..=6 {
                    let z=lower+(upper-lower)*f64::from(i)/7.0;
                    segments.push(ChainPreviewSegment {from:[x+sign*radius,station+side,z],to:[x+sign*radius*0.8,station+side,z+(upper-lower)/50.0],role:blade_role});
                }
            }
        }
        let h=tool.housing;
        box_edges([[x-h[0]/2.0,plan.housing_envelope[0][1],top],[x+h[0]/2.0,plan.housing_envelope[1][1],top+h[2]]],"chainHousing",&mut segments);
        let h=tool.handle;
        box_edges([[x-h[0]/2.0,plan.handle_envelope[0][1],top],[x+h[0]/2.0,plan.handle_envelope[1][1],top+h[2]]],"chainHandle",&mut segments);
    }
    box_edges(sweep,"chainBarSweep",&mut segments);
    box_edges(plan.housing_envelope,"chainHousingSweep",&mut segments);
    box_edges(plan.handle_envelope,"chainHandleSweep",&mut segments);
    Some(segments)
}
