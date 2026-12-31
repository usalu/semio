# Historical one-time batch applied in 20261231T175754655Z-76195-zxlxuc; later loan and grant fixes are not in this script.
from pathlib import Path

root = Path(".")
plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
editor = root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
files = {}
def edit(path, old, new):
    text = files.get(path, path.read_text())
    if text.count(old) != 1:
        raise ValueError(f"expected one match in {path}: {old[:100]!r}, got {text.count(old)}")
    files[path] = text.replace(old, new, 1)

job = plugin / "📜️declaration/👁️view/🛬️lifted/👷️job/🦀️.rs"
edit(job, '#[path = "../../../🛠️tool-machine/🦀️.rs"]', '#[path = "🗃️published/🦀️.rs"]\nmod published;\n#[path = "🗃️published/📬️access/🦀️.rs"]\nmod published_access;\npub use published_access::PublishedAccess;\n\n#[path = "../../../🛠️tool-machine/🦀️.rs"]')
edit(job, " sessions:semio_framework_value_persistent::list::PagedList<(&'static str,Box<dyn OriginalInferenceSessionOwner>),{usize::MAX}>,\n closed:bool,", " sessions:semio_framework_value_persistent::list::PagedList<(&'static str,Box<dyn OriginalInferenceSessionOwner>),{usize::MAX}>,\n published:published::PublishedDirectory,\n closed:bool,")
wp = plugin / "🪝️mounts/📜️wp2-declaration/🦀️.rs"
edit(wp, "ArtifactInstanceOperationOwnerHandle, ArtifactInferenceSessionAccess, ArtifactInstanceOperationOwnerAliasRetirement", "ArtifactInstanceOperationOwnerHandle, ArtifactInferenceSessionAccess, PublishedAccess, ArtifactInstanceOperationOwnerAliasRetirement")
plugin_root = plugin / "🦀️.rs"
edit(plugin_root, "    ArtifactInferenceSessionAccess,\n    ArtifactInstanceOperationOwnerAliasRetirement,", "    ArtifactInferenceSessionAccess,\n    PublishedAccess,\n    ArtifactInstanceOperationOwnerAliasRetirement,")
thumbnail = editor / "📌️panels/🖼️thumbnail-work/🦀️.rs"
edit(thumbnail, '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]', '#[path = "🗃️session/🦀️.rs"]\npub mod session;\n#[path = "📥️producer/🦀️.rs"]\npub mod producer;\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]')
panels_manifest = editor / "📌️panels/📦️packages/🦀️rust/Cargo.toml"
edit(panels_manifest, 'semio-framework-value = { workspace = true }', 'semio-framework-value = { workspace = true }\nsemio-framework-job = { workspace = true }')
file = editor / "🎞️reserved-import/📂️file/🦀️.rs"
edit(file, 'use super::*;', 'use super::*;\nuse semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer as preview;')
edit(file, "    extent: Option<(u32, u32)>,\n}", "    extent: Option<(u32, u32)>,\n    preview: preview::PngPreview,\n}")
old = "    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {\n        if self.json {"
new = "    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> { self.step_with_instance_owner(input, None, cx) }\n\n    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, App>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {\n        if self.json {"
edit(file, old, new)
old = """        if !self.import.advance_candidate(None, u32::MAX as usize, cx)? {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: IMPORTING.as_bytes() });
        }
        let bytes = size_of::<Option<Vec<RasterMutation>>>()"""
new = """        if !self.import.advance_candidate(None, u32::MAX as usize, cx)? {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: IMPORTING.as_bytes() });
        }
        if let Some(owner) = owner.filter(|_| !self.import.png.flattened_psd()) {
            if let Some(added) = self.import.mutations.as_deref().and_then(|rows| rows.iter().find_map(|row| match row { RasterMutation::AddLayerAsset(added) => Some(added), _ => None })) {
                let version = semio_s_artifact_raster_raster_editor_panels::thumbnail_work::RasterThumbnailVersion { generation: input.operation.generation, canonical_revision: input.operation.canonical_base_revision };
                let before = (cx.retained_progress(), cx.original_work_units_spent());
                if !self.preview.step(owner, input.operation.operation_id, &added.asset_id, &added.asset, version, cx)? {
                    return Ok(if before == (cx.retained_progress(), cx.original_work_units_spent()) { ArtifactCommandWorkStep::Pending { stage: "raster-import-thumbnail", preview: IMPORTING.as_bytes() } } else { ArtifactCommandWorkStep::Progress { stage: "raster-import-thumbnail", preview: IMPORTING.as_bytes() } });
                }
            }
        }
        let bytes = size_of::<Option<Vec<RasterMutation>>>()"""
edit(file, old, new)
old = """    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.import.close_step(cx)
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.import.demands(CLOSE_PAGE)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, bytes: usize) -> Result<usize, ValueError> {
        Ok(self.import.demands(bytes)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.import.demands(CLOSE_PAGE)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.import.demands(CLOSE_PAGE)?.depth)
    }
    fn terminal_is_empty(&self) -> bool {
        self.import.terminal_is_empty()
    }"""
new = """    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.preview.terminal_is_empty() {
            return Ok(match self.preview.close_step(cx)? { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        self.import.close_step(cx)
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok((if self.preview.terminal_is_empty() { self.import.demands(CLOSE_PAGE)? } else { self.preview.close_demands(CLOSE_PAGE)? }).copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, bytes: usize) -> Result<usize, ValueError> {
        Ok((if self.preview.terminal_is_empty() { self.import.demands(bytes)? } else { self.preview.close_demands(bytes)? }).capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok((if self.preview.terminal_is_empty() { self.import.demands(CLOSE_PAGE)? } else { self.preview.close_demands(CLOSE_PAGE)? }).release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok((if self.preview.terminal_is_empty() { self.import.demands(CLOSE_PAGE)? } else { self.preview.close_demands(CLOSE_PAGE)? }).depth)
    }
    fn terminal_is_empty(&self) -> bool {
        self.preview.terminal_is_empty() && self.import.terminal_is_empty()
    }"""
edit(file, old, new)

document = editor / "📌️panels/🗿️artifact/🦀️.rs"
edit(document, "const THUMBNAILS_PER_RENDER: usize = 32;", "const THUMBNAILS_PER_RENDER: usize = 32;\n\n/// 🪪️ An exact committed image and document frontier for a paid preview.\npub type ThumbnailProjection<'a> = (&'a crate::thumbnail_work::session::RasterThumbnailSession, u64, [u8; 32], u64);")
edit(document, "fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> Option<String> {", "fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>, preview: Option<&ThumbnailProjection<'_>>) -> Option<String> {")
old = "    let image = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset)?;\n    let frame = image.frames.first()?;"
new = "    let image = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset)?;\n    if let Some((session, generation, revision, incarnation)) = preview {\n        if let Some(cells) = session.read(key, *generation, revision, *incarnation, image) { return Some(thumbnail::data_url(cells)); }\n    }\n    let frame = image.frames.first()?;"
edit(document, old, new)
edit(document, "budget: &std::cell::Cell<usize>, inherited_lock: bool) -> UiAssemblyResult<BuiltNode> {", "budget: &std::cell::Cell<usize>, preview: Option<&ThumbnailProjection<'_>>, inherited_lock: bool) -> UiAssemblyResult<BuiltNode> {")
edit(document, "layer_thumbnail(layer, document, budget).as_deref()", "layer_thumbnail(layer, document, budget, preview).as_deref()")
edit(document, "layer_tree_item(windows, child, labels, document, budget, protection.inherited || protection.locked)", "layer_tree_item(windows, child, labels, document, budget, preview, protection.inherited || protection.locked)")
old = "pub fn render(document: &RasterDocument, _runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {\n    let layers = &document.layers;"
new = "pub fn render(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {\n    render_with_thumbnail(document, runtime, labels, windows, None)\n}\n\n/// 🖼️ Projects a certified thumbnail only against its exact committed frontier.\npub fn render_with_thumbnail(document: &RasterDocument, _runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>, preview: Option<&ThumbnailProjection<'_>>) -> UiAssemblyResult<BuiltNode> {\n    let layers = &document.layers;"
edit(document, old, new)
edit(document, "layer_tree_item(windows, layer, labels, document, &budget, false)", "layer_tree_item(windows, layer, labels, document, &budget, preview, false)")
app = editor / "🖥️app/🦀️.rs"
edit(app, "impl ArtifactEditor for RasterPlayApp {", "impl ArtifactEditor for RasterPlayApp {\n    fn mounted_artifact_commit_enabled() -> bool { true }\n    fn mounted_artifact_commit(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, _instance_id: u32, operation: u64, generation: u64, revision: &[u8; 32], incarnation: Option<u64>, stale: bool, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {\n        semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::settle(owner, operation, generation, revision, incarnation, stale, cx)\n    }")
old = """        let stroke=if body_key==composite::RASTER_PLAY_BODY_COMPOSITE"""
new = """        if body_key == crate::panels::document::RASTER_PLAY_BODY_LAYERS {
            if let (Some(operation), Some(incarnation)) = (doc.committed_render_operation(), doc.committed_document_incarnation()) {
                let mut tree = None;
                let access = _owner.with_published_inference(semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::SLOT, semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::NAME, false, _cx, |session: &mut semio_s_artifact_raster_raster_editor_panels::thumbnail_work::session::RasterThumbnailSession, _| {
                    let projection = (&*session, operation.generation.0, operation.canonical_base_revision, incarnation);
                    tree = Some(render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, &interaction.selection(RASTER_INTERACTION_DOMAIN).ids, interaction.hover(RASTER_INTERACTION_DOMAIN, "pointer").ids.first().map(String::as_str), Some(&projection)));
                    Ok(())
                })?;
                if matches!(access, semio_plugin::PublishedAccess::Applied(())) { return tree.expect("published thumbnail render produced its tree").map(Some).map_err(Into::into); }
            }
        }
        let stroke=if body_key==composite::RASTER_PLAY_BODY_COMPOSITE"""
edit(app, old, new)
old = "pub(super) fn render_raster_body(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, preview: Option<&RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {\n        let document = preview.unwrap_or(doc.snapshot);"
new = "pub(super) fn render_raster_body(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, preview: Option<&RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {\n    render_raster_body_with_thumbnail(body_key, doc, preview, cfg, view_state, selected_ids, hovered_id, None)\n}\n\nfn render_raster_body_with_thumbnail(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, preview: Option<&RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>, thumbnail: Option<&crate::panels::document::ThumbnailProjection<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {\n        let document = preview.unwrap_or(doc.snapshot);"
edit(app, old, new)
edit(app, "crate::panels::document::render(document, config, labels, &windows)?", "crate::panels::document::render_with_thumbnail(document, config, labels, &windows, thumbnail)?")

for path, text in files.items():
    path.write_text(text)
print(f"mounted PNG preview in {len(files)} source files")
