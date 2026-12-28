//! 🎞️ Presentation commands of one Canvas window: ephemeral window state only, never a document mutation.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_geometry::presentation::{presentation_key, presentation_pointer, presentation_step, PresentationEvent};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

const RUN: u64 = 65536;

/// 🔀️ The transient value `run · 65536 + page + 1` after `command`; a start opens a new run.
pub fn apply(value: u64, command: &str, input: Option<&presentation_input::PresentationInput>, pages: usize) -> u64 {
    let (run, page) = (value / RUN, (value % RUN).checked_sub(1).map(|page| page as usize));
    let event = match (command, input) {
        ("startPresentation", _) => Some(PresentationEvent::Start(0)),
        ("exitPresentation", _) => Some(PresentationEvent::Exit),
        ("presentationNext", _) => Some(PresentationEvent::Next),
        ("presentationPrevious", _) => Some(PresentationEvent::Previous),
        (_, Some(input)) => match &input.key {
            Some(key) => presentation_key(key, input.shift.unwrap_or(false)),
            None => input.x.zip(input.width).and_then(|(x, width)| presentation_pointer(x, width, input.button.unwrap_or(0.0) as i16)),
        },
        _ => None,
    };
    let Some(event) = event else { return value };
    let run = if matches!(event, PresentationEvent::Start(_)) { run + 1 } else { run };
    run * RUN + presentation_step(page, pages, event).map_or(0, |page| page as u64 + 1)
}

macro_rules! presentation_command {
    ($module:ident,$name:ident,$keyword:literal) => {
        pub mod $module {
            use super::*;
            #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {}
            pub fn handle(_payload: &$name, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
                Ok(Emit::default())
            }
        }
    };
}
presentation_command!(start_presentation, StartPresentation, "start-presentation");
presentation_command!(exit_presentation, ExitPresentation, "exit-presentation");
presentation_command!(presentation_next, PresentationNext, "presentation-next");
presentation_command!(presentation_previous, PresentationPrevious, "presentation-previous");

pub mod presentation_input {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "presentation-input")]
    pub struct PresentationInput {
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub key: Option<String>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub shift: Option<bool>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub x: Option<f64>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub width: Option<f64>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub button: Option<f64>,
    }
    pub fn handle(_payload: &PresentationInput, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
