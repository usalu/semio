//! 🚪️ IO s.generation2d (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from ⚙️engine::register), not per-leaf register().
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
/// 📥️ The media kinds the generation2d kind imports: its own carriers, and drawing files that become graph sources.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_2d_model::GENERATION2D_IMPORT_STDIO_KINDS
}
/// 📤️ The media kinds the generation2d kind exports to.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_2d_model::GENERATION2D_EXPORT_STDIO_KINDS
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::Generation2dAnalyzer;
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.procedural.generation2d", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    const DEP_SVG: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId("*") };
    const DEP_DXF: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    const DEP_DWG: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018"), subset: SubsetId("*") };
    const DEP_PDF: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId("*") };

    pub struct Generation2dComposerComposition;

    impl ArtifactComposition for Generation2dComposerComposition {
        type Snapshot = Generation2dSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON, DEP_TXT, DEP_SVG, DEP_DXF, DEP_DWG, DEP_PDF]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = Generation2dAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
                if source.dialect == DEP_TXT {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
                if let Some((_, extension)) = [(DEP_SVG, "svg"), (DEP_DXF, "dxf"), (DEP_DWG, "dwg"), (DEP_PDF, "pdf")].into_iter().find(|(dialect, _)| source.dialect == *dialect) {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes(),
                        AnalyzeSource::Binary(b) => b,
                    };
                    let imported = crate::import::drawing::snapshot_of(extension, bytes).map_err(|refusal| ComposeError { message: refusal.to_string(), diagnostics: Vec::new() })?;
                    let diagnostics = imported.notices.iter().map(|notice| semio_framework_diagnostic::Diagnostic { code: notice.code.clone(), severity: semio_framework_diagnostic::Severity::Warning, span: semio_framework_diagnostic::TextSpan::at(1, 1), message: format!("{} / {}", notice.text.en, notice.text.de), expected: None, scope: Default::default() }).collect();
                    return Ok(Composition { snapshot: imported.value, confidence: semio_plugin::io::Confidence::Medium, diagnostics });
                }
            }
            Err(ComposeError { message: "Generation2dComposerComposition: no source in a known read dialect / Generation2dComposerComposition: keine Quelle in einem bekannten Lesedialekt".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️IoRegistry
/// 🚪️ Rehomed from the deleted `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) —
/// the composer/export-entry registry lives with the rest of `🚪️io`, not behind an engine facade.
pub mod io_registry {
    use crate::Generation2dBuilder as Generation2dAnyBuilder;
    use crate::Generation2dComposer as Generation2dAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::ArtifactBuilder,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// 🗄️ Ticket 26/08/10/STDIO-ARTIFACTS-AND-IO W15: the typed registry (W11-W14) only ever grew
    /// IMPORT-direction entries (each composer's own `reads()`) -- nothing registers the REVERSE
    /// ("this domain artifact can be exported AS format Y"), because `ArtifactComposer` only models
    /// "produce my own snapshot." These entries wrap the artifact's EXISTING `🚪️io/📤️export/🧵️serializers`
    /// leaves (which already convert this artifact's snapshot straight to target-format bytes/text) as
    /// their own `ComposerEntry` rows: `writes` = the target format's dialect, `reads` = just this
    /// artifact's own dialect. `register_composer_entries` already inserts BOTH an Import key (target
    /// reads from us) and an Export key (we export to target) per entry, so no framework change was
    /// needed, only populating the missing direction. Generated by generators/w15_add_export_entries.py
    /// -- hand-validated pattern on note/json first (see that file's own tests), pilot kept as reference.
    /// 🏷️ The generation2d dialect every export row reads.
    pub const GENERATION2D_DIALECT: Dialect = Dialect { artifact_kind: "s.procedural.generation2d", standard: StandardId("1"), subset: SubsetId("*") };
    const GENERATION2D_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    /// 🔁️ The generation2d snapshot an export row reads: the native source, else its json bridge.
    pub async fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == GENERATION2D_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => Generation2dAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => Generation2dAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "Generation2dComposer export: build() failed / Generation2dComposer-Export: build() ist fehlgeschlagen".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == GENERATION2D_JSON_BRIDGE_DIALECT) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "Generation2dComposer export: no native or json-bridge source provided / Generation2dComposer-Export: keine native oder JSON-Quelle vorhanden".into(), diagnostics: Vec::new() })
    }

    /// 🎁️ A composed file whose adjustments travel as warnings naming both languages.
    fn composed(dialect: Dialect, noticed: semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed<Vec<u8>>) -> Result<ComposedArtifact, ComposeError> {
        let diagnostics = noticed.notices.into_iter().map(|notice| semio_framework_diagnostic::Diagnostic { code: notice.code, severity: semio_framework_diagnostic::Severity::Warning, span: semio_framework_diagnostic::TextSpan::at(1, 1), message: format!("{} / {}", notice.text.en, notice.text.de), expected: None, scope: Default::default() }).collect();
        Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(noticed.value), diagnostics, confidence: semio_plugin::io::Confidence::Medium })
    }

    const EXPORT_SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId("*") };
    fn compose_export_svg(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::svg::v1_1::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_SVG_DIALECT, noticed.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?)
        })
    }
    const EXPORT_PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId("*") };
    fn compose_export_png(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::png::v1_2::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_PNG_DIALECT, noticed.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?)
        })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = bytes.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018"), subset: SubsetId("*") };
    fn compose_export_dwg(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::dwg::v_ac1018::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_DWG_DIALECT, noticed.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?)
        })
    }
    const EXPORT_PDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId("*") };
    fn compose_export_pdf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::pdf::v1_4::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_PDF_DIALECT, noticed.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?)
        })
    }
    const EXPORT_DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    fn compose_export_dxf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::dxf::v_r12::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_DXF_DIALECT, noticed.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?)
        })
    }
    const EXPORT_TXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    fn compose_export_txt(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = bytes.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_TXT_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<Generation2dAnyComposer>(),
                    ComposerEntry { writes: EXPORT_SVG_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_svg },
                    ComposerEntry { writes: EXPORT_PNG_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_png },
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: EXPORT_DXF_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_dxf },
                    ComposerEntry { writes: EXPORT_DWG_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_dwg },
                    ComposerEntry { writes: EXPORT_PDF_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_pdf },
                    ComposerEntry { writes: EXPORT_TXT_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_txt },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️IoRegistry

//#region 🖍️EvaluatedDrawing
/// 🖍️ Kernel scenes as one `s.stdio.semio` drawing — what the stdio drawing codecs write.
pub fn semio_drawing_from_scenes(scenes_json: &[String]) -> Result<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, String> {
    let mut page = crate::export::page::Page::default();
    for scene_json in scenes_json {
        page.push_scene(scene_json)?;
    }
    Ok(drawing_of_page(page)?.value)
}

/// 📄️ The page as one `s.stdio.semio` drawing, with every transform applied to path geometry and kept on text, and what
/// had to be adjusted. Gradients, clips, fill rules, dashes, caps and joins stay in each node's style.
pub fn drawing_of_page(page: crate::export::page::Page) -> Result<semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot>, String> {
    use crate::export::page::{ellipse_outline, PageFill, PageItem, PageShape, PageStroke};
    use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
    use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, DrawingLossCode, Noticed};
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::transformed_segments;
    use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawFillRule, DrawGradient, DrawGradientKind, DrawGradientStop, DrawLayer, DrawLineCap, DrawLineJoin, DrawNode, DrawPaint, DrawStyle, DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, SemioDrawingSnapshot};
    let frame = page.frame()?;
    let mut notices = page.notices;
    let rgba = |[r, g, b, a]: [f64; 4], opacity: f64| SemioRgba { r: r as f32, g: g as f32, b: b as f32, a: (a * opacity) as f32 };
    let mut styles = Vec::new();
    let mut children = Vec::new();
    for PageItem { transform: matrix, shape, fill, stroke, opacity, clip, evenodd } in page.items {
        let name = format!("node-{}", styles.len());
        let [a, b, c, d, e, f] = matrix;
        let affine = DrawingTextAffine { a, b, c, d, e, f };
        let text = matches!(shape, PageShape::Text { .. });
        let baked = !text && matrix != [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let scale = if text { 1.0 } else { (a * d - b * c).abs().sqrt() };
        let mut paint = DrawPaint::default();
        let stops = |stops: Vec<(f64, [f64; 4])>| -> Vec<DrawGradientStop> { stops.into_iter().map(|(offset, color)| DrawGradientStop { offset, color: rgba(color, opacity) }).collect() };
        let fill = match fill {
            None => None,
            Some(PageFill::Solid(color)) => Some(rgba(color, opacity)),
            Some(PageFill::Linear { line: [x1, y1, x2, y2], stops: line_stops }) => {
                paint.gradient = Some(DrawGradient { kind: DrawGradientKind::Linear, start: SemioPoint2 { x: x1, y: y1 }, end: SemioPoint2 { x: x2, y: y2 }, radius: 0.0, stops: stops(line_stops), transform: baked.then_some(affine) });
                None
            }
            Some(PageFill::Radial { circle: [cx, cy, radius], stops: circle_stops }) => {
                paint.gradient = Some(DrawGradient { kind: DrawGradientKind::Radial, start: SemioPoint2 { x: cx, y: cy }, end: SemioPoint2 { x: cx, y: cy }, radius, stops: stops(circle_stops), transform: baked.then_some(affine) });
                None
            }
        };
        let (stroke, stroke_width) = match stroke {
            None => (None, None),
            Some(PageStroke { color, width, cap, join, miter_limit, dash }) => {
                let conformal = (a.hypot(b) - c.hypot(d)).abs() <= 1e-9 && (a * c + b * d).abs() <= 1e-9;
                if !text && !conformal {
                    note_loss(&mut notices, DrawingLossCode::StrokeUnevenScale, &name);
                }
                paint.cap = match cap {
                    "round" => Some(DrawLineCap::Round),
                    "square" => Some(DrawLineCap::Square),
                    _ => None,
                };
                paint.join = match join {
                    "round" => Some(DrawLineJoin::Round),
                    "bevel" => Some(DrawLineJoin::Bevel),
                    _ => None,
                };
                paint.miter_limit = paint.join.is_none().then_some(miter_limit);
                paint.dash = dash.into_iter().map(|length| length * scale).collect();
                (Some(rgba(color, opacity)), Some(width * scale))
            }
        };
        paint.fill_rule = (evenodd && !text).then_some(DrawFillRule::Evenodd);
        if let Some(clip) = clip {
            paint.clip = if baked { transformed_segments(&clip, &matrix) } else { clip };
            if paint.clip.is_empty() {
                continue;
            }
        }
        match shape {
            PageShape::Ellipse { center, radii } => children.push(DrawNode::Path { segments: transformed_segments(&ellipse_outline(center, radii), &matrix), style: Some(name.clone()) }),
            PageShape::Path(segments) => children.push(DrawNode::Path { segments: transformed_segments(&segments, &matrix), style: Some(name.clone()) }),
            PageShape::Text { x, y, content, size, family } => {
                let metadata = DrawingSourceTextMetadata { family: Some(DrawingNamedFamily::new(family.into()).map_err(|error| error.to_string())?), size: Some(DrawingSourceTextSize::unitless(size).map_err(|error| error.to_string())?), transform: Some(affine) };
                children.push(DrawNode::Text { value: content, at: SemioPoint2 { x, y }, style: Some(name.clone()), metadata: Some(metadata) });
            }
        }
        styles.push(DrawStyle { name, fill, stroke, stroke_width, opacity: None, paint: (!paint.is_plain()).then_some(paint) });
    }
    let shift = SemioTransform { translation: SemioPoint3 { x: frame.translation[0], y: frame.translation[1], z: 0.0 }, ..SemioTransform::identity() };
    let value = SemioDrawingSnapshot {
        canvas: DrawCanvas { width: frame.canvas[0], height: frame.canvas[1], background: None },
        styles,
        layers: vec![DrawLayer { id: "generation".into(), name: "generation".into(), visible: true, root: DrawNode::Group { transform: shift, children } }],
        ..SemioDrawingSnapshot::default()
    };
    Ok(Noticed { value, notices })
}

/// 🖍️ The kernel scenes of the document's evaluated drawing: its flow program run through the preview evaluator and
/// every drawing it delivers into an output widget (`output_drawing_handles`) flattened by the flow drawing kernel.
pub fn generation2d_scenes(snapshot: &semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot) -> Result<Vec<String>, String> {
    let eval_json = semio_s_artifact_procedural_2d_model::with_host(&snapshot.host_snapshot, |host| host.evaluate_with_seeds(|_| {}))
        .map_err(|error| error.into_message())?
        .map_err(|error| error.to_string())?;
    let outputs = semio_framework_pack_json::parse(&eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if let Some(message) = outputs.get("error").and_then(|error| error.as_str()) {
        return Err(message.into());
    }
    let handles = semio_s_artifact_procedural_2d_io_text::snapshot::output_drawing_handles(&snapshot.host_snapshot, &outputs);
    Ok(handles.iter().map(|handle| semio_os_flow::render_scene_json(handle)).collect())
}

/// 🖼️ The document's evaluated drawing — the picture the editor's `drawing:out` port publishes.
pub fn generation2d_drawing(snapshot: &semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot) -> Result<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, String> {
    semio_drawing_from_scenes(&generation2d_scenes(snapshot)?)
}

//#endregion 🖍️EvaluatedDrawing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests




pub mod derived_construction {
    use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
    use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug)]
    pub struct Generation2dBuilderConstruction {
        snapshot: Option<Generation2dSnapshot>,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl Default for Generation2dBuilderConstruction {
        fn default() -> Self {
            Self { snapshot: Some(Generation2dSnapshot::default()), diagnostics: Vec::new() }
        }
    }

    impl Drop for Generation2dBuilderConstruction {
        fn drop(&mut self) {
            if let Some(snapshot) = self.snapshot.take() { snapshot.retire_cold(); }
        }
    }

    impl ArtifactBuilder for Generation2dBuilderConstruction {
        type Snapshot = Generation2dSnapshot;
        type Mutation = Generation2dMutation;
        type Diff = Generation2dDiff;
        fn empty() -> Self {
            Self::default()
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot: Some(snapshot), diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<Generation2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<Generation2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let base = self.snapshot.as_ref().expect("builder owns its snapshot");
            let outcome = <Self::Mutation as protocol::ColdMutation<Self::Snapshot>>::diff(&mutation, base);
            mutation.retire_cold();
            match protocol::apply_diff_cold(outcome.diff(), base) {
                Ok(snapshot) => self.snapshot.replace(snapshot).expect("builder owns its snapshot").retire_cold(),
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            let result = protocol::apply_diff_cold(&diff, self.snapshot.as_ref().expect("builder owns its snapshot"));
            diff.retire_cold();
            let snapshot = result?;
            self.snapshot.replace(snapshot).expect("builder owns its snapshot").retire_cold();
            Ok(self)
        }
        fn build(mut self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot.take().expect("builder owns its snapshot"))
            } else {
                Err(std::mem::take(&mut self.diagnostics))
            }
        }
    }

}
pub use derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Generation2dParts {
        pub snapshot: Option<Generation2dSnapshot>,
    }

    pub struct Generation2dAnalyzerAnalysis;

    impl ArtifactAnalysis for Generation2dAnalyzerAnalysis {
        type Parts = Generation2dParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.procedural.generation2d", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Generation2dParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Generation2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => { if let Some(previous) = parts.snapshot.replace(snapshot) { previous.retire_cold(); } },
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Generation2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => { if let Some(previous) = parts.snapshot.replace(snapshot) { previous.retire_cold(); } },
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec Generation2dBuilderFacets {
        construction: Generation2dBuilderConstruction,
        analysis: Generation2dAnalyzerAnalysis,
        composition: Generation2dComposerComposition,
    }
    builder: Generation2dBuilder,
    analyzer: Generation2dAnalyzer,
    composer: Generation2dComposer,
);

#[path = "."]
pub mod import {
    #[path = "📥️import/🖊️drawing/🦀️.rs"]
    pub mod drawing;
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1018 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod pdf {
                #[path = "."]
                pub mod v1_4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod svg {
                #[path = "."]
                pub mod v1_1 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1018 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod pdf {
                #[path = "."]
                pub mod v1_4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "📤️export/📄️page/🦀️.rs"]
    pub mod page;
    #[path = "📤️export/✍️writer/🦀️.rs"]
    pub mod writer;
    #[path = "📤️export/🗂️formats/🦀️.rs"]
    pub mod formats;
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod svg {
                #[path = "."]
                pub mod v1_1 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
