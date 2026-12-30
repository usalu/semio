//! 📤️ Exports the original Semio BRep through the Block 3D file command.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportBrepSource")]
pub struct ExportBrepSource {}

#[path = "🧭️target/🦀️.rs"]
mod target;
use target::{Resolution, Scan, Source, Target};

use semio_framework::kernel::Effect;
use semio_s_plugin_block_exchange::{DERIVED_GLB_DATA_URL_PREFIX, FileBase64, Language, PART_URL_BYTES, Publication, file_stem, language, publication};
use semio_s_plugin_block_hubs::brep::{SOURCE_CARRIER_HEADER_BYTES, parse_source_carrier, parse_source_header, source_carrier_range};

#[derive(Default)]
pub struct BrepExport { scan: Scan }

impl BrepExport {
    /// 📥️ Examines one representation per funded turn and returns only a resolved original.
    pub fn step(
        &mut self, snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str,
    ) -> Result<Option<Publication>, Fault> {
        let target = target::target(selection, active);
        let row = snapshot.representations.get(self.scan.index);
        let resolution = self.scan.step(target, row.map(|row| row.id.as_str()), || {
            match inspect_source(row.and_then(|row| row.mesh_url.as_deref())) {
                Ok(Some(())) => Source::Available,
                Ok(None) => Source::Absent,
                Err(()) => Source::Damaged,
            }
        });
        let result = match resolution {
            Resolution::Pending => return Ok(None),
            Resolution::Export(index) => {
                let mesh_url = snapshot.representations[index].mesh_url.as_deref();
                return match with_source(mesh_url, |bytes, id| publication(format!("{}.sbrep", file_stem(id)), "sbrep", bytes, None)) {
                    Ok(Some(result)) => result.map(Some),
                    Ok(None) => Ok(Some(refusal(Resolution::NoSource, target, locale))),
                    Err(()) => Ok(Some(refusal(Resolution::Damaged, target, locale))),
                };
            }
            refusal_reason => refusal(refusal_reason, target, locale),
        };
        Ok(Some(result))
    }
}

fn source_range(url: Option<&str>) -> Result<Option<(FileBase64<'_>, std::ops::Range<usize>)>, ()> {
    let Some(url) = url.filter(|url| url.starts_with(DERIVED_GLB_DATA_URL_PREFIX) && url.len() <= PART_URL_BYTES) else {
        return Ok(None);
    };
    let file = FileBase64::from_payload(url).map_err(|_| ())?.ok_or(())?;
    let length = file.decoded_len().map_err(|_| ())?;
    let range = source_carrier_range(length, |range| {
        file.read_range(range).map_err(|_| semio_s_plugin_block_hubs::brep::Refusal::Encoding)
    }).map_err(|_| ())?;
    Ok(range.map(|range| (file, range)))
}

fn inspect_source(url: Option<&str>) -> Result<Option<()>, ()> {
    let Some((file, range)) = source_range(url)? else { return Ok(None); };
    if range.len() < SOURCE_CARRIER_HEADER_BYTES { return Err(()); }
    let bytes = file.read_range(range.start..range.start + SOURCE_CARRIER_HEADER_BYTES).map_err(|_| ())?;
    let header = parse_source_header(&bytes, range.len()).map_err(|_| ())?;
    let prefix = file.read_range(range.start..range.start + header.pack_offset()).map_err(|_| ())?;
    header.claim(&prefix).map_err(|_| ())?;
    Ok(Some(()))
}

fn with_source<T>(mesh_url: Option<&str>, visit: impl FnOnce(&[u8], &str) -> T) -> Result<Option<T>, ()> {
    let Some((file, range)) = source_range(mesh_url)? else { return Ok(None); };
    let carrier = file.read_range(range).map_err(|_| ())?;
    let source = parse_source_carrier(&carrier).map_err(|_| ())?;
    Ok(Some(visit(&carrier, source.claimed_source_id)))
}

fn refusal(reason: Resolution, target: Target<'_>, locale: &str) -> Publication {
    let selected = matches!(target, Target::Exact(_));
    let (code, en, de) = match reason {
        Resolution::Choose => (
            "block3d.brep.choose-representation",
            "Select one representation with an original Semio BRep source to export.",
            "Wähle zum Export eine Darstellung mit einer ursprünglichen Semio-BRep-Quelle.",
        ),
        Resolution::Damaged => (
            "block3d.brep.invalid-source",
            "The embedded Semio BRep source is invalid.",
            "Die eingebettete Semio-BRep-Quelle ist beschädigt.",
        ),
        Resolution::MissingTarget => (
            "block3d.brep.representation-missing",
            "The selected representation is missing. Select a representation to export.",
            "Die gewählte Darstellung fehlt. Wähle eine Darstellung zum Export aus.",
        ),
        _ if selected => (
            "block3d.brep.representation-source-missing",
            "The selected representation has no original Semio BRep source.",
            "Die gewählte Darstellung enthält keine ursprüngliche Semio-BRep-Quelle.",
        ),
        _ => (
            "block3d.brep.source-missing",
            "This block contains no original Semio BRep source.",
            "Dieser Block enthält keine ursprüngliche Semio-BRep-Quelle.",
        ),
    };
    Publication::Refused(match language(locale) { Some(Language::De) => de, Some(Language::En) => en, None => code }.into())
}

/// 📦️ Resolves an original for the direct typed command and the inline file API.
pub fn export(
    snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str,
) -> Result<Publication, Fault> {
    let mut scan = BrepExport::default();
    loop {
        if let Some(publication) = scan.step(snapshot, active, selection, locale)? { return Ok(publication); }
    }
}

/// 📣️ Delivers an original-source export to a caller without a mounted download lane.
pub fn inline(
    snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(match export(snapshot, active, selection, locale)? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: match language(locale) {
            Some(Language::De) => "Zum Herunterladen dieser Datei ist das Editorfenster nötig.",
            Some(Language::En) => "Downloading this file needs the editor window.",
            None => "block3d.brep.download-requires-window",
        }.into() }),
    })
}

/// 📤️ Exports the inspector representation or the only original in the block.
pub fn handle(
    _: &ExportBrepSource, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    inline(doc.snapshot, cfg.snapshot.active_representation_id.as_deref(), &[], "")
}
