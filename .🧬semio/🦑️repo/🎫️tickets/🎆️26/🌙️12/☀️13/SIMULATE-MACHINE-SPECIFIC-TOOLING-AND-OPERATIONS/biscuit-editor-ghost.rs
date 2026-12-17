/// 🌙️ Shows both wheel limits, the admitted crescent chord, the fence and the drive guard.
pub fn biscuit_joiner_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::biscuit_joiner::Plan, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let mut segments = Vec::new();
    let radius = (plan.wheel[1][0]-plan.wheel[0][0])*0.5;
    for center in [plan.retract,plan.cut] {
        let ring = |i:u32,z| {
            let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
            [center[0]+radius*angle.cos(),center[1]+radius*angle.sin(),z]
        };
        for z in [plan.wheel[0][2],plan.wheel[1][2]] {
            segments.extend((0..24).map(|i|("biscuitWheel",ring(i,z),ring(i+1,z))));
        }
    }
    let edges = [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];
    for (role,[min,max]) in [("biscuitGuard",plan.guard),("biscuitFence",plan.fence)] {
        let corner=|at:usize| std::array::from_fn(|axis| if at&(1<<axis)==0{min[axis]}else{max[axis]});
        segments.extend(edges.map(|(a,b)|(role,corner(a),corner(b))));
    }
    segments.push(("biscuitFeed",plan.retract,plan.cut));
    let y=plan.guard[1][1];
    let [a,b]=plan.chord;
    segments.push(("biscuitChord",[a,y,plan.cut[2]],[b,y,plan.cut[2]]));
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
