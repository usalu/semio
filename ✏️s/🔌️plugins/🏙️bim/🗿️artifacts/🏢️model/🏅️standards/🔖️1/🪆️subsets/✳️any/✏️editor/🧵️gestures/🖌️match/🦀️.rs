//! 🖌️ Match type and properties: press the source element, then press the elements that take over its type, its properties and its classifications. Each press is one history row;
//! elements of another kind than the source are refused. Properties the target has and the source lacks stay. Escape drops the source.

use semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::outline;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS, REJECTED};
use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, kind_holding};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::holds_data;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview;

/// 🚫️ The target is of another kind than the source.
pub const OTHER_KIND: &str = "bim.match.kind";
/// 🚫️ The target already has everything the source has.
pub const SAME: &str = "bim.match.same";

/// 🖌️ The source element and the pointer.
#[derive(Default)]
pub struct Match {
    source: Option<String>,
    pointer: Option<Pointer>,
}

/// 🧱️ The mutation that gives `target` the type of `source`, none when the kind has no type or the two have the same one.
fn retyped(snapshot: &ModelSnapshot, source: &str, target: &str, kind: &str) -> Result<Option<ModelMutation>, &'static str> {
    let (field, value) = if kind == "opening" {
        match (snapshot.openings.get(source).map(|row| &row.kind), snapshot.openings.get(target).map(|row| &row.kind)) {
            (Some(OpeningKind::Window { window_type }), Some(OpeningKind::Window { window_type: own })) => ("kind".to_string(), (window_type != own).then(|| window_type.clone())),
            (Some(OpeningKind::Door { door_type }), Some(OpeningKind::Door { door_type: own })) => ("kind".to_string(), (door_type != own).then(|| door_type.clone())),
            _ => return Err(OTHER_KIND),
        }
    } else {
        let field = format!("{}_type", kind.replace('-', "_"));
        let read = |id: &str| kind_holding(snapshot, id).and_then(|row| fields_of(row).find(|found| found.key == field)).and_then(|found| (found.read)(snapshot, id));
        let value = read(source).filter(|value| read(target).as_ref() != Some(value));
        (field, value)
    };
    let Some(value) = value else { return Ok(None) };
    let write = kind_holding(snapshot, target).and_then(|row| fields_of(row).find(|found| found.key == field)).and_then(|found| found.write);
    Ok(write.and_then(|write| write(snapshot, target, &value)))
}

/// 🖌️ Every mutation that makes `target` like `source`: its type, its property values and its classification codes.
pub fn matched(snapshot: &ModelSnapshot, source: &str, target: &str) -> Result<Vec<ModelMutation>, &'static str> {
    let (Some(from), Some(to)) = (kind_holding(snapshot, source), kind_holding(snapshot, target)) else { return Err(OTHER_KIND) };
    if from.kind != to.kind {
        return Err(OTHER_KIND);
    }
    let mut mutations: Vec<ModelMutation> = retyped(snapshot, source, target, from.kind)?.into_iter().collect();
    for (set, properties) in snapshot.properties.get(source).into_iter().flatten() {
        for (property, value) in properties {
            if snapshot.properties.get(target).and_then(|sets| sets.get(set)).and_then(|own| own.get(property)) != Some(value) {
                mutations.push(ModelMutation::SetElementProperty(semio_s_artifact_bim_model_mut_any_87::standards::v1::subsets::any::schema::mutations::set_element_property::SetElementProperty { id: target.to_string(), pset: set.clone(), property: property.clone(), value: value.clone() }));
            }
        }
    }
    for (system, code) in snapshot.classifications.get(source).into_iter().flatten() {
        if snapshot.classifications.get(target).and_then(|own| own.get(system)) != Some(code) {
            mutations.push(ModelMutation::SetElementClassification(semio_s_artifact_bim_model_mut_any_88::standards::v1::subsets::any::schema::mutations::set_element_classification::SetElementClassification { id: target.to_string(), system: system.clone(), code: code.clone() }));
        }
    }
    if mutations.is_empty() { Err(SAME) } else { Ok(mutations) }
}

fn element_at(ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<String> {
    ctx.pick_element(pointer.at, pointer.tolerance * PICK_PIXELS).filter(|id| holds_data(ctx.snapshot, id))
}

impl Tool for Match {
    fn busy(&self) -> bool {
        self.source.is_some()
    }

    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => {
                self.pointer = Some(*pointer);
                let Some(hit) = element_at(ctx, pointer) else { return Step::default() };
                let Some(source) = self.source.as_ref().filter(|source| holds_data(ctx.snapshot, source)) else {
                    let target = kind_holding(ctx.snapshot, &hit).map(|row| (row.kind.to_string(), hit.clone()));
                    self.source = Some(hit);
                    return Step::select(target.into_iter().collect(), "replace");
                };
                match matched(ctx.snapshot, source, &hit) {
                    Ok(mutations) if mutations.iter().all(|mutation| ctx.accepts(mutation)) => Step::mutate(mutations),
                    Ok(_) => Step::refuse(REJECTED),
                    Err(code) => Step::refuse(code),
                }
            }
            ToolEvent::Move(pointer) => {
                self.pointer = Some(*pointer);
                Step::default()
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.source = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let ids: Vec<String> = self.source.iter().cloned().chain(self.pointer.and_then(|pointer| element_at(ctx, &pointer))).collect();
        Preview::of(outline(ctx, &ids))
    }
}
