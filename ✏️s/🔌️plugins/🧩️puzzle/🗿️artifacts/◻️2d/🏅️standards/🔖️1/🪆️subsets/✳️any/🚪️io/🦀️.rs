//! ◻️2d Native artifact facets and canonical typed foreign-format routes.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::schema::records::PUZZLE2D_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::standards::v1::subsets::any::schema::records::PUZZLE2D_EXPORT_STDIO_KINDS
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::Puzzle2dAnalyzer;
    use crate::Puzzle2dSnapshot;
    use crate::standards::v1::subsets::any::io::import::deserializers::board::{read_board, BoardFormat};
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.puzzle.puzzle2d", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    const DEP_SVG: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId("*") };
    const DEP_DXF: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    const DEP_DWG: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId("*") };
    const DEP_PDF: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId("*") };

    pub struct Puzzle2dComposerComposition;

    impl ArtifactComposition for Puzzle2dComposerComposition {
        type Snapshot = Puzzle2dSnapshot;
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
                    let analysis = Puzzle2dAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
                if source.dialect == DEP_TXT {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
                let format = [(DEP_SVG, BoardFormat::Svg), (DEP_DXF, BoardFormat::Dxf), (DEP_DWG, BoardFormat::Dwg), (DEP_PDF, BoardFormat::Pdf)].into_iter().find(|(dialect, _)| source.dialect == *dialect).map(|(_, format)| format);
                if let Some(format) = format {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes(),
                        AnalyzeSource::Binary(b) => b,
                    };
                    if let Ok(board) = read_board(bytes, format) {
                        let diagnostics = board.notices.iter().map(crate::standards::v1::subsets::any::io::board_diagnostic).collect();
                        return Ok(Composition { snapshot: board.value, confidence: semio_plugin::io::Confidence::Medium, diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "Puzzle2dComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition


//#region 🕸️BoardDrawing
/// 🎲️ The board as a node-link diagram: circle or rectangle nodes (the viewer's own shape rule and
/// defaults) labelled with their text, edges between node centres (an edge end names a node or one of its
/// handles), target regions as labelled frames; hidden items are left out. Every page export (svg, pdf,
/// png, dxf, dwg) draws this one picture.
pub fn puzzle2d_board_drawing(snapshot: &crate::Puzzle2dSnapshot) -> semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot {
    use semio_s_artifact_stdio_semio_drawing::io::diagram_drawing;
    use semio_s_artifact_stdio_semio_drawing::io::SemioDiagram;
    use semio_s_artifact_stdio_semio_drawing::io::SemioDiagramFrame;
    use semio_s_artifact_stdio_semio_drawing::io::SemioDiagramLink;
    use semio_s_artifact_stdio_semio_drawing::io::SemioDiagramNode;
    use semio_s_artifact_stdio_semio_drawing::io::SemioDiagramShape;
    let nodes = snapshot
        .nodes
        .iter()
        .filter(|node| node.visible != Some(false))
        .map(|node| {
            let scale = node.scale.unwrap_or(1.0);
            let rectangle = node.shape.as_ref().is_some_and(|shape| shape.eq_str("rectangle")) || (node.shape.is_none() && node.width.is_some());
            let shape = if rectangle { SemioDiagramShape::Rectangle { width: node.width.unwrap_or(48.0) * scale, height: node.height.unwrap_or(48.0) * scale } } else { SemioDiagramShape::Circle { radius: node.radius.unwrap_or(24.0) * scale } };
            SemioDiagramNode { id: node.id.to_string_owner(), x: node.x, y: node.y, shape, label: node.text.as_ref().filter(|text| !text.is_empty()).map(|text|text.to_string_owner()) }
        })
        .collect();
    let owners = board_edge_ends(snapshot);
    let end = |id: String| owners.get(&id).cloned().unwrap_or(id);
    let links = snapshot.edges.iter().filter(|edge| edge.visible != Some(false)).map(|edge| SemioDiagramLink { from: end(edge.source.to_string_owner()), to: end(edge.target.to_string_owner()), label: None }).collect();
    let frames = snapshot.target_regions.iter().filter(|region| !region.hidden).map(|region| SemioDiagramFrame { x: region.x, y: region.y, width: region.width, height: region.height, label: region.label.as_ref().map(|text|text.to_string_owner()) }).collect();
    diagram_drawing(&SemioDiagram { nodes, links, frames })
}

/// 🔌️ Every id an edge end may name, mapped to the node it sits on.
fn board_edge_ends(snapshot: &crate::Puzzle2dSnapshot) -> std::collections::HashMap<String, String> {
    let mut owners = std::collections::HashMap::new();
    for node in snapshot.nodes.iter() {
        let id = node.id.to_string_owner();
        for handle in node.handles.iter() {
            owners.insert(handle.id.to_string_owner(), id.clone());
        }
        owners.insert(id.clone(), id);
    }
    owners
}

/// 🩹️ What a picture of this board cannot hold, one notice per kind with its count.
pub fn puzzle2d_picture_losses(snapshot: &crate::Puzzle2dSnapshot) -> Vec<semio_framework_diagnostic::notice::Notice> {
    use semio_framework_diagnostic::notice::Notice;
    let hidden = snapshot.nodes.iter().filter(|node| node.visible == Some(false)).count() + snapshot.edges.iter().filter(|edge| edge.visible == Some(false)).count() + snapshot.target_regions.iter().filter(|region| region.hidden).count();
    let handles: usize = snapshot.nodes.iter().map(|node| node.handles.len()).sum();
    let kinds = snapshot.nodes.iter().filter(|node| node.node_kind.is_some() || node.icon_kind.is_some()).count() + snapshot.edges.iter().filter(|edge| edge.edge_kind.is_some()).count() + usize::from(snapshot.meta.kind_catalogs.is_some());
    let locked = snapshot.nodes.iter().filter(|node| node.locked == Some(true)).count() + snapshot.edges.iter().filter(|edge| edge.locked == Some(true)).count() + snapshot.target_regions.iter().filter(|region| region.locked).count();
    let owners = board_edge_ends(snapshot);
    let loose = snapshot.edges.iter().filter(|edge| !owners.contains_key(&edge.source.to_string_owner()) || !owners.contains_key(&edge.target.to_string_owner())).count();
    let empty = snapshot.target_regions.iter().filter(|region| !region.hidden && region.label.is_none() && !snapshot.nodes.iter().any(|node| node.x > region.x && node.x < region.x + region.width && node.y > region.y && node.y < region.y + region.height)).count();
    let rows: [(usize, &str, &str, &str); 6] = [
        (hidden, "hidden", "{count} hidden items are not drawn.", "{count} ausgeblendete Elemente werden nicht gezeichnet."),
        (handles, "handles", "{count} handles are not drawn.", "{count} Anschlüsse werden nicht gezeichnet."),
        (kinds, "kinds", "{count} kind or icon assignments are not stored.", "{count} Art- oder Symbolzuweisungen werden nicht gespeichert."),
        (locked, "locked", "{count} locks are not stored.", "{count} Sperren werden nicht gespeichert."),
        (loose, "loose-edges", "{count} edges with a missing end are not drawn.", "{count} Kanten mit fehlendem Ende werden nicht gezeichnet."),
        (empty, "empty-regions", "{count} empty unlabelled target regions will read back as nodes.", "{count} leere, unbeschriftete Zielbereiche werden beim Einlesen zu Knoten."),
    ];
    rows.into_iter().filter(|(count, ..)| *count > 0).map(|(count, code, en, de)| Notice::new(&format!("puzzle2d.export.{code}"), &[("count", count.to_string())], en.replace("{count}", &count.to_string()), de.replace("{count}", &count.to_string()))).collect()
}

/// 🩺️ One notice as a warning of an io route.
pub fn board_diagnostic(notice: &semio_framework_diagnostic::notice::Notice) -> semio_framework_diagnostic::Diagnostic {
    semio_framework_diagnostic::Diagnostic { code: notice.code.clone(), severity: semio_framework_diagnostic::Severity::Warning, span: semio_framework_diagnostic::TextSpan::at(1, 1), message: notice.text.in_locale("en").unwrap_or_default().to_string(), expected: None, scope: Default::default() }
}
//#endregion 🕸️BoardDrawing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🔁️board-round-trip/🦀️.rs"]
mod board_round_trip;
//#endregion 🧪️Tests

pub mod binary {
    pub use semio_s_artifact_puzzle_2d_mut_any_10::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::io::binary::inferences;
}

pub mod text {
    pub use semio_s_artifact_puzzle_2d_mut_any_10::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::io::text::inferences;
}

pub use semio_s_artifact_puzzle_2d_inferences::standards::v1::subsets::any::io::sqlite;

pub mod derived_construction {
    use crate::Puzzle2dDiff;
    use crate::Puzzle2dMutation;
    use crate::Puzzle2dSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct Puzzle2dBuilderConstruction {
        snapshot: Puzzle2dSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for Puzzle2dBuilderConstruction {
        type Snapshot = Puzzle2dSnapshot;
        type Mutation = Puzzle2dMutation;
        type Diff = Puzzle2dDiff;
        fn empty() -> Self {
            Self { snapshot: Puzzle2dSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self { snapshot: <Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?, diagnostics: Vec::new() })
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self { snapshot: <Puzzle2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?, diagnostics: Vec::new() })
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <Self::Mutation as protocol::ColdMutation<Self::Snapshot>>::diff(&mutation, &self.snapshot);
            match protocol::apply_diff_cold(outcome.diff(), &self.snapshot) {
                Ok(snapshot) => self.snapshot = snapshot,
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            let snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            self.snapshot = snapshot;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
}
pub use derived_construction::*;

pub mod derived_analysis {
    use crate::Puzzle2dSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Puzzle2dParts {
        pub snapshot: Option<Puzzle2dSnapshot>,
    }

    pub struct Puzzle2dAnalyzerAnalysis;

    impl ArtifactAnalysis for Puzzle2dAnalyzerAnalysis {
        type Parts = Puzzle2dParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.puzzle.puzzle2d", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Puzzle2dParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Puzzle2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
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
    pub spec Puzzle2dBuilderFacets {
        construction: Puzzle2dBuilderConstruction,
        analysis: Puzzle2dAnalyzerAnalysis,
        composition: Puzzle2dComposerComposition,
    }
    builder: Puzzle2dBuilder,
    analyzer: Puzzle2dAnalyzer,
    composer: Puzzle2dComposer,
);

pub use semio_s_artifact_puzzle_2d_owned_json as owned;

#[path="📇️routes/🦀️.rs"]
pub mod routes;
