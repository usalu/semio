//! 🧬️ Shared Generation2d generation-command state transition.

use semio_framework_artifact_playbook_playbook::flow_forms::PlaybookFlowFormProducer;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;

use semio_s_artifact_procedural_2d_mutations::generation_mutation_to_generation2d;

use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_framework_artifact_playbook_playbook::{apply_generation_mutation, generation_operations, select_generation, GenerationPlayState};
use semio_os_flow::forms::FlowFormProducer;
use semio_os_flow::forms_bridge::{flow_host_snapshot_to_form_spec, flow_widget_form_field, variable_input_targets};
use semio_framework_value::FromValue;
use semio_plugin::{ArtifactView, ConfigView, Emit};

pub struct Generation2dGenerationCommandResult {
    pub emit: Emit<Generation2dMutation, Generation2dConfigMutation>,
    pub publishes_preview: bool,
}

pub fn handle_generation(action: &str, args: Option<&semio_framework_value::DslValue>, doc: &ArtifactView<'_, Generation2dSnapshot>, cfg: &ConfigView<'_, Generation2dConfig>) -> Generation2dGenerationCommandResult {
    let spec = flow_host_snapshot_to_form_spec(&doc.snapshot.host_snapshot, &PlaybookFlowFormProducer);
    handle_generation_with(action, args, &spec, doc, cfg)
}

/// 📏️ The most widgets one step of [`GenerationFormBuild`] reads.
pub const GENERATION_FORM_WIDGETS_PER_STEP: usize = 64;

type FormField = <PlaybookFlowFormProducer as FlowFormProducer>::Field;

/// 🧱️ The generation form of a document of any size, built a few widgets per step so the caller can yield, report
/// progress and cancel between them.
#[derive(Default)]
pub struct GenerationFormBuild {
    next: usize,
    fields: Vec<FormField>,
}

impl GenerationFormBuild {
    /// ⏳️ Reads the next widgets; `true` once every widget was read. Actions that ask nothing of the form are done at once.
    pub fn step(&mut self, action: &str, snapshot: &Generation2dSnapshot) -> bool {
        if !matches!(action, "addGeneration" | "updateGenerationValues") {
            return true;
        }
        let widgets = &snapshot.host_snapshot.widgets;
        let end = widgets.len().min(self.next + GENERATION_FORM_WIDGETS_PER_STEP);
        let targets = variable_input_targets(&snapshot.host_snapshot);
        self.fields.extend(widgets[self.next..end].iter().filter_map(|widget| flow_widget_form_field(widget, &targets, &PlaybookFlowFormProducer)));
        self.next = end;
        end == widgets.len()
    }

    /// 🏁️ The command's result over the finished form.
    pub fn finish(&mut self, action: &str, args: Option<&semio_framework_value::DslValue>, doc: &ArtifactView<'_, Generation2dSnapshot>, cfg: &ConfigView<'_, Generation2dConfig>) -> Generation2dGenerationCommandResult {
        let spec = PlaybookFlowFormProducer.finish(std::mem::take(&mut self.fields));
        handle_generation_with(action, args, &spec, doc, cfg)
    }
}

fn handle_generation_with(action: &str, args: Option<&semio_framework_value::DslValue>, spec: &<PlaybookFlowFormProducer as FlowFormProducer>::Form, doc: &ArtifactView<'_, Generation2dSnapshot>, cfg: &ConfigView<'_, Generation2dConfig>) -> Generation2dGenerationCommandResult {
    let projection = doc.snapshot;
    let mut state = projection.generation.as_state().clone();
    state.selected_generation_id = cfg.snapshot.selected_generation_id.clone();
    let result = (|| {
        if action == "selectGeneration" {
            if let Some(id) = args.and_then(|value| value.get("id")).and_then(semio_framework_value::DslValue::as_str) {
                select_generation(&mut state, id);
            }
            return Generation2dGenerationCommandResult {
                emit: Emit::config(vec![Generation2dConfigMutation::SetSelectedGeneration(semio_s_artifact_procedural_2d_editor_config::SetSelectedGenerationSetting { selected_generation_id: state.selected_generation_id.clone() })]),
                publishes_preview: true,
            };
        }
        let Some(operations) = generation_operations(action, args, &state, spec) else {
            return Generation2dGenerationCommandResult { emit: Emit::default(), publishes_preview: false };
        };
        for operation in &operations {
            apply_generation_mutation(&mut state, operation);
        }
        let config_mutations = (state.selected_generation_id != cfg.snapshot.selected_generation_id).then(|| Generation2dConfigMutation::SetSelectedGeneration(semio_s_artifact_procedural_2d_editor_config::SetSelectedGenerationSetting { selected_generation_id: state.selected_generation_id.clone() })).into_iter().collect();
        Generation2dGenerationCommandResult {
            emit: Emit { artifact_mutations: operations.into_iter().map(generation_mutation_to_generation2d).collect(), config_mutations, ..Default::default() },
            publishes_preview: true,
        }
    })();
    GenerationPlayState::retire_decoded(state);
    result
}

