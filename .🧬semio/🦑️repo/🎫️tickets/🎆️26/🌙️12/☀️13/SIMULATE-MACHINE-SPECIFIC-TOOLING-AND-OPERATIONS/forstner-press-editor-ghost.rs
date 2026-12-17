/// 💠 Shows the Forstner rim, center spur and chuck at the admitted depth stop.
pub fn forstner_bore_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::forstner_bore::Plan, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let mut segments = Vec::new();
    for (role, part) in [("forstnerRim",plan.bore), ("forstnerSpur",plan.spur), ("forstnerChuck",plan.chuck)] {
        let ring = |i:u32,z| {
            let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
            [part.axis[0]+part.radius*angle.cos(),part.axis[1]+part.radius*angle.sin(),z]
        };
        segments.extend((0..24).map(|i|(role, ring(i,part.top),ring(i+1,part.top))));
        if role=="forstnerSpur" {
            segments.extend((0..24).step_by(6).map(|i|(role,ring(i,part.top),[part.axis[0],part.axis[1],part.bottom])));
        } else {
            segments.extend((0..24).map(|i|(role,ring(i,part.bottom),ring(i+1,part.bottom))));
            segments.extend((0..24).step_by(6).map(|i|(role,ring(i,part.top),ring(i,part.bottom))));
        }
    }
    let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
