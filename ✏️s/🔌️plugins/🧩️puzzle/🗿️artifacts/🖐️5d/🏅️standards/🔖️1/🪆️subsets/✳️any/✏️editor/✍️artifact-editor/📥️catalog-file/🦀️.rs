//! 📥️ Merges a Block geometry catalog picked through Puzzle's file action.

use crate::editor::puzzle5d::commands::import_snapshot::{puzzle5d_picked_json, Puzzle5dImportFault};
use crate::editor::puzzle5d::interaction::{puzzle5d_notice_emit, Puzzle5dCommand};
use crate::editor::puzzle5d::session::{geometry::{GEOMETRY_BUNDLE_FILE_LIMIT, GEOMETRY_FILE_LIMIT, GeometryCatalogImport, is_geometry_bundle_file, is_geometry_catalog_file, prepare_block5d_geometry_bundle, prepare_block5d_geometry_catalog, prepare_staged_block5d_geometry_catalog}, puzzle5d_geometry_catalog_fits};
use crate::standards::v1::subsets::any::schema::{kind_catalogs::kind_catalogs_of, mutations::replace_kind_catalogs};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_pack_json::Value;
use semio_s_plugin_puzzle_assembly::delivery::{Upload, upload};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{EditorApp, Emit, Fault};

type App = EditorApp<super::Puzzle5dPlayApp>;

pub(super) fn matches(args: Option<&Value>) -> bool {
    args.is_some_and(|args| args.get("fileCatalog").is_some() || args.get("fileCatalogAssets").is_some() || args.get("name").and_then(Value::as_str).is_some_and(is_geometry_catalog_file))
}

fn staged_catalog(args: &Value, name: &str) -> Result<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs, Puzzle5dImportFault> {
    if !is_geometry_bundle_file(name) || args.get("fileCatalog").and_then(Value::as_str) != Some("block5d.catalog.geometry.v2") { return Err(Puzzle5dImportFault::Payload); }
    let payload = args.get("payload").and_then(Value::as_str).ok_or(Puzzle5dImportFault::Payload)?;
    let assets = args.get("fileCatalogAssets").and_then(Value::as_str).ok_or(Puzzle5dImportFault::Payload)?;
    if payload.len() > GEOMETRY_FILE_LIMIT || assets.len() > GEOMETRY_FILE_LIMIT { return Err(Puzzle5dImportFault::Capacity); }
    if payload.starts_with("data:") { return Err(Puzzle5dImportFault::Payload); }
    prepare_staged_block5d_geometry_catalog(payload, assets).map_err(|_| Puzzle5dImportFault::Payload)
}

fn staged_catalog_refusal(fault: Puzzle5dImportFault) -> Fault {
    let (code, message) = match fault {
        Puzzle5dImportFault::Capacity => ("puzzle5d.catalog.capacity", "Catalog exceeds import capacity"),
        Puzzle5dImportFault::Payload => ("puzzle5d.catalog.invalid", "Invalid catalog"),
    };
    Fault::new(semio_plugin::FaultOrigin::App, code, message)
}

#[derive(Default)]
pub(super) struct Puzzle5dCatalogFileWork {
    prepared: bool,
    import: GeometryCatalogImport,
    closing: crate::puzzle_job::WorkClosing<GeometryCatalogImport>,
}

impl ArtifactCommandWork<App> for Puzzle5dCatalogFileWork {
    fn tool_id(&self) -> &'static str { "importSnapshot" }

    fn extent(&self, _: &Puzzle5dCommand, _: &super::Puzzle5dPlaySnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> { Some(1) }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, _: usize) -> Result<RetirementDemand, ValueError> {
        let mut demand = crate::retained_command::step_demands::<App>(size_of::<Self>())?;
        demand.capacity_bytes = self.import.next_capacity_bytes();
        Ok(demand)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if !self.prepared {
            let view = input.context.and_then(|context| context.view_state.as_deref());
            let staged = input.command.args().is_some_and(|args| args.get("fileCatalog").is_some() || args.get("fileCatalogAssets").is_some());
            let refuse = |fault| -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
                if staged { return Err(staged_catalog_refusal(fault).into()); }
                Ok(ArtifactCommandWorkStep::Complete(match fault {
                Puzzle5dImportFault::Capacity => puzzle5d_notice_emit(view, |labels| labels.import_too_large.as_str()),
                Puzzle5dImportFault::Payload => puzzle5d_notice_emit(view, |labels| labels.import_invalid.as_str()),
                }))
            };
            if !puzzle5d_geometry_catalog_fits(input.snapshot) {
                return refuse(Puzzle5dImportFault::Capacity);
            }
            let Some(args) = input.command.args() else { return refuse(Puzzle5dImportFault::Payload); };
            let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
            let catalog = if args.get("fileCatalog").is_some() || args.get("fileCatalogAssets").is_some() {
                match staged_catalog(args, name) { Ok(catalog) => Ok(catalog), Err(fault) => return refuse(fault) }
            } else if is_geometry_bundle_file(name) {
                let Some(payload) = args.get("payload").and_then(Value::as_str) else { return refuse(Puzzle5dImportFault::Payload); };
                if payload.len() > GEOMETRY_BUNDLE_FILE_LIMIT.div_ceil(3) * 4 + 256 { return refuse(Puzzle5dImportFault::Capacity); }
                let Some(Upload::Archive(bytes)) = upload(name, payload) else { return refuse(Puzzle5dImportFault::Payload); };
                if bytes.len() > GEOMETRY_BUNDLE_FILE_LIMIT { return refuse(Puzzle5dImportFault::Capacity); }
                prepare_block5d_geometry_bundle(&bytes)
            } else {
                match puzzle5d_picked_json(args, GEOMETRY_FILE_LIMIT) {
                    Ok(text) => prepare_block5d_geometry_catalog(&text),
                    Err(fault) => return refuse(fault),
                }
            };
            let Ok(catalog) = catalog else { return refuse(Puzzle5dImportFault::Payload); };
            self.import.set_input(catalog);
            let current = input.snapshot.typed();
            let base = kind_catalogs_of(&current.kind_catalogs, &current.kind_catalogs_extra).unwrap_or_default();
            self.import.set_base(base, &current.kind_compatibility).map_err(Fault::from)?;
            self.prepared = true;
            return Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-catalog-file-read", "Reading the part catalog", "Teilekatalog wird gelesen"));
        }
        let (complete, progressed) = self.import.advance(cx)?;
        if complete {
            let mut artifact_mutations = self.import.take_output().map(|catalog| replace_kind_catalogs(Some(catalog))).into_iter().collect::<Vec<_>>();
            artifact_mutations.extend(self.import.take_rule_mutations());
            return Ok(ArtifactCommandWorkStep::Complete(Emit { artifact_mutations, ..Default::default() }));
        }
        const STAGE: &str = "puzzle5d-catalog-file-merge";
        const PREVIEW: &[u8] = r#"{"en":"Merging the part catalog","de":"Teilekatalog wird zusammengeführt"}"#.as_bytes();
        Ok(if progressed { ArtifactCommandWorkStep::Progress { stage: STAGE, preview: PREVIEW } }
            else { ArtifactCommandWorkStep::Pending { stage: STAGE, preview: PREVIEW } })
    }

    fn begin_close(&mut self) { self.closing.stage(std::mem::take(&mut self.import)); }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        semio_framework_job::close_original_nested_step(cx, |cx, _| self.closing.close_batch(cx))
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.closing.demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> { Ok(self.closing.demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.closing.demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.closing.demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.closing.is_empty() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}

#[cfg(test)]
mod staged_tests {
    use super::*;

    #[test]
    fn staged_refusal_is_an_attributed_guest_fault() {
        let law: semio_framework_pack_json::Value = semio_framework_pack_json::parse(include_str!("🔣️refusal.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for (fault, key) in [(Puzzle5dImportFault::Capacity, "capacity"), (Puzzle5dImportFault::Payload, "payload")] {
            let refusal = staged_catalog_refusal(fault);
            assert_eq!(refusal.origin, semio_plugin::FaultOrigin::App);
            assert_eq!(Some(refusal.code.as_str()), law.get(key).and_then(|row| row.get("code")).and_then(semio_framework_pack_json::Value::as_str));
        }
    }

    #[test]
    fn staged_picker_requires_matching_name_marker_and_assets() {
        let (manifest, _, _) = crate::editor::puzzle5d::session::geometry::geometry_bundle_fixture(1);
        let url = format!("semio-blob:{}:1440388b", "a".repeat(64));
        let assets = format!(r#"{{"1":"{url}"}}"#);
        let args = semio_framework_pack_json::json!({"name": "part.puzzle-catalog.zip", "payload": manifest, "fileCatalog": "block5d.catalog.geometry.v2", "fileCatalogAssets": assets});
        assert_eq!(staged_catalog(&args, "part.puzzle-catalog.zip").unwrap().parts[0].representations[1].url, url);
        assert!(staged_catalog(&args, "part.json").is_err());
        for (key, value) in [("fileCatalog", Value::from("wrong")), ("fileCatalogAssets", Value::Null), ("payload", Value::from("data:application/json;base64,e30="))] {
            let mut invalid = args.clone();
            invalid.as_object_mut().unwrap().insert(key.into(), value);
            assert!(matches(Some(&invalid)));
            assert!(staged_catalog(&invalid, "part.puzzle-catalog.zip").is_err());
        }
    }
}
