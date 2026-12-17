import fs from 'node:fs/promises';
import { createPatch } from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
let patches=[];async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('✏️editor/🫧️transient/👆️placement/🦀️.rs',s=>{
 s=rep(s,'    anchor: Option<[f64; 3]>,\n}', '    anchor: Option<[f64; 3]>,\n    curve_point: Option<[f64; 3]>,\n}');
 s=rep(s,'capability_id, anchor });','capability_id, anchor, curve_point });');
 s=rep(s,'anchor: Option<[f64; 3]> },','anchor: Option<[f64; 3]>, curve_point: Option<[f64; 3]> },');
 s=rep(s,'    pub(super) fn anchor(&self) -> Option<[f64; 3]> { self.anchor }','    pub(super) fn anchor(&self) -> Option<[f64; 3]> { self.anchor }\n    pub(super) fn curve_point(&self) -> Option<[f64; 3]> { self.curve_point }');
 let a='            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none()';let i=s.indexOf(a);if(i<0)throw Error('gesture anchor');
 let insert=`            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.curve_point.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })) => {
                if !payload.position.iter().all(|value| value.is_finite()) { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
                if previous.anchor.is_none() {
                    let ids = input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or_default();
                    let selected = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot, ids);
                    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(input.snapshot);
                    let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&selected).and_then(|(producer, _)| input.snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                    let cursor = input.config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                    let Some(point) = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&selected,payload.position) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                    PlacementHover { anchor: Some(point), position: Some(point), ..previous.clone() }
                } else {
                    let anchor = previous.anchor.expect("anchor");
                    let tolerance = 8.0 * f32::EPSILON as f64 * anchor[2].abs().max(1.0);
                    if (payload.position[2] - anchor[2]).abs() > tolerance { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
                    PlacementHover { curve_point: Some(payload.position), position: Some(payload.position), ..previous.clone() }
                }
            }
`;
 return s.slice(0,i)+insert+s.slice(i);
});
await edit('✏️editor/🧵️retained-commands/🦀️.rs',s=>{
 let a='            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) {';let i=s.indexOf(a);if(i<0)throw Error('retained anchor');
 let insert=`            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })) {
                let (Some(anchor), Some(mid)) = (hover.anchor(), hover.curve_point()) else { return Ok(Emit::default()); };
                let mut measure = semio_s_artifact_process_process3d_inferences::measure_for_capability(capability_spec, Some(anchor));
                let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { return Ok(Emit::default()); };
                let _ = path;
                let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
                let Some(end) = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&input,payload.position) else { return Ok(Emit::default()); };
                let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { unreachable!() };
                *path = [[0.0, 0.0], [mid[0]-anchor[0], mid[1]-anchor[1]], [end[0]-anchor[0], end[1]-anchor[1]]];
                let step = semio_s_artifact_process_process3d_model::snapshot::ProcessStep { id: semio_s_artifact_process_process3d_model::next_step_id(snapshot), label: capability_spec.label.resolve(ctx.locale()).to_owned(), input, enabled: true, origin: Some(semio_s_artifact_process_process3d_model::snapshot::StepOrigin { machine_id: machine_spec.id.clone(), capability_id: capability_spec.id.clone() }), measure };
                let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(snapshot, &step, config.resolved_up_to);
                if semio_s_artifact_process_process3d_inferences::validate_band_saw_at(&scene, cursor, &step.input, &step.measure).is_err() { return Ok(Emit::default()); }
                let mut emit = step::insert_step_emit(snapshot, config, step)?;
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(), config, "select"));
                return Ok(emit);
            }
`;
 return s.slice(0,i)+insert+s.slice(i);
});
await fs.writeFile(new URL('./band-gesture.patch',import.meta.url),patches.join(''));console.log('gesture staged');
