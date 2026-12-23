//! 🖨️ Shooting play app commands — export the active shot (`exportActiveShot`) or every shot
//! (`exportAllShots`) as icon-render requests. Shell effects, no operations either way. Two rows with
//! one shared body: `app_commands!`'s `command_id()` is a static row→literal mapping, so each manifest
//! `.shell_command(...)` owns its own payload (ticket 26/09/16/SHOOTING-PLUGIN-END-TO-END retired the
//! payload-dependent `command_id` override this pair replaced).

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::shooting_icon_render_request_json;
use crate::{ShootingShot, ShootingSnapshot};
use semio_plugin::{ArtifactView, ConfigView, DslValue, Effect, Emit, Fault, FaultCode, FaultOrigin, IconRenderExportItem};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️FileNames
const FILE_STEM_BYTES: usize = 120;

fn trimmed(text: &str) -> &str {
    text.trim_matches(|character: char| character.is_whitespace() || character == '.')
}

/// 🧼️ A file stem every desktop and mobile file system accepts, or `None` when nothing of `label` survives.
fn file_stem(label: &str) -> Option<String> {
    let replaced: String = label.chars().map(|character| if character.is_control() || "<>:\"/\\|?*".contains(character) { '-' } else { character }).collect();
    let mut end = trimmed(&replaced).len().min(FILE_STEM_BYTES);
    while !trimmed(&replaced).is_char_boundary(end) {
        end -= 1;
    }
    let stem = trimmed(&trimmed(&replaced)[..end]);
    let device = stem.split('.').next().unwrap_or(stem).trim_end().to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL") || ["COM", "LPT"].iter().any(|port| device.strip_prefix(port).is_some_and(|number| number.len() == 1 && number.bytes().all(|byte| byte.is_ascii_digit())));
    (!stem.is_empty()).then(|| if reserved { format!("_{stem}") } else { stem.to_owned() })
}

/// 🏷️ One file name per `(label, id, extension)`: the label, else the id, numbered until unique ignoring case.
pub fn export_file_names(shots: &[(&str, &str, &str)]) -> Vec<String> {
    let mut taken = std::collections::BTreeSet::new();
    shots
        .iter()
        .map(|&(label, id, extension)| {
            let stem = file_stem(label).or_else(|| file_stem(id)).unwrap_or_else(|| "shot".into());
            let mut name = format!("{stem}.{extension}");
            let mut number = 1_usize;
            while !taken.insert(name.to_lowercase()) {
                number += 1;
                name = format!("{stem} {number}.{extension}");
            }
            name
        })
        .collect()
}
//#endregion 🔖️FileNames

//#region 🔖️Export
fn export(all: bool, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let config = cfg.snapshot;
    if let Some(asset) = crate::active_asset(doc.snapshot) {
        let shots: Vec<&ShootingShot> = if all { snapshot.shots.iter().collect() } else { crate::active_shot(doc.snapshot).into_iter().collect() };
        let names = export_file_names(&shots.iter().map(|shot| (shot.label.as_str(), shot.id.as_str(), if shot.format == "png" { "png" } else { "svg" })).collect::<Vec<_>>());
        let items: Vec<IconRenderExportItem> = shots
            .iter()
            .zip(names)
            .map(|(shot, filename)| IconRenderExportItem {
                filename,
                request: semio_framework_pack_json::parse(&shooting_icon_render_request_json(doc.snapshot, shot, asset, &config.camera, config.center_model), semio_framework_pack_json::JsonMemberPolicy::Reject).map_or(DslValue::Null, |value| semio_framework_pack_json::to_dsl_value(&value)),
            })
            .collect();
        if !items.is_empty() {
            return Ok(Emit::effect(Effect::IconRenderExport { items }));
        }
    }
    Err(Fault::new(FaultOrigin::App, FaultCode::new("shooting.export.nothing-to-export"), if all { "Choose an asset with at least one shot before exporting." } else { "Choose an asset and a shot before exporting." }))
}
//#endregion 🔖️Export

//#region 🔖️ExportActiveShot
pub mod export_active_shot {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-active-shot")]
    pub struct ExportActiveShot {}

    pub fn handle(_payload: &ExportActiveShot, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        export(false, doc, cfg)
    }
}
//#endregion 🔖️ExportActiveShot

//#region 🔖️ExportAllShots
pub mod export_all_shots {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-all-shots")]
    pub struct ExportAllShots {}

    pub fn handle(_payload: &ExportAllShots, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        export(true, doc, cfg)
    }
}
//#endregion 🔖️ExportAllShots

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
