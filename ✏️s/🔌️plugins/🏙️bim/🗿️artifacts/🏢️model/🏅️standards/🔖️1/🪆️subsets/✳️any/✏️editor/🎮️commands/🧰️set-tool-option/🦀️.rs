//! 🧰️ `setToolOption`: stores the choice of one option of one drawing tool (type, location line, height, base offset) in the app config, so that it holds in every window of the person who
//! chose it. An empty value, or a height of zero, forgets the choice. The fillet tool stores its radius, the stair tool the shape, side, split, well and landing of its flights. It never touches the document.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::tool_options::group_of;
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation, Replace};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "set-tool-option")]
pub struct SetToolOption {
    pub tool: String,
    pub option: String,
    pub value: String,
}

/// 🧮️ The value as it is stored: a known option of the tool, with a length of zero or less meaning "not chosen".
pub fn stored(tool: &str, option: &str, value: &str) -> Option<String> {
    let value = value.trim();
    let number = |allows: fn(f64) -> bool| if value.is_empty() { Some(String::new()) } else { value.parse::<f64>().ok().filter(|number| number.is_finite() && allows(*number)).map(|number| number.to_string()) };
    match (tool, option) {
        ("fillet", "radius") | ("stair", "landing") => return number(|metres| metres > 0.0),
        ("stair", "split") => return number(|share| share > 0.0 && share < 1.0),
        ("stair", "gap") => return number(|metres| metres >= 0.0),
        ("stair", "shape") => return matches!(value, "" | "straight" | "l-turn" | "u-turn").then(|| value.to_string()),
        ("stair", "turn") => return matches!(value, "" | "left" | "right").then(|| value.to_string()),
        _ => {}
    }
    let group = group_of(tool).filter(|group| group.id == tool)?;
    match option {
        "type" => Some(value.to_string()),
        "location" if group.wall_shape => matches!(value, "" | "center" | "interior" | "exterior" | "core").then(|| value.to_string()),
        "height" | "offset" if group.wall_shape && value.is_empty() => Some(String::new()),
        "height" | "offset" if group.wall_shape => value.parse::<f64>().ok().filter(|metres| metres.is_finite()).map(|metres| if metres == 0.0 || option == "height" && metres < 0.0 { String::new() } else { metres.to_string() }),
        _ => None,
    }
}

pub fn handle(payload: &SetToolOption, _doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, _ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let value = stored(&payload.tool, &payload.option, &payload.value).ok_or_else(|| fault("bim.tool.option-invalid", format!("'{}' is not a value of the option '{}' of the tool '{}'", payload.value, payload.option, payload.tool)))?;
    let next = cfg.snapshot.choosing(&payload.tool, &payload.option, &value);
    let config_mutations = (next != *cfg.snapshot).then(|| BimConfigMutation::Replace(Replace { config: next })).into_iter().collect();
    Ok(Emit { config_mutations, ..Default::default() })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
