//! 🫧️ The shooting editor's local-only transient: the source layers a scene host read out of each model it decoded and
//! the size of the scene viewport. Derived from the asset bytes and the window, never persisted or shared; a restarted
//! guest is told again.
//! Schema of record: `🧬️schema/🔣️.json`.

use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️State
/// 🗃️ Most model reports kept across the current assembly and scene context.
pub const SHOOTING_LAYER_MODELS_MAXIMUM: usize = 512;
const LAYER_RETAINED_BUDGET: usize = 128 * 1024;

/// 🗂️ Most layers kept of one model, the most mappings a drawing may hold.
pub const SHOOTING_MODEL_LAYERS_MAXIMUM: usize = 256;

/// 🔤️ Longest layer name in characters, the longest mapping source.
pub const SHOOTING_LAYER_NAME_CHARACTERS: usize = 256;

/// 🪪️ The token a model's layers are asked and answered under: the FNV-1a 64 of its asset url, so a url of any size is never echoed.
pub fn layers_token(url: &str) -> String {
    format!("{:016x}", url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)))
}

/// 🫧️ The layers of the models whose scenes have been decoded, oldest report first, and the width and height of the
/// scene viewport, empty until a host reports them.
#[derive(Default, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::SnapshotProjection)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ShootingTransient {
    pub models: Vec<ShootingModelLayers>,
    #[value(default)]
    pub viewport: Vec<f64>,
}

/// 🏷️ The source layers of one model, sorted by name; the empty name is the unnamed layer.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ShootingModelLayers {
    pub token: String,
    pub layers: Vec<String>,
    pub truncated: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<[f64; 6]>,
}

impl ShootingTransient {
    /// 🔎️ The layers reported for the asset at `url`, `None` while no host has read it.
    pub fn model(&self, url: &str) -> Option<&ShootingModelLayers> {
        let token = layers_token(url);
        self.models.iter().find(|model| model.token == token)
    }

    /// 📥️ This transient with one host report as its newest entry: names deduplicated, sorted and bounded; `bounds` are kept when they are a box.
    pub fn with_report(&self, token: &str, layers: &[String], truncated: bool, bounds: &[f64]) -> Self {
        let bounds = <[f64; 6]>::try_from(bounds).ok().filter(|bounds| bounds.iter().all(|value| value.is_finite()) && (0..3).all(|axis| bounds[axis] <= bounds[axis + 3]));
        let mut names: Vec<String> = layers.iter().filter(|name| name.chars().count() <= SHOOTING_LAYER_NAME_CHARACTERS).cloned().collect();
        names.sort();
        names.dedup();
        let truncated = truncated || names.len() > SHOOTING_MODEL_LAYERS_MAXIMUM || names.len() < layers.iter().collect::<std::collections::BTreeSet<_>>().len();
        names.truncate(SHOOTING_MODEL_LAYERS_MAXIMUM);
        let mut models: Vec<ShootingModelLayers> = self.models.iter().filter(|model| model.token != token).cloned().collect();
        models.push(ShootingModelLayers { token: token.to_owned(), layers: names, truncated, bounds });
        models.drain(..models.len().saturating_sub(SHOOTING_LAYER_MODELS_MAXIMUM));
        let mut budget = LAYER_RETAINED_BUDGET;
        for model in models.iter_mut().rev() {
            let count = model.layers.iter().take_while(|name| {
                let size = name.len() + std::mem::size_of::<String>();
                let Some(next) = budget.checked_sub(size) else { return false };
                budget = next;
                true
            }).count();
            if count < model.layers.len() {
                model.layers.truncate(count);
                model.layers.shrink_to_fit();
                model.truncated = true;
            }
        }
        Self { models, viewport: self.viewport.clone() }
    }

    /// 🔲️ This transient with a newly reported viewport, `None` when the report is no size or changes nothing.
    pub fn with_viewport(&self, viewport: &[f64]) -> Option<Self> {
        let sized = viewport.len() == 2 && viewport.iter().all(|side| side.is_finite() && *side > 0.0);
        (sized && self.viewport != viewport).then(|| Self { models: self.models.clone(), viewport: viewport.to_vec() })
    }
}
//#endregion 🔖️State

//#region 🔖️Mutation
semio_plugin::transient_root! {
    state: ShootingTransient,
    mutation: ShootingTransientMutation,
    diff: ShootingTransientDiff,
    owner: "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient",
    kind: "set-snapshot",
    display_name: "Set Source Layers",
    payload_schema: "🧬️schema/🔣️.json",
    envelope: "shooting.transient",
    extension: "shootingtransient",
    retained: true,
    fields: { models: Vec<ShootingModelLayers>, viewport: Vec<f64> },
}

semio_os_kernel::original_decoded_operation_receiving!(ShootingTransientMutation);

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for ShootingTransientMutation {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(2))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        static KIND: &str = "snapshot";
        match (self, ordinal) {
            (_, 0) => Ok(&KIND),
            (Self::Snapshot { transient }, 1) => Ok(transient),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical shooting transient ordinal is absent")),
        }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        match ordinal {
            0 => Ok("kind".into()),
            1 => Ok("transient".into()),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical shooting transient key ordinal is absent")),
        }
    }
}
//#endregion 🔖️Mutation
