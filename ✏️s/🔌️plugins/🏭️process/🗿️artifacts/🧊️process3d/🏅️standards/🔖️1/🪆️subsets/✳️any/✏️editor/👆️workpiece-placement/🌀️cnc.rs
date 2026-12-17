//! 🌀️ Bounded CNC router outline, retraction, workholding and swept hardware.
use semio_framework::DslValue;
use semio_s_artifact_process_process3d_inferences::cnc_router_slot::SlotPlan;
use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;

type Point = [f64;3];
type ArcSegment = (&'static str,Point,Point);

fn bounds_segments(segments: &mut Vec<ArcSegment>, role: &'static str, [minimum,maximum]: [Point;2]) {
    let point=|index:usize|std::array::from_fn(|axis|if index&(1<<axis)==0 {minimum[axis]} else {maximum[axis]});
    for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {
        segments.push((role,point(a),point(b)));
    }
}

fn arc_segments(segments: &mut Vec<ArcSegment>, role: &'static str, center: Point, radius: f64, start: f64, sweep: f64, count: u32) {
    let rim=|i:u32| {
        let angle=start+sweep*f64::from(i)/f64::from(count);
        [center[0]+radius*angle.cos(),center[1]+radius*angle.sin(),center[2]]
    };
    segments.extend((0..count).map(|i|(role,rim(i),rim(i+1))));
}

/// 🪵️ Draws the exact capsule outline and cutter rims, plus conservative spindle and head envelopes.
pub fn cnc_router_slot_ghost_json(plan: &SlotPlan, measure: &ProcessMeasure, state: &str) -> Option<String> {
    let ProcessMeasure::CncRouterSlotRoute {width,approach,flute_length,bed_min,bed_max,cup_radius,cup_one,cup_two,cup_three,datum,..}=measure else {return None;};
    let [[start,y],[end,_]]=plan.path;
    let top=datum[2];
    let radius=width*0.5;
    let mut segments=Vec::new();
    for z in [top,plan.floor] {
        arc_segments(&mut segments,"cncSlotBoundary",[start,y,z],radius,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,16);
        arc_segments(&mut segments,"cncSlotBoundary",[end,y,z],radius,-std::f64::consts::FRAC_PI_2,std::f64::consts::PI,16);
        for side in [y-radius,y+radius] { segments.push(("cncSlotBoundary",[start,side,z],[end,side,z])); }
    }
    for [x,z] in [[start,top+approach],[start,plan.floor],[end,plan.floor],[end,top+approach]] {
        for ring_z in [z,z+flute_length] {
            arc_segments(&mut segments,"cncEndMill",[x,y,ring_z],radius,0.0,std::f64::consts::TAU,24);
        }
    }
    let path=[[start,y,top+approach],[start,y,plan.floor],[end,y,plan.floor],[end,y,top+approach]];
    segments.extend(path.windows(2).map(|pair|("cncPlungeFeedRetract",pair[0],pair[1])));
    for [x,y] in [cup_one,cup_two,cup_three] {
        arc_segments(&mut segments,"cncVacuumCup",[*x,*y,bed_max[2]],*cup_radius,0.0,std::f64::consts::TAU,24);
    }
    for (role,bounds) in [("cncBed",[*bed_min,*bed_max]),("cncSpindleSweep",plan.spindle),("cncDustHeadSweep",plan.head)] {
        bounds_segments(&mut segments,role,bounds);
    }
    let point=|point:Point|DslValue::Array(point.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),
        ("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),
        ("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}
