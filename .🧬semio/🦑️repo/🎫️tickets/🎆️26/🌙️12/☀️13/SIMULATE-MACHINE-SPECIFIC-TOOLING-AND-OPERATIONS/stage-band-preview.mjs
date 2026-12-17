import fs from 'node:fs/promises';
import { createPatch } from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
let patches=[];async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs',s=>{
 let a='/// 📐️ The ghost of the upcoming measure';let i=s.indexOf(a);if(i<0)throw Error('preview anchor');
 let f=`/// 🪚️ Renders both circular kerf edges and the upright band at its current contact.
pub fn band_saw_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::band_saw::BandSawPlan, state: &str) -> String {
    let mut segments = Vec::new();
    let arc = &plan.arc;
    let point = |radius: f64, angle: f64, z: f64| [arc.center[0] + radius * angle.cos(), arc.center[1] + radius * angle.sin(), z];
    for profile in &plan.pieces {
        let origin = profile.outline[profile.arc_index];
        let start = (origin[1] - arc.center[1]).atan2(origin[0] - arc.center[0]);
        for z in plan.levels {
            for i in 0..48 { let a = start + profile.sweep_angle * f64::from(i) / 48.0; let b = start + profile.sweep_angle * f64::from(i+1) / 48.0; segments.push((point(profile.radius,a,z), point(profile.radius,b,z))); }
        }
        for angle in [start,start+profile.sweep_angle] { segments.push((point(profile.radius,angle,plan.levels[0]),point(profile.radius,angle,plan.levels[1]))); }
    }
    let end = arc.start_angle + arc.sweep_angle;
    let tip = point(arc.radius,end,plan.levels[1]);
    let tangent = [-end.sin() * arc.sweep_angle.signum(), end.cos() * arc.sweep_angle.signum()];
    let rear = [tip[0] - tangent[0] * plan.blade_width, tip[1] - tangent[1] * plan.blade_width, tip[2]];
    segments.push((tip,rear));
    segments.push(([tip[0],tip[1],plan.levels[0]],[tip[0],tip[1],plan.levels[1]]));
    segments.push(([rear[0],rear[1],plan.levels[0]],[rear[0],rear[1],plan.levels[1]]));
    let coord = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from,to)| DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("bandSawCurve".into())),("state".into(),DslValue::String(state.into())),("from".into(),coord(from)),("to".into(),coord(to))])).collect::<Vec<_>>();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

`;
 s=s.slice(0,i)+f+s.slice(i);return rep(s,'ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } => return None,','ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } | ProcessMeasure::BandSawCurve { .. } => return None,');
});
await edit('✏️editor/🪟️editor-impl/🦀️.rs',s=>rep(s,'hover.capability(), hover.anchor(), view_state.locale)?','hover.capability(), hover.anchor(), hover.curve_point(), view_state.locale)?'));
await edit('✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs',s=>{
 s=rep(s,'position, chosen, None, locale)','position, chosen, None, None, locale)');
 s=rep(s,'anchor: Option<[f64; 3]>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {','anchor: Option<[f64; 3]>, curve_point: Option<[f64; 3]>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {');
 s=rep(s,'    let mut assessment = position.filter(|_| !routed)', '    let band_saw = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }));\n    let mut assessment = position.filter(|_| !routed && !band_saw)');
 let a='    let ghost = bend_ghost.or(shear_ghost)';let i=s.indexOf(a);if(i<0)throw Error('ghost anchor');
 let insert=`    let band_plan = anchor.zip(curve_point).zip(position).and_then(|((start, mid), end)| {
        let (_, capability) = active_capability.filter(|_| band_saw)?;
        let mut measure = semio_s_artifact_process_process3d_inferences::measure_for_capability(capability, Some(start));
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { return None; };
        let _ = path;
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        let end = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&input,end)?;
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { return None; };
        *path = [[0.0,0.0], [mid[0]-start[0],mid[1]-start[1]], [end[0]-start[0],end[1]-start[1]]];
        semio_s_artifact_process_process3d_inferences::band_saw_plan_at(&scene,cursor,&input,&measure).ok()
    });
    let band_ghost = band_plan.as_ref().map(|plan| placement::band_saw_ghost_json(plan,"ok"));
`;
 s=s.slice(0,i)+insert+s.slice(i);
 s=rep(s,'    let ghost = bend_ghost.or(shear_ghost)','    let ghost = band_ghost.or(bend_ghost).or(shear_ghost)');
 s=rep(s,'    let route_instruction = routed.then(|| match anchor.zip(position) {','    let band_instruction = band_saw.then(|| if anchor.is_none() { if labels.is_de() { "Eintrittskante wählen" } else { "Choose the entry edge" } } else if curve_point.is_none() { if labels.is_de() { "Kurvenpunkt wählen" } else { "Choose the curve point" } } else if band_plan.is_none() { if labels.is_de() { "Austrittskante wählen; ungültige Kontur" } else { "Choose the exit edge; contour is invalid" } } else { if labels.is_de() { "Austrittskante wählen" } else { "Choose the exit edge" } });\n    let route_instruction = routed.then(|| match anchor.zip(position) {');
 return rep(s,'route_instruction.or_else(|| notice.as_ref()', 'band_instruction.or(route_instruction).or_else(|| notice.as_ref()');
});
await fs.writeFile(new URL('./band-preview.patch',import.meta.url),patches.join(''));console.log('preview staged');
