//! 🚪️ equation -> semio document: the expression as a code block, then one table each for graph nodes, edges and points.

use crate::standards::v1::subsets::any::io::io_warning;
use crate::EquationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_mathematical_equation_snapshot::cas::fmt::display_string;
use semio_s_artifact_mathematical_equation_snapshot::standards::v1::subsets::any::schema::snapshot::equation_node_to_expr;
use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::{DocBlock, DocTableCell, DocTableRow, SemioDocumentSnapshot};

pub const DOCUMENT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

fn table(header: &[&str], rows: impl Iterator<Item = Vec<String>>) -> DocBlock {
    let row = |cells: Vec<String>| DocTableRow { cells: cells.into_iter().map(|text| DocTableCell { blocks: vec![DocBlock::paragraph(text)] }).collect() };
    DocBlock::Table { rows: std::iter::once(header.iter().map(ToString::to_string).collect()).chain(rows).map(row).collect() }
}

pub struct EquationIntoDocument;

impl Serializer<EquationSnapshot> for EquationIntoDocument {
    const INTO: Dialect = DOCUMENT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let blocks = vec![
            DocBlock::Code { language: Some("equation".into()), text: display_string(&equation_node_to_expr(&from.equation.expr)) },
            table(&["id", "label", "x", "y"], from.graph.nodes.iter().map(|node| vec![node.id.clone(), node.label.clone(), node.x.to_string(), node.y.to_string()])),
            table(&["id", "source", "target"], from.graph.edges.iter().map(|edge| vec![edge.id.clone(), edge.source.clone(), edge.target.clone()])),
            table(&["x", "y"], from.geometry.points.iter().map(|point| vec![point.x.to_string(), point.y.to_string()])),
        ];
        let document = SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() };
        Ok(IoOutcome {
            value: IoPayload::Binary(<SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&document)),
            diagnostics: vec![
                io_warning("equation.document.graph-settings", "graph direction, algorithm and seed are not part of the document"),
                io_warning("equation.document.expression-tree", "the expression is printed in canonical form; its authored tree and term labels are not kept"),
            ],
        })
    }
}
