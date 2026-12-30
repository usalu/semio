//! 📥️ `import-snapshot` command: JSON, text or ZIP replaces the whole node kind; an SVG, DXF, DWG or PDF drawing replaces its
//! presentation and handles.

use crate::commands::set_active_example::load_document_effect;
use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_s_artifact_block_2d_io_read::deserializers::artifacts::{json::v_rfc8259::any::from_json_text, txt::v_utf_8::any::from_dsl_text, zip::v2_0::any::from_zip_bytes};
use semio_s_artifact_block_2d_io_read::picture::{read_picture, PictureFormat};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{identical_import_effect, language, raw_bytes, Refusal};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "importSnapshot")]
pub struct ImportSnapshot {
    #[value(default)]
    pub name: String,
    pub payload: String,
}

/// 📥️ The document one opened file amounts to and what of the file it does not hold, in `locale`.
pub fn imported_document(payload: &ImportSnapshot, snapshot: &Block2dSnapshot, locale: &str) -> Result<(Block2dSnapshot, Vec<String>), Refusal> {
    let bytes = raw_bytes(&payload.payload)?;
    if let Some(format) = PictureFormat::from_name(&payload.name) {
        let read = read_picture(&bytes, format, snapshot).map_err(|_| Refusal::Unreadable)?;
        let lines = read.notices.iter().filter_map(|notice| notice.text.in_locale(locale)).map(str::to_string).collect();
        return Ok((read.value, lines));
    }
    let loaded = if bytes.starts_with(b"PK") {
        from_zip_bytes(&bytes)
    } else {
        let text = std::str::from_utf8(&bytes).map_err(|_| Refusal::Unreadable)?;
        if text.trim_start().starts_with('{') { from_json_text(text) } else { from_dsl_text(text) }
    };
    loaded.map(|document| (document, Vec::new())).map_err(|_| Refusal::Unreadable)
}

/// 📥️ The document load with its notices, or the notice of why the file was refused.
pub fn import_answer(payload: &ImportSnapshot, snapshot: &Block2dSnapshot, locale: &str) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(match imported_document(payload, snapshot, locale) {
        Ok((document, lines)) => {
            let mut effects = vec![if &document == snapshot { identical_import_effect() } else { load_document_effect(&document) }];
            effects.extend((!lines.is_empty()).then(|| Effect::Notify { message: lines.join("\n") }));
            Emit { effects, ..Default::default() }
        }
        Err(refusal) => language(locale).map_or_else(Emit::default, |language| Emit::effect(Effect::Notify { message: refusal.message(language).to_string() })),
    })
}

pub fn handle(payload: &ImportSnapshot, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    import_answer(payload, doc.snapshot, "")
}
