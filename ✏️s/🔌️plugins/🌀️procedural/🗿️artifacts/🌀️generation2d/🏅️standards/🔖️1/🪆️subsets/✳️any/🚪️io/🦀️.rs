//! 🚪️ IO s.generation2d (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from ⚙️engine::register), not per-leaf register().
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.json", "stdio.txt"]
}
// 🖊️ No "stdio.dwg" here: generation3d owns the plugin's dwg EXPORT claim, see `🚪️IoRegistry` below.
// Imports are this document's own json and txt carriers: a drawing file is not a generative program.
/// 📤️ The media kinds the generation2d kind exports to; the pdf route itself is composed by
/// `semio-s-artifact-procedural-generation2d-pdf-export` at the composition root.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"]
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::Generation2dAnalyzer;
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.procedural.generation2d", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    pub struct Generation2dComposerComposition;

    impl ArtifactComposition for Generation2dComposerComposition {
        type Snapshot = Generation2dSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON, DEP_TXT]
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
            }
            Err(ComposeError { message: "Generation2dComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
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
            return builder.build().map_err(|diagnostics| ComposeError { message: "Generation2dComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == GENERATION2D_JSON_BRIDGE_DIALECT) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "Generation2dComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }

    const EXPORT_SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId("*") };
    fn compose_export_svg(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::export::serializers::artifacts::svg::v1_1::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = bytes.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_SVG_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId("*") };
    fn compose_export_png(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::export::serializers::artifacts::png::v1_2::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = bytes.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_PNG_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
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
    // 🖊️ No `compose_export_dwg`/`EXPORT_DWG_DIALECT` here: generation3d owns the `s.stdio.dwg@ac1018/*`
    // EXPORT claim (26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME D3 — see `../../🦀️.rs`'s
    // `definition()` docstring for the ownership rule). `derived_composition`'s `reads()` above still
    // lists `DEP_DWG`, so import is unaffected.
    const EXPORT_DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    fn compose_export_dxf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::export::serializers::artifacts::dxf::v_r12::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = bytes.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_DXF_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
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
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️IoRegistry

//#region 🖍️EvaluatedDrawing
/// 🖍️ Flattened drawing scenes (the flow drawing kernel's `render_scene_json`: `nodes` of
/// `{transform, node, fill, stroke, opacity}` with rect/ellipse/circle/line/polygon/path/text nodes)
/// as one drawing, every node's transform applied to its own geometry — the picture every page export
/// writes. Text is placed at its baseline with the node's transform applied to the anchor only.
pub fn semio_drawing_from_scenes(scenes_json: &[String]) -> Result<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, String> {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::{flatten_segments, transformed_segments};
    use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, DrawingTextFamily, PathSegment, SemioDrawingSnapshot};
    let p = |x: f64, y: f64| SemioPoint2 { x, y };
    let point = |value: &semio_framework_pack_json::Value| -> Option<SemioPoint2> {
        let pair = value.as_array()?;
        Some(p(pair.first()?.as_f64()?, pair.get(1)?.as_f64()?))
    };
    let number = |value: &semio_framework_pack_json::Value, key: &str| value.get(key).and_then(|v| v.as_f64());
    let colour = |value: Option<&semio_framework_pack_json::Value>, opacity: f64| -> Option<SemioRgba> {
        let channels = value?.as_array()?;
        let at = |i: usize| channels.get(i).and_then(|c| c.as_f64()).unwrap_or(1.0) as f32;
        Some(SemioRgba { r: at(0), g: at(1), b: at(2), a: at(3) * opacity as f32 })
    };
    let ellipse = |cx: f64, cy: f64, rx: f64, ry: f64| {
        vec![
            PathSegment::MoveTo { to: p(cx + rx, cy) },
            PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: false, sweep: true, to: p(cx - rx, cy) },
            PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: false, sweep: true, to: p(cx + rx, cy) },
            PathSegment::Close,
        ]
    };
    let mut styles = Vec::new();
    let mut children = Vec::new();
    for scene_json in scenes_json {
        let scene = semio_framework_pack_json::parse(scene_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        if let Some(error) = scene.get("error") {
            return Err(format!("the drawing kernel refused the scene: {error:?}"));
        }
        for item in scene.get("nodes").and_then(|n| n.as_array()).cloned().unwrap_or_default() {
            let Some(node) = item.get("node") else { continue };
            let matrix: Vec<f64> = item.get("transform").and_then(|t| t.as_array()).map(|t| t.iter().filter_map(|v| v.as_f64()).collect()).unwrap_or_default();
            let matrix = if matrix.len() == 6 { [matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5]] } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] };
            let opacity = item.get("opacity").and_then(|o| o.as_f64()).unwrap_or(1.0);
            let fill = item.get("fill").filter(|f| f.get("kind").and_then(|k| k.as_str()) == Some("solid")).and_then(|f| colour(f.get("color"), opacity));
            let stroke = item.get("stroke").and_then(|s| colour(s.get("color"), opacity));
            let stroke_width = item.get("stroke").and_then(|s| number(s, "width"));
            let name = format!("node-{}", styles.len());
            let kind = node.get("kind").and_then(|k| k.as_str()).unwrap_or_default();
            let segments: Vec<PathSegment> = match kind {
                "rect" => {
                    let (x, y, w, h) = (number(node, "x").unwrap_or(0.0), number(node, "y").unwrap_or(0.0), number(node, "width").unwrap_or(0.0), number(node, "height").unwrap_or(0.0));
                    vec![PathSegment::MoveTo { to: p(x, y) }, PathSegment::LineTo { to: p(x + w, y) }, PathSegment::LineTo { to: p(x + w, y + h) }, PathSegment::LineTo { to: p(x, y + h) }, PathSegment::Close]
                }
                "ellipse" => ellipse(number(node, "cx").unwrap_or(0.0), number(node, "cy").unwrap_or(0.0), number(node, "rx").unwrap_or(0.0), number(node, "ry").unwrap_or(0.0)),
                "circle" => {
                    let r = number(node, "r").unwrap_or(0.0);
                    ellipse(number(node, "cx").unwrap_or(0.0), number(node, "cy").unwrap_or(0.0), r, r)
                }
                "line" => vec![PathSegment::MoveTo { to: p(number(node, "x1").unwrap_or(0.0), number(node, "y1").unwrap_or(0.0)) }, PathSegment::LineTo { to: p(number(node, "x2").unwrap_or(0.0), number(node, "y2").unwrap_or(0.0)) }],
                "polygon" => {
                    let points: Vec<SemioPoint2> = node.get("points").and_then(|v| v.as_array()).map(|list| list.iter().filter_map(point).collect()).unwrap_or_default();
                    points.iter().enumerate().map(|(i, q)| if i == 0 { PathSegment::MoveTo { to: *q } } else { PathSegment::LineTo { to: *q } }).chain((!points.is_empty()).then_some(PathSegment::Close)).collect()
                }
                "path" => node
                    .get("segments")
                    .and_then(|s| s.as_array())
                    .map(|list| {
                        list.iter()
                            .filter_map(|segment| match segment.get("kind")?.as_str()? {
                                "move" => Some(PathSegment::MoveTo { to: point(segment.get("to")?)? }),
                                "line" => Some(PathSegment::LineTo { to: point(segment.get("to")?)? }),
                                "quad" => Some(PathSegment::QuadTo { c: point(segment.get("ctrl")?)?, to: point(segment.get("to")?)? }),
                                "cubic" => Some(PathSegment::CubicTo { c1: point(segment.get("ctrl1")?)?, c2: point(segment.get("ctrl2")?)?, to: point(segment.get("to")?)? }),
                                "arc" => Some(PathSegment::ArcTo { rx: number(segment, "rx")?, ry: number(segment, "ry")?, x_rotation: number(segment, "rotation")?, large_arc: segment.get("largeArc")?.as_bool()?, sweep: segment.get("sweep")?.as_bool()?, to: point(segment.get("to")?)? }),
                                "close" => Some(PathSegment::Close),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                "text" => {
                    let x = number(node, "x").ok_or("text x is missing")?;
                    let y = number(node, "y").ok_or("text y is missing")?;
                    let size = number(node, "size").filter(|size| *size > 0.0).ok_or("text size is invalid")?;
                    let family = node.get("family").and_then(|value| value.as_str()).and_then(DrawingTextFamily::parse).ok_or("text family is unsupported")?;
                    let content = node.get("content").and_then(|value| value.as_str()).ok_or("text content is missing")?;
                    let metadata = DrawingSourceTextMetadata { family: Some(DrawingNamedFamily::new(family.as_str().into()).map_err(|error| error.to_string())?), size: Some(DrawingSourceTextSize::unitless(size).map_err(|error| error.to_string())?), transform: Some(DrawingTextAffine { a: matrix[0], b: matrix[1], c: matrix[2], d: matrix[3], e: matrix[4], f: matrix[5] }) };
                    styles.push(DrawStyle { name: name.clone(), fill: fill.or(Some(SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: opacity as f32 })), stroke, stroke_width, opacity: None });
                    children.push(DrawNode::Text { value: content.to_string(), at: p(x, y), style: Some(name), metadata: Some(metadata) });
                    continue;
                }
                _ => continue,
            };
            if segments.is_empty() {
                continue;
            }
            styles.push(DrawStyle { name: name.clone(), fill, stroke, stroke_width, opacity: None });
            children.push(DrawNode::Path { segments: transformed_segments(&segments, &matrix), style: Some(name) });
        }
    }
    let mut extent = semio_s_artifact_procedural_2d_io_text::drawing_frame::DrawingExtent::default();
    for node in &children {
        match node {
            DrawNode::Path { segments, .. } => {
                for (points, _) in flatten_segments(segments, 1.0) {
                    for point in points { extent.include(point)?; }
                }
            }
            DrawNode::Text { at, metadata, .. } => {
                let point = metadata.as_ref().and_then(|metadata| metadata.transform).map_or([at.x, at.y], |m| [m.a * at.x + m.c * at.y + m.e, m.b * at.x + m.d * at.y + m.f]);
                extent.include(point)?;
            }
            _ => {}
        }
    }
    let frame = extent.frame()?;
    let shift = SemioTransform { translation: SemioPoint3 { x: frame.translation[0], y: frame.translation[1], z: 0.0 }, ..SemioTransform::identity() };
    Ok(SemioDrawingSnapshot {
        canvas: DrawCanvas { width: frame.canvas[0], height: frame.canvas[1], background: None },
        styles,
        layers: vec![DrawLayer { id: "generation".into(), name: "generation".into(), visible: true, root: DrawNode::Group { transform: shift, children } }],
        ..SemioDrawingSnapshot::default()
    })
}

/// 🖍️ The document's evaluated drawing: its flow program run through the preview evaluator and
/// every drawing it delivers into an output widget (`output_drawing_handles`) flattened by the flow
/// drawing kernel — the picture the editor's `drawing:out` port publishes.
pub fn generation2d_drawing(snapshot: &semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot) -> Result<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, String> {
    let eval_json = semio_s_artifact_procedural_2d_model::with_host(&snapshot.host_snapshot, |host| host.evaluate_with_seeds(|_| {}))
        .map_err(|error| error.into_message())?
        .map_err(|error| error.to_string())?;
    let outputs = semio_framework_pack_json::parse(&eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if let Some(message) = outputs.get("error").and_then(|error| error.as_str()) {
        return Err(message.into());
    }
    let handles = semio_s_artifact_procedural_2d_io_text::snapshot::output_drawing_handles(&snapshot.host_snapshot, &outputs);
    semio_drawing_from_scenes(&handles.iter().map(|handle| semio_os_flow::render_scene_json(handle)).collect::<Vec<_>>())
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
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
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
