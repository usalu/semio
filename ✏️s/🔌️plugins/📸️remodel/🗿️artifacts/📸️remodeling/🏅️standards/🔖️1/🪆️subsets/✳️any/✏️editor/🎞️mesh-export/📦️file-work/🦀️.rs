//! 📦️ The resumable mesh file export: indexes the original snapshot mesh (or walks its point cloud), copies it in small
//! turns, shrinks the texture, drives [`MeshFileWriter`] and hands the file to the host as a segmented download. Its
//! progress units are percent of the planned items.

use super::{RemodelingCommand, RemodelingPlayApp};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_export::source::{self, HandleCountCursor, MeshIndex, OriginalMeshLookup};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_export::MeshExportSnapshot;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_mesh_engine::io::binary::stream::GlbSource;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{EditorApp, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::{mesh_file_options, mesh_file_size_estimate, mesh_texture_edge, mesh_texture_fit, MeshFileError, MeshFileFormat, MeshFileMesh, MeshFileOptions, MeshFileTransform, MeshFileWriter, MeshTexture, MeshTextureMime, MeshTextureScaler};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_durable_chunk, ByteBuffer, Float32Buffer, RemodelingSnapshot, REMODELING_DOCUMENT_SCHEMA, DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME};
use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::mesh_file_pose;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::{colmap_views, ColmapViewsError};
use std::mem::size_of;

type App = EditorApp<RemodelingPlayApp>;

/// 🏷️ The command and tool id of the mesh file export.
pub const TOOL_ID: &str = "exportMeshFile";
/// 📦️ Largest encoded export command: three short choices.
pub const RAW_BYTES: usize = 65_536;
const PAYLOAD_SCHEMA: &str = "remodeling.scene.mesh-file.v1";
const PAGE: usize = ArtifactOutputChunks::CHUNK_BYTES;
/// 🧮️ Vertices or triangles copied before the turn yields.
const COPY_ITEMS: usize = 1024;
/// ✍️ Writer items written before the turn yields.
const WRITE_ITEMS: usize = 4096;
/// 📤️ Page operations performed before the turn yields.
const PAGE_OPERATIONS: usize = 64;
/// 🖼️ Texture scaling units performed before the turn yields.
const SCALE_UNITS: usize = 1;

/// ⚖️ The export runs in resumable turns and may produce one whole segmented download.
pub fn contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(RAW_BYTES, 4_096, 262_144, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, 4_000, 8, 4)
}

macro_rules! preview {
    ($en:literal, $de:literal) => {
        concat!("{\"en\":\"", $en, "\",\"de\":\"", $de, "\"}").as_bytes()
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Start,
    Cloud,
    CloudColours,
    Index,
    Positions,
    Normals,
    Uvs,
    Colors,
    Triangles,
    Texture,
    Scale,
    Write,
    Pages,
    Publish,
}

impl Stage {
    fn report(self) -> (&'static str, &'static [u8]) {
        match self {
            Self::Start | Self::Cloud | Self::CloudColours => ("remodeling-mesh-file-cloud", preview!("Reading the point cloud", "Punktwolke wird gelesen")),
            Self::Scale => ("remodeling-mesh-file-scale", preview!("Resizing the texture", "Textur wird verkleinert")),
            Self::Index => ("remodeling-mesh-file-index", preview!("Reading the mesh index", "Netzindex wird gelesen")),
            Self::Positions | Self::Normals | Self::Uvs | Self::Colors => ("remodeling-mesh-file-vertices", preview!("Reading vertices", "Eckpunkte werden gelesen")),
            Self::Triangles => ("remodeling-mesh-file-triangles", preview!("Reading triangles", "Dreiecke werden gelesen")),
            Self::Texture => ("remodeling-mesh-file-texture", preview!("Reading the texture", "Textur wird gelesen")),
            Self::Write => ("remodeling-mesh-file-write", preview!("Writing the file", "Datei wird geschrieben")),
            Self::Pages | Self::Publish => ("remodeling-mesh-file-download", preview!("Preparing the download", "Download wird vorbereitet")),
        }
    }
}

#[derive(Default, semio_framework_value::RetireOwned)]
struct Output {
    chunks: Option<ArtifactOutputChunks>,
    page: Option<Vec<u8>>,
}

fn refused(code: &'static str, message: impl Into<String>) -> OriginalTurnFailure {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.into()).into()
}

fn empty() -> OriginalTurnFailure {
    refused("remodeling.mesh-file.empty", "there is no mesh to export")
}

fn too_large() -> OriginalTurnFailure {
    refused("remodeling.mesh-file.too-large", "the mesh file is larger than one download")
}

fn unwritable(error: MeshFileError) -> OriginalTurnFailure {
    match error {
        MeshFileError::EmptyMesh => empty(),
        MeshFileError::TooLarge => too_large(),
        error => refused("remodeling.mesh-file.invalid", error.to_string()),
    }
}

fn oversized(texture_heavy: bool) -> OriginalTurnFailure {
    if texture_heavy {
        refused("remodeling.mesh-file.texture-too-large", "the file would exceed one download; choose a smaller texture size")
    } else {
        too_large()
    }
}

/// ☁️ The stored leaves of one cloud attribute.
enum CloudPoints<'a> {
    Values(&'a [f32]),
    Leaves(&'a [ByteBuffer]),
}

enum CloudColours<'a> {
    Bytes(&'a [u8]),
    Leaves(&'a [ByteBuffer]),
    None,
}

/// 🔭️ The reconstructed cloud: the dense one when it has points and the file is not sparse by nature, else the sparse one.
fn cloud<'a>(snapshot: &'a RemodelingSnapshot, sparse_only: bool) -> Option<(CloudPoints<'a>, CloudColours<'a>)> {
    let points = |buffer: &'a Float32Buffer| match buffer {
        Float32Buffer::Inline { values } => (!values.is_empty()).then_some(CloudPoints::Values(values)),
        Float32Buffer::Content { content_id, chunk_count } => snapshot
            .durable_artifacts
            .get(content_id.as_str())
            .filter(|artifact| artifact.kind == "sparse" && *chunk_count != 0 && artifact.chunks.len() as u64 == *chunk_count)
            .map(|artifact| CloudPoints::Leaves(&artifact.chunks)),
    };
    let stored = |id: &str| {
        snapshot
            .assets
            .get(id)
            .and_then(|handle| snapshot.durable_artifacts.get(&handle.child_id))
            .filter(|artifact| artifact.kind == "image" && artifact.mime.as_deref() == Some(SPARSE_COLOURS_MIME))
            .map_or(CloudColours::None, |artifact| CloudColours::Leaves(&artifact.chunks))
    };
    let dense = snapshot.results.dense.as_ref().and_then(|cloud| Some((points(&cloud.positions)?, cloud.colors.as_ref().map_or_else(|| stored(DENSE_COLOURS_ASSET_ID), |colors| CloudColours::Bytes(&colors.0)))));
    dense.filter(|_| !sparse_only).or_else(|| {
        let sparse = snapshot.results.sparse.as_ref()?;
        let positions = points(&sparse.points)?;
        let colours = match &sparse.colors {
            Some(colors) => CloudColours::Bytes(&colors.0),
            None => stored(SPARSE_COLOURS_ASSET_ID),
        };
        Some((positions, colours))
    })
}

/// 📍️ Gives a COLMAP file the recovered cameras in its own coordinates; other files have none.
fn posed(writer: MeshFileWriter, snapshot: &RemodelingSnapshot, options: MeshFileOptions) -> Result<MeshFileWriter, OriginalTurnFailure> {
    if options.format != MeshFileFormat::ColmapZip {
        return Ok(writer);
    }
    let refusal = |error| match error {
        ColmapViewsError::NoCameras => refused("remodeling.mesh-file.no-cameras", "there are no recovered cameras to export"),
        error => refused("remodeling.mesh-file.invalid", error.to_string()),
    };
    let (cameras, images) = colmap_views(snapshot, |position, rotation| mesh_file_pose(&options, position, rotation).unwrap_or((position, rotation))).map_err(refusal)?;
    Ok(writer.with_poses(&cameras, &images))
}

/// 📦️ The mounted mesh file producer: the source index, the copied mesh, the writer and the output pages.
pub struct MeshFileWork {
    stage: Stage,
    at: usize,
    parser: HandleCountCursor,
    declared: Option<u64>,
    lookup: Option<OriginalMeshLookup>,
    index: MeshIndex,
    mesh: MeshFileMesh,
    writer: Option<MeshFileWriter>,
    file: Vec<u8>,
    options: Option<MeshFileOptions>,
    edge: Option<u32>,
    scaler: Option<MeshTextureScaler>,
    leaf: usize,
    offset: usize,
    partial: [u8; 12],
    filled: usize,
    totals: [u64; 4],
    reported: u64,
    name: &'static str,
    mime: &'static str,
    output: ControlledRetirement<Output>,
    complete: bool,
    closing: bool,
    released: bool,
}

impl Default for MeshFileWork {
    fn default() -> Self {
        Self {
            stage: Stage::Start,
            at: 0,
            parser: HandleCountCursor::new(),
            declared: None,
            lookup: None,
            index: MeshIndex::new(),
            mesh: MeshFileMesh::default(),
            writer: None,
            file: Vec::new(),
            options: None,
            edge: None,
            scaler: None,
            leaf: 0,
            offset: 0,
            partial: [0; 12],
            filled: 0,
            totals: [0; 4],
            reported: 0,
            name: "",
            mime: "",
            output: ControlledRetirement::retain(Output::default()),
            complete: false,
            closing: false,
            released: false,
        }
    }
}

impl MeshFileWork {
    fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.at = 0;
    }

    fn options(&self) -> Result<MeshFileOptions, ValueError> {
        self.options.ok_or_else(|| ValueError::invariant("mesh file export has no options"))
    }

    fn start(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let RemodelingCommand::ExportMeshFile(command) = input.command else { return Err(ValueError::invariant("mesh file export command changed").into()) };
        let unknown = || refused("remodeling.mesh-file.options", "this file kind does not offer the chosen format, unit, up axis or texture size");
        let mut options = mesh_file_options(&command.format, &command.unit, &command.up).ok_or_else(unknown)?;
        let placement = &input.snapshot.placement;
        let [w, x, y, z] = placement.rotation_wxyz.map(|value| value as f32);
        options.transform = MeshFileTransform { scale: placement.scale as f32, rotation: [x, y, z, w], translation: placement.translation.map(|value| value as f32) };
        self.edge = mesh_texture_edge(&command.texture).ok_or_else(unknown)?;
        self.options = Some(options);
        cx.consume_fuel(1);
        self.enter(if matches!(options.format, MeshFileFormat::PlyCloud | MeshFileFormat::Las | MeshFileFormat::ColmapZip) { Stage::Cloud } else { Stage::Index });
        Ok(())
    }

    /// 🧮️ Plans the items of every phase once the counts are known and refuses a file larger than one download.
    fn plan(&mut self, vertices: usize, triangles: usize, load: usize, scale: usize, texture_bytes: usize) -> Result<(), OriginalTurnFailure> {
        let format = self.options()?.format;
        let estimate = mesh_file_size_estimate(format, vertices, triangles, texture_bytes);
        if estimate > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
            return Err(oversized(texture_bytes > estimate / 2));
        }
        self.totals = [load as u64, scale as u64, (vertices * 3 + triangles) as u64, (estimate / PAGE + 1) as u64];
        Ok(())
    }

    fn finished_items(&self) -> u64 {
        let [load, scale, write, output] = self.totals;
        let share = |total: u64, done: u64, of: u64| total * done.min(of) / of.max(1);
        let mesh = &self.mesh;
        let copied = (mesh.positions.len() + mesh.normals.len() + mesh.uvs.len() + mesh.colors.len() + mesh.indices.len() + mesh.texture.as_ref().map_or(0, |texture| texture.bytes.len() / PAGE)) as u64;
        match self.stage {
            Stage::Start | Stage::Index => 0,
            Stage::Scale => load + self.scaler.as_ref().map_or(0, |scaler| share(scale, scaler.progress().0, scaler.progress().1)),
            Stage::Write => load + scale + self.writer.as_ref().map_or(0, |writer| share(write, writer.progress().0 as u64, writer.progress().1 as u64)),
            Stage::Pages => load + scale + write + share(output, self.at as u64, self.file.len() as u64),
            Stage::Publish => load + scale + write + output,
            _ => copied.min(load),
        }
    }

    fn percent(&self) -> u64 {
        self.finished_items() * 100 / self.totals.iter().sum::<u64>().max(1)
    }

    /// ☁️ Copies points, then colours, a bounded number per turn.
    fn advance_cloud(&mut self, snapshot: &RemodelingSnapshot, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let lost = || ValueError::literal(ValueRefusalKind::InvariantViolated, "mesh file export lost its stored point cloud");
        let sparse_only = self.options()?.format == MeshFileFormat::ColmapZip;
        let (points, colours) = cloud(snapshot, sparse_only).ok_or_else(|| refused("remodeling.mesh-file.no-cloud", "there is no point cloud to export"))?;
        if self.totals == [0; 4] {
            let count = match points {
                CloudPoints::Values(values) => values.len() / 3,
                CloudPoints::Leaves(leaves) => leaves.len() * (leaves.first().map_or(0, |leaf| leaf.0.len()) / 12),
            };
            self.plan(count, 0, count * 2, 0, 0)?;
        }
        for _ in 0..COPY_ITEMS {
            if cx.fuel_remaining() < 32 || cx.should_yield() {
                break;
            }
            cx.consume_fuel(1);
            if self.stage == Stage::Cloud {
                match points {
                    CloudPoints::Values(values) => {
                        let Some(value) = values.get(self.at * 3..self.at * 3 + 3) else {
                            self.enter(Stage::CloudColours);
                            break;
                        };
                        self.mesh.positions.push([value[0], value[1], value[2]]);
                        self.at += 1;
                    }
                    CloudPoints::Leaves(leaves) => {
                        let Some(leaf) = leaves.get(self.leaf) else {
                            (self.leaf, self.offset, self.filled) = (0, 0, 0);
                            self.enter(Stage::CloudColours);
                            break;
                        };
                        let leaf = remodeling_durable_chunk(leaf).ok_or_else(lost)?;
                        let Some(bytes) = leaf.get(self.offset..self.offset + 4) else {
                            (self.leaf, self.offset) = (self.leaf + 1, 0);
                            continue;
                        };
                        self.partial[self.filled..self.filled + 4].copy_from_slice(bytes);
                        (self.offset, self.filled) = (self.offset + 4, self.filled + 4);
                        if self.filled == 12 {
                            let part = |at: usize| f32::from_le_bytes([self.partial[at], self.partial[at + 1], self.partial[at + 2], self.partial[at + 3]]);
                            self.mesh.positions.push([part(0), part(4), part(8)]);
                            self.filled = 0;
                        }
                    }
                }
                if self.mesh.positions.len() * 15 > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
                    return Err(too_large());
                }
            } else {
                let next = match colours {
                    CloudColours::Bytes(bytes) => bytes.get(self.at).copied(),
                    CloudColours::Leaves(leaves) => {
                        while leaves.get(self.leaf).is_some_and(|leaf| self.offset >= leaf.0.len()) {
                            (self.leaf, self.offset) = (self.leaf + 1, 0);
                        }
                        leaves.get(self.leaf).map(|leaf| leaf.0[self.offset])
                    }
                    CloudColours::None => None,
                };
                let Some(byte) = next else {
                    if self.mesh.colors.len() != self.mesh.positions.len() {
                        self.mesh.colors = Vec::new();
                    }
                    let count = self.mesh.positions.len();
                    self.plan(count, 0, count * 2, 0, 0)?;
                    self.enter(Stage::Write);
                    break;
                };
                (self.at, self.offset) = (self.at + 1, self.offset + 1);
                self.partial[self.filled] = byte;
                self.filled += 1;
                if self.filled == 3 {
                    self.mesh.colors.push([self.partial[0], self.partial[1], self.partial[2]]);
                    self.filled = 0;
                }
            }
        }
        Ok(())
    }

    fn advance_scale(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let broken = |message: &'static str| refused("remodeling.mesh-file.texture", message);
        if self.scaler.is_none() {
            let (Some(texture), Some(edge)) = (self.mesh.texture.take(), self.edge) else { return Err(ValueError::invariant("mesh file export has no texture to resize").into()) };
            self.scaler = Some(MeshTextureScaler::new(texture, edge).map_err(broken)?);
        }
        let mut ready = false;
        for _ in 0..SCALE_UNITS {
            if ready || cx.fuel_remaining() < 32 || cx.should_yield() {
                break;
            }
            cx.consume_fuel(32);
            ready = self.scaler.as_mut().ok_or_else(|| ValueError::invariant("mesh texture scaler is absent"))?.step().map_err(broken)?;
        }
        if ready {
            self.mesh.texture = self.scaler.take().map(MeshTextureScaler::finish);
            self.enter(Stage::Write);
        }
        Ok(())
    }

    fn advance_index(&mut self, snapshot: &RemodelingSnapshot, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let handle = snapshot.mesh_export_handle();
        if cx.fuel_remaining() < 80 {
            return Ok(());
        }
        let (constant_empty, boxed, compared) = source::constant_mesh(&handle.child_id);
        cx.consume_fuel(compared);
        if constant_empty || boxed {
            return Err(empty());
        }
        let grant = cx.retained_grant();
        if self.declared.is_none() {
            let extra = size_of::<Option<u64>>();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < 64 + extra || grant.maximum_depth == 0 {
                return Ok(());
            }
            let turn = self.parser.advance(handle, 1, grant.maximum_copy_bytes - extra, grant.maximum_depth, cx.fuel_remaining()).map_err(|error| ValueError::literal(ValueRefusalKind::InvariantViolated, error.reason))?;
            let mut copied = turn.copied_bytes;
            if turn.complete {
                self.declared = turn.value;
                copied += extra;
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: usize::from(turn.work != 0), copied_bytes: copied, ..Default::default() })?;
            cx.consume_fuel(turn.work);
            return Ok(());
        }
        let store = snapshot.mesh_export_store();
        let lookup = self.lookup.get_or_insert_with(|| OriginalMeshLookup::new(store, handle));
        if !lookup.is_complete() {
            if semio_plugin::app::plugin_grant_funds(OriginalMeshLookup::DEMAND, grant) && grant.maximum_items != 0 {
                semio_framework_job::receive_original_retained_work(cx, lookup.advance(store, handle, grant, 1))?;
            }
            return Ok(());
        }
        let original = lookup.result(store, handle)?;
        if original.is_none() {
            return Err(empty());
        }
        let turn = if !self.index.is_ready() {
            self.index.advance(handle, self.declared.unwrap_or(0), original, grant.maximum_items, grant.maximum_copy_bytes, grant.maximum_capacity_bytes, grant.maximum_depth, cx.fuel_remaining())
        } else if self.index.texture_pending() {
            self.index.advance_texture(snapshot.mesh_export_texture(), grant.maximum_items, grant.maximum_copy_bytes, grant.maximum_depth, cx.fuel_remaining())
        } else {
            let source = self.index.source(original, snapshot.mesh_export_texture());
            let (vertices, triangles) = (source.vertices(), source.indices() / 3);
            let textured = self.options()?.format.is_textured() && source.has_uvs();
            let bytes = if textured { source.texture_len() } else { 0 };
            let size = snapshot.mesh_export_texture().map(|texture| (texture.width, texture.height));
            let shrunk = size.zip(self.edge).filter(|(size, edge)| textured && size.0.max(size.1) > *edge);
            let (scale, stored) = match shrunk {
                Some(((width, height), edge)) => {
                    let (small_width, small_height) = mesh_texture_fit((width, height), edge);
                    let area = u64::from(width) * u64::from(height);
                    (height as usize + 2 * small_height as usize, (bytes as u64 * u64::from(small_width) * u64::from(small_height) / area.max(1)) as usize)
                }
                None => (0, bytes),
            };
            let attributes = 1 + usize::from(source.has_normals()) + usize::from(source.has_uvs()) + usize::from(source.has_colors());
            self.plan(vertices, triangles, vertices * attributes + triangles + bytes / PAGE, scale * 64, stored)?;
            self.enter(Stage::Positions);
            return Ok(());
        };
        let turn = turn.map_err(|error| ValueError::literal(ValueRefusalKind::InvariantViolated, error.reason))?;
        cx.consume_retained(RetainedCloneProgress { copied_items: usize::from(turn.work != 0), copied_bytes: turn.copied_bytes, retained_capacity_bytes: turn.retained_capacity_bytes, ..Default::default() })?;
        cx.consume_fuel(turn.work);
        Ok(())
    }

    fn advance_copy(&mut self, snapshot: &RemodelingSnapshot, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let lost = || ValueError::literal(ValueRefusalKind::InvariantViolated, "mesh file export lost its indexed original source");
        let original = self.lookup.as_ref().map(|lookup| lookup.result(snapshot.mesh_export_store(), snapshot.mesh_export_handle())).transpose()?.flatten();
        let texture = snapshot.mesh_export_texture();
        let source = self.index.source(original, texture);
        if !source.valid_layout() {
            return Err(lost().into());
        }
        let (vertices, triangles) = (source.vertices(), source.indices() / 3);
        if vertices == 0 || triangles == 0 {
            return Err(empty());
        }
        let textured = self.options()?.format.is_textured();
        let (count, next) = match self.stage {
            Stage::Positions => (vertices, Stage::Normals),
            Stage::Normals => (if source.has_normals() { vertices } else { 0 }, Stage::Uvs),
            Stage::Uvs => (if source.has_uvs() { vertices } else { 0 }, Stage::Colors),
            Stage::Colors => (if source.has_colors() { vertices } else { 0 }, Stage::Triangles),
            Stage::Triangles => (triangles, Stage::Texture),
            _ => (if source.has_uvs() && textured { source.texture_len() } else { 0 }, Stage::Write),
        };
        let mime = match texture.and_then(|texture| texture.mime.as_deref()) {
            Some("image/png") => Some(MeshTextureMime::Png),
            Some("image/jpeg") => Some(MeshTextureMime::Jpeg),
            _ => None,
        };
        for _ in 0..COPY_ITEMS {
            if self.at >= count || cx.fuel_remaining() < 32 || cx.should_yield() {
                break;
            }
            let at = self.at;
            let (work, step) = match self.stage {
                Stage::Positions => {
                    let (value, work) = source.position(at);
                    self.mesh.positions.push(value.ok_or_else(lost)?);
                    (work, 1)
                }
                Stage::Normals => {
                    let (value, work) = source.normal(at);
                    self.mesh.normals.push(value.ok_or_else(lost)?);
                    (work, 1)
                }
                Stage::Uvs => {
                    let (value, work) = source.uv(at);
                    self.mesh.uvs.push(value.ok_or_else(lost)?);
                    (work, 1)
                }
                Stage::Colors => {
                    let (value, work) = source.color(at);
                    self.mesh.colors.push(value.ok_or_else(lost)?);
                    (work, 1)
                }
                Stage::Triangles => {
                    let mut triangle = [0; 3];
                    let mut work = 0;
                    for (corner, slot) in triangle.iter_mut().enumerate() {
                        let (value, spent) = source.index(at * 3 + corner);
                        *slot = value.ok_or_else(lost)?;
                        work += spent;
                    }
                    self.mesh.indices.push(triangle);
                    (work, 1)
                }
                _ => {
                    let Some(mime) = mime else {
                        self.at = count;
                        break;
                    };
                    let run = source.texture_run(at).filter(|run| !run.is_empty()).ok_or_else(lost)?;
                    self.mesh.texture.get_or_insert_with(|| MeshTexture { bytes: Vec::new(), mime }).bytes.extend_from_slice(run);
                    (8, run.len())
                }
            };
            cx.consume_fuel(work);
            self.at += step;
        }
        if self.at >= count {
            let resize = next == Stage::Write && self.totals[1] != 0 && self.mesh.texture.is_some();
            self.enter(if resize { Stage::Scale } else { next });
        }
        Ok(())
    }

    fn advance_write(&mut self, snapshot: &RemodelingSnapshot, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(writer) = self.writer.as_mut() {
            if writer.step(WRITE_ITEMS) {
                let writer = self.writer.take().ok_or_else(|| ValueError::invariant("mesh file writer is absent"))?;
                self.file = writer.finish();
                if self.file.len() > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
                    return Err(too_large());
                }
                if let Some(chunks) = self.output.original().and_then(|output| output.chunks.as_ref()) {
                    chunks.declare_total(self.file.len());
                }
                self.enter(Stage::Pages);
            }
        } else {
            let options = self.options()?;
            let writer = match MeshFileWriter::new_retaining_mesh(std::mem::take(&mut self.mesh), options) {
                Ok(writer) => writer,
                Err((error, mesh)) => { self.mesh = mesh; return Err(unwritable(error)); }
            };
            let writer = posed(writer, snapshot, self.options()?)?;
            (self.name, self.mime) = (writer.file_name(), writer.mime());
            self.writer = Some(writer);
        }
        cx.consume_fuel(1);
        Ok(())
    }

    fn page_demand(&self) -> RetirementDemand {
        let page = self.output.original().and_then(|output| output.page.as_ref());
        match page {
            Some(page) if page.len() == PAGE || self.at == self.file.len() && !page.is_empty() => ArtifactOutputChunks::original_push_demands(),
            _ if self.at == self.file.len() => ArtifactOutputChunks::original_seal_demands(),
            None => RetirementDemand { capacity_bytes: PAGE, depth: 1, ..Default::default() },
            Some(_) => RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() },
        }
    }

    fn advance_pages(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        for _ in 0..PAGE_OPERATIONS {
            let demand = self.page_demand();
            if cx.should_yield() || !cx.retained_work_can_enter(demand) {
                break;
            }
            let end = self.at == self.file.len();
            let output = self.output.original_mut().ok_or_else(|| ValueError::invariant("mesh file output is retiring"))?;
            let chunks = output.chunks.as_ref().ok_or_else(|| ValueError::invariant("mesh file output queue is absent"))?;
            if output.page.as_ref().is_some_and(|page| page.len() == PAGE || end && !page.is_empty()) {
                if !chunks.push_original(&mut output.page, None, cx)? {
                    break;
                }
            } else if end {
                if chunks.seal_original(cx)? {
                    self.stage = Stage::Publish;
                }
                break;
            } else if let Some(page) = output.page.as_mut() {
                let room = (PAGE - page.len()).min(self.file.len() - self.at).min(cx.retained_grant().maximum_copy_bytes);
                if room == 0 || !cx.charge_work_unit() {
                    break;
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: room, ..Default::default() })?;
                page.extend_from_slice(&self.file[self.at..self.at + room]);
                self.at += room;
            } else {
                if !cx.charge_work_unit() {
                    break;
                }
                let mut page = Vec::new();
                page.try_reserve_exact(PAGE).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "mesh file page allocation failed"))?;
                let capacity = page.capacity();
                output.page = Some(page);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() })?;
            }
        }
        Ok(())
    }

    fn publish_demand(&self) -> RetirementDemand {
        let bytes = self.name.len() + self.mime.len();
        RetirementDemand { copy_bytes: bytes + size_of::<ArtifactDownloadOutput>(), capacity_bytes: bytes, depth: 1, ..Default::default() }
    }

    fn publish(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {
        let demand = self.publish_demand();
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() {
            return Ok(None);
        }
        let output = self.output.original_mut().ok_or_else(|| ValueError::invariant("mesh file output is retiring"))?;
        let chunks = output.chunks.take().ok_or_else(|| ValueError::invariant("mesh file output queue is absent"))?;
        let (name, mime) = (self.name.to_string(), self.mime.to_string());
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: name.capacity() + mime.capacity(), ..Default::default() })?;
        let download = ArtifactDownloadOutput::new(name, mime, None, chunks)?;
        self.complete = true;
        Ok(Some(download))
    }
}

impl ArtifactCommandWork<App> for MeshFileWork {
    fn tool_id(&self) -> &'static str {
        TOOL_ID
    }

    fn extent(&self, command: &RemodelingCommand, _: &RemodelingSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (!self.complete && matches!(command, RemodelingCommand::ExportMeshFile(_))).then_some(1)
    }

    fn receive_original_output_chunks(&mut self, chunks: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        let output = self.output.original_mut().ok_or_else(|| ValueError::invariant("mesh file output is retiring"))?;
        if output.chunks.is_some() {
            return Ok(true);
        }
        if chunks.is_none() {
            return Err(ValueError::invariant("mesh file output queue is absent").into());
        }
        if !cx.charge_retained_item(2 * size_of::<Option<ArtifactOutputChunks>>(), 0, 0)? {
            return Ok(false);
        }
        output.chunks = chunks.take();
        Ok(true)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, _: usize) -> Result<RetirementDemand, ValueError> {
        Ok(match self.stage {
            Stage::Index => RetirementDemand { copy_bytes: 192, depth: 1, ..Default::default() },
            Stage::Pages => self.page_demand(),
            Stage::Publish => self.publish_demand(),
            _ => RetirementDemand { depth: 1, ..Default::default() },
        })
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "mesh file export was cancelled").into());
        }
        if self.complete {
            return Err(ValueError::invariant("mesh file export already completed").into());
        }
        let (stage, preview) = self.stage.report();
        cx.set_stage(stage);
        match self.stage {
            Stage::Start => self.start(input, cx)?,
            Stage::Cloud | Stage::CloudColours => self.advance_cloud(input.snapshot, cx)?,
            Stage::Index => self.advance_index(input.snapshot, cx)?,
            Stage::Scale => self.advance_scale(cx)?,
            Stage::Write => self.advance_write(input.snapshot, cx)?,
            Stage::Pages => self.advance_pages(cx)?,
            Stage::Publish => {
                if let Some(download) = self.publish(cx)? {
                    return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
                }
            }
            _ => self.advance_copy(input.snapshot, cx)?,
        }
        if self.reported < self.percent() {
            self.reported += 1;
            return Ok(ArtifactCommandWorkStep::Progress { stage, preview });
        }
        Ok(ArtifactCommandWorkStep::Pending { stage, preview })
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn terminal_is_empty(&self) -> bool {
        self.released && self.output.terminal_is_empty()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        if self.released { Ok(self.output.selected_demand(0)?.copy_bytes) } else { Ok(0) }
    }

    fn next_close_capacity_byte_demand(&self, bytes: usize) -> Result<usize, ValueError> {
        if self.released { Ok(self.output.selected_demand(bytes)?.capacity_bytes) } else { Ok(0) }
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        if self.released { Ok(self.output.selected_demand(0)?.release_bytes) } else { Ok(0) }
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        if self.released { Ok(self.output.selected_demand(0)?.depth) } else { Ok(1) }
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing {
            return Ok(InteractiveJobCloseStep::Blocked);
        }
        if !self.released {
            if cx.retained_grant().maximum_items == 0 {
                return Ok(InteractiveJobCloseStep::Blocked);
            }
            let progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            cx.consume_retained(progress)?;
            self.mesh = MeshFileMesh::default();
            self.writer = None;
            self.scaler = None;
            self.file = Vec::new();
            self.released = true;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let demand = self.output.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.output.step(effect.grant().maximum_copy_bytes, effect))
    }
}

/// 🏭️ The retained command factory of the mesh file export.
pub struct RemodelingMeshFileJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl RemodelingMeshFileJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: vec![ToolFactoryKey::new(controller_id, TOOL_ID)] }
    }
}

impl ToolJobFactory for RemodelingMeshFileJobFactory {
    type Payload = ArtifactRetainedCommandPayload<App>;
    type Job = ArtifactRetainedCommandJob<App>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RemodelingMeshFileJobFactory {
    type Owner = App;
    const TOOL_IDS: &'static [&'static str] = &[TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: TOOL_ID, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }];
}
