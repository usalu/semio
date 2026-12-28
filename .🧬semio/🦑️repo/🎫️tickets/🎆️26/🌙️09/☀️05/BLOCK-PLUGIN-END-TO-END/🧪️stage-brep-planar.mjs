import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const base = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep";
const modulePath = `${base}/💰️planar/🦀️.rs`;
const parentPath = `${base}/🦀️.rs`;
const testPath = `${base}/🧪️tests/🦀️.rs`;
const manifestPath = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const source = `//! 💰️ Funded planar preview and zero-copy GLB source for a small admitted BRep.
use super::{AdmittedBrep, Frame, Refusal, Unit, body_from_snapshot_with_face_ids};
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_tessellation::{PlanarPreviewRoot, TessellationJob};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
pub use semio_framework_mesh_engine::{MeshData as PlanarMesh, io::binary::stream::{GlbCursor, GlbSource}};

/// 📐️ A bounded one-face or one-solid profile; cold snapshot-to-body admission remains separate.
#[derive(semio_framework_value::RetireOwned)]
pub struct FundedPlanar { body: Body, root: PlanarPreviewRoot, job: TessellationJob }

impl FundedPlanar {
    /// 🎟️ Selects a small admitted planar profile before allocating preview buffers.
    pub fn start(source: &AdmittedBrep) -> Result<Self, Refusal> {
        let snapshot = source.snapshot();
        if snapshot.vertices.len() > 16 || snapshot.edges.len() > 24 || snapshot.faces.len() > 4 { return Err(Refusal::Topology); }
        let (body, faces) = body_from_snapshot_with_face_ids(snapshot).map_err(|_| Refusal::Topology)?;
        let root = if snapshot.faces.len() == 1 && snapshot.solids.is_empty() && snapshot.shells.is_empty() {
            PlanarPreviewRoot::Face(faces[0].1)
        } else if snapshot.solids.len() == 1 && snapshot.shells.len() == 1 && snapshot.shells[0].faces.len() == snapshot.faces.len() {
            PlanarPreviewRoot::Solid(body.solids.ids().next().ok_or(Refusal::Topology)?)
        } else { return Err(Refusal::Topology); };
        let job = TessellationJob::for_planar_shape(root, 1, 0.01);
        Ok(Self { body, root, job })
    }
    /// 📏️ Quotes the next topology or mesh allocation.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> { self.job.planar_preview_demand(&self.body, None) }
    /// ⏱️ Advances at most one funded planar event.
    pub fn step(&mut self, grant: RetainedCloneGrant) -> Result<(Option<PlanarMesh>, RetainedCloneProgress), ValueError> {
        self.job.step_planar_funded(&self.body, self.root, None, 1, grant)
    }
    /// 🛑️ Cancels without publishing a partial mesh.
    pub fn cancel(&mut self) { self.job.cancel(); }
    /// 🧹️ Transfers body and tessellator to typed retirement.
    pub fn detach_retirement(self) -> semio_framework_value::retirement::controlled::ControlledRetirement<Self> {
        semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_| panic!("funded planar retirement"))
    }
}

/// 🧭️ Lends a funded mesh as metre, right-handed Y-up GLB input without allocating.
pub struct PlanarGlbSource<'a> { pub mesh: &'a PlanarMesh, pub unit: Unit, pub frame: Frame }
impl PlanarGlbSource<'_> {
    fn convert(&self, point: [f32; 3], scale: f32) -> Option<[f32; 3]> {
        let [x,y,z] = point.map(|v| v * scale);
        let result = match self.frame { Frame::YUp => [x,y,z], Frame::ZUp => [x,z,-y] };
        result.iter().all(|v| v.is_finite()).then_some(result)
    }
}
impl GlbSource for PlanarGlbSource<'_> {
    fn read_work(&self) -> u64 { self.mesh.read_work().saturating_add(16) }
    fn valid_layout(&self) -> bool { self.mesh.valid_layout() && self.mesh.has_normals() }
    fn vertices(&self) -> usize { self.mesh.vertices() }
    fn indices(&self) -> usize { self.mesh.indices() }
    fn has_normals(&self) -> bool { true }
    fn position(&self, index: usize) -> (Option<[f32;3]>, u64) {
        let (point, work) = self.mesh.position(index);
        (point.and_then(|p| self.convert(p, match self.unit { Unit::Metre => 1.0, Unit::Millimetre => 0.001 })), work)
    }
    fn normal(&self, index: usize) -> (Option<[f32;3]>, u64) {
        let (normal, work) = self.mesh.normal(index);
        (normal.and_then(|p| self.convert(p, 1.0)), work)
    }
    fn index(&self, index: usize) -> (Option<u32>, u64) { self.mesh.index(index) }
}

/// 📏️ Maximum encoded source and generated GLB sizes for the first derived profile.
pub const SMALL_PACK_BYTES: usize = 65_536;
pub const SMALL_GLB_BYTES: usize = 65_536;

/// 🪪️ A borrowed typed carrier header; its body is not yet decoded or admitted.
pub struct SmallBrepCarrier<'a> { pub source_id: &'a str, pub unit: Unit, pub frame: Frame, pub pack: &'a [u8] }

/// 🔍️ Checks carrier identity, lengths and coordinate metadata before any pack copy.
pub fn preflight_carrier<'a>(schema: &str, bytes: &'a [u8], expected_id: &str) -> Result<SmallBrepCarrier<'a>, Refusal> {
    if schema != semio_s_artifact_stdio_binary_snapshot::STDIO_BINARY_DOCUMENT_SCHEMA || bytes.len() < 13 || &bytes[..5] != b"SBRP\\x01" { return Err(Refusal::Encoding); }
    let unit = match bytes[5] { 1 => Unit::Metre, 2 => Unit::Millimetre, _ => return Err(Refusal::Unit) };
    let frame = match bytes[6] { 1 => Frame::YUp, 2 => Frame::ZUp, _ => return Err(Refusal::Frame) };
    let id_len = u16::from_le_bytes([bytes[7],bytes[8]]) as usize;
    let pack_len = u32::from_le_bytes([bytes[9],bytes[10],bytes[11],bytes[12]]) as usize;
    if id_len == 0 || id_len > 256 || pack_len == 0 || pack_len > SMALL_PACK_BYTES || 13usize.checked_add(id_len).and_then(|n| n.checked_add(pack_len)) != Some(bytes.len()) { return Err(Refusal::Encoding); }
    let source_id = std::str::from_utf8(&bytes[13..13+id_len]).map_err(|_| Refusal::Encoding)?;
    if source_id.trim().is_empty() || source_id != expected_id { return Err(Refusal::SourceId); }
    Ok(SmallBrepCarrier { source_id, unit, frame, pack: &bytes[13+id_len..] })
}

/// 📦️ A capped streaming carrier whose buffer is funded before it grows.
#[derive(semio_framework_value::RetireOwned)]
pub struct SmallGlbCarrier { cursor: GlbCursor, bytes: Vec<u8>, mesh_identity: usize, revision: u64, unit_tag: u8, frame_tag: u8, reserved: bool, complete: bool, cancelled: bool }

impl SmallGlbCarrier {
    /// 🌱️ Captures mesh dimensions without reading or copying mesh elements.
    pub fn new(source: &PlanarGlbSource<'_>, revision: u64) -> Result<Self, ValueError> {
        let cursor = GlbCursor::new(source).map_err(|error| ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, error))?;
        Ok(Self { cursor, bytes: Vec::new(), mesh_identity: source.mesh as *const PlanarMesh as usize, revision, unit_tag: match source.unit { Unit::Metre => 1, Unit::Millimetre => 2 }, frame_tag: match source.frame { Frame::YUp => 1, Frame::ZUp => 2 }, reserved: false, complete: false, cancelled: false })
    }
    /// 📏️ Quotes the next allocation or streaming turn.
    pub fn demand(&self) -> RetirementDemand {
        if self.complete || self.cancelled { return RetirementDemand::default(); }
        if !self.reserved { return RetirementDemand { capacity_bytes: SMALL_GLB_BYTES, depth: 1, ..Default::default() }; }
        RetirementDemand { copy_bytes: self.cursor.next_copy_demand().saturating_add(1 + std::mem::size_of::<usize>()), depth: 1, ..Default::default() }
    }
    /// ⏱️ Reserves once or writes at most one GLB byte under the current grant and fuel.
    pub fn step(&mut self, source: &PlanarGlbSource<'_>, revision: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let unit_tag = match source.unit { Unit::Metre => 1, Unit::Millimetre => 2 };
        let frame_tag = match source.frame { Frame::YUp => 1, Frame::ZUp => 2 };
        if self.mesh_identity != source.mesh as *const PlanarMesh as usize || self.revision != revision || self.unit_tag != unit_tag || self.frame_tag != frame_tag { return Err(ValueError::invariant("GLB source identity changed")); }
        let grant = effect.grant();
        if self.complete || self.cancelled || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, self.demand()) { return Ok(Default::default()); }
        if !self.reserved {
            if !effect.performed(1)? { return Ok(Default::default()); }
            self.bytes.try_reserve_exact(SMALL_GLB_BYTES).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "GLB carrier allocation failed"))?;
            self.reserved = true;
            let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: self.bytes.capacity(), ..Default::default() };
            if !receipt.fits(grant) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "GLB carrier allocation exceeded grant").with_retained_progress(receipt)); }
            return Ok(receipt);
        }
        let work = self.cursor.next_work_demand(source);
        if effect.remaining_work_units()? < work { return Ok(Default::default()); }
        let mut byte = [0u8; 1];
        let turn = match self.cursor.advance(source, &mut [], &mut byte, 1, grant.maximum_copy_bytes.saturating_sub(1 + std::mem::size_of::<usize>()), grant.maximum_depth, work) {
            Ok(turn) => turn,
            Err(error) => { if !effect.performed(error.work)? { return Err(ValueError::invariant("GLB failure work quote was not admitted")); } return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, error.reason)); }
        };
        if !effect.performed(turn.work)? { return Err(ValueError::invariant("GLB work quote was not admitted")); }
        if self.cursor.total_bytes().is_some_and(|size| size > SMALL_GLB_BYTES) || (turn.written != 0 && self.bytes.len() == SMALL_GLB_BYTES) {
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied_bytes, ..Default::default() };
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "GLB carrier is too large").with_retained_progress(receipt));
        }
        if turn.written != 0 { self.bytes.push(byte[0]); }
        self.complete = turn.complete;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied_bytes + usize::from(turn.written != 0) * (1 + std::mem::size_of::<usize>()), ..Default::default() })
    }
    /// 🛑️ Cancels without handing off a partial result.
    pub fn cancel(&mut self) { self.cancelled = true; }
    /// 📤️ Transfers a complete GLB only.
    pub fn take_complete(&mut self) -> Option<Vec<u8>> { (self.complete && !self.cancelled).then(|| std::mem::take(&mut self.bytes)) }
}
`;
function unique(text, from, to) { if (text.split(from).length !== 2) throw new Error(`expected one anchor: ${from}`); return text.replace(from, to); }
const parent = readFileSync(join(root, parentPath), "utf8");
const nextParent = unique(parent, '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]', '#[path = "💰️planar/🦀️.rs"]\npub mod funded_planar;\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]');
const manifest = readFileSync(join(root, manifestPath), "utf8");
let nextManifest = unique(manifest, 'brep = ["dep:semio-os-channel"', 'brep = ["dep:semio-framework-mesh-engine", "dep:semio-os-channel"');
nextManifest = unique(nextManifest, '[dependencies]\n', '[dependencies]\nsemio-framework-mesh-engine = { path = "../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust", optional = true }\n');
const oldTests = readFileSync(join(root, testPath), "utf8");
const tests = `
fn retire_planar_test_owner<T: semio_framework_value::RetireOwned>(mut owner: semio_framework_value::retirement::controlled::ControlledRetirement<T>) {
    use semio_framework_value::{AuthoringWallet, retained_clone::RetainedCloneGrant};
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 1024 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let body = owner.next_demand(0).unwrap().copy_bytes;
        let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| owner.step(body, effect)).unwrap().unwrap();
        let receipt = turn.result.unwrap(); assert!(receipt.progress().fits(grant)); wallet.post(receipt.progress()).unwrap();
    }
    panic!("retirement stalled");
}

#[test]
fn funded_planar_profile_preserves_winding_and_frame() {
    use super::funded_planar::{FundedPlanar, PlanarGlbSource, GlbCursor, GlbSource, SmallGlbCarrier, SMALL_GLB_BYTES};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let (fixture, solid) = planar_solid_fixture("vertices");
    let solid_expected: Vec<[f64;3]> = serde_json::from_value(fixture["expected"]["previewVerticesMetresYUp"].clone()).unwrap();
    for (snapshot, expected) in [(triangle(), vec![[0.0,0.0,0.0],[0.002,0.0,0.0],[0.0,0.0,-0.001]]), (solid, solid_expected)] {
        let source = admit("fixture", "mm", "right-handed-z-up", snapshot).unwrap();
        let mut cancelled = FundedPlanar::start(&source).unwrap();
        cancelled.cancel();
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        assert_eq!(cancelled.step(denied).unwrap(), (None, Default::default()));
        retire_planar_test_owner(cancelled.detach_retirement());
        let mut job = FundedPlanar::start(&source).unwrap();
        let mut total_capacity = 0usize;
        let mut output = None;
        for _ in 0..100_000 {
            let d = job.demand().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
            assert_eq!(job.step(denied).unwrap(), (None, Default::default()));
            let (mesh, receipt) = job.step(grant).unwrap();
            assert!(receipt.fits(grant));
            total_capacity += receipt.retained_capacity_bytes;
            if mesh.is_some() { output = mesh; break; }
        }
        let mesh = output.expect("funded planar mesh");
        assert!(total_capacity < 1_000_000);
        let glb = PlanarGlbSource { mesh: &mesh, unit: source.unit(), frame: source.frame() };
        assert!(glb.valid_layout());
        for target in expected { assert!((0..glb.vertices()).any(|i| glb.position(i).0.unwrap().iter().zip(target).all(|(a,b)| (f64::from(*a)-b).abs() < 1e-8))); }
        for index in (0..glb.indices()).step_by(3) {
            let [a,b,c] = [index,index+1,index+2].map(|i| glb.position(glb.index(i).0.unwrap() as usize).0.unwrap());
            let normal = glb.normal(glb.index(index).0.unwrap() as usize).0.unwrap();
            let u = [b[0]-a[0],b[1]-a[1],b[2]-a[2]]; let v = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
            let cross = [u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
            assert!(cross.iter().zip(normal).map(|(x,y)| x*y).sum::<f32>() > 0.0);
        }
        let expected_vertices = glb.vertices(); let expected_indices = glb.indices();
        let mut cursor = GlbCursor::new(&glb).unwrap(); let mut bytes = Vec::new();
        for _ in 0..1_000_000 {
            let mut chunk = [0u8; 1];
            let turn = cursor.advance(&glb, &mut [], &mut chunk, 1, 8192, 1, 8192).unwrap();
            if turn.written != 0 { bytes.push(chunk[0]); }
            if turn.complete { break; }
        }
        assert_eq!(cursor.total_bytes(), Some(bytes.len())); assert!(bytes.len() < 1_000_000);
        let document = gltf::Gltf::from_slice(&bytes).unwrap();
        let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(|buffer| match buffer.source() { gltf::buffer::Source::Bin => document.blob.as_deref(), gltf::buffer::Source::Uri(_) => None });
        assert_eq!(reader.read_positions().unwrap().count(), expected_vertices);
        assert_eq!(reader.read_indices().unwrap().into_u32().count(), expected_indices);
        let mut cancelled_output = SmallGlbCarrier::new(&glb, 1).unwrap();
        cancelled_output.cancel(); assert!(cancelled_output.take_complete().is_none());
        retire_planar_test_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(cancelled_output).unwrap_or_else(|_| panic!("cancelled carrier")));
        let mut carrier = SmallGlbCarrier::new(&glb, 1).unwrap();
        let maximum = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: SMALL_GLB_BYTES, maximum_release_bytes: SMALL_GLB_BYTES, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(maximum, 10_000_000);
        let mut streamed = None;
        for _ in 0..1_000_000 {
            let d = carrier.demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let (turn, _) = wallet.run_settled(grant, 8192, |effect| { let result = carrier.step(&glb, 1, effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() }) }).unwrap().expect("funded GLB turn");
            let receipt = turn.result.unwrap(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
            if let Some(output) = carrier.take_complete() { streamed = Some(output); break; }
        }
        assert_eq!(streamed.as_deref(), Some(bytes.as_slice()));
        retire_planar_test_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(carrier).unwrap_or_else(|_| panic!("carrier")));
        retire_planar_test_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(streamed.unwrap()).unwrap_or_else(|_| panic!("streamed bytes")));
        let owner = job.detach_retirement();
        retire_planar_test_owner(owner);
        retire_planar_test_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(mesh).unwrap_or_else(|_| panic!("mesh owner")));
    }
}

#[test]
fn small_brep_carrier_preflights_native_fixture_and_rejects_mismatch() {
    use super::funded_planar::{preflight_carrier, SMALL_PACK_BYTES};
    let source = admit("triangle-source", "mm", "right-handed-z-up", triangle()).unwrap();
    let binary = source_to_binary(&source).unwrap();
    let carrier = preflight_carrier(&binary.schema, &binary.bytes, "triangle-source").unwrap();
    assert_eq!((carrier.source_id, carrier.unit, carrier.frame), ("triangle-source", Unit::Millimetre, Frame::ZUp));
    assert!(!carrier.pack.is_empty() && carrier.pack.len() <= SMALL_PACK_BYTES);
    assert!(matches!(preflight_carrier(&binary.schema, &binary.bytes, "different"), Err(Refusal::SourceId)));
    assert!(matches!(preflight_carrier(&binary.schema, &binary.bytes[..binary.bytes.len()-1], "triangle-source"), Err(Refusal::Encoding)));
}
`;
const patch = createPatch(parentPath, parent, nextParent, "live", "proposed") + createPatch(manifestPath, manifest, nextManifest, "live", "proposed") + createPatch(testPath, oldTests, oldTests + tests, "live", "proposed") + createTwoFilesPatch("/dev/null", modulePath, "", source, "live", "proposed");
const out = join(ticket, "🗑️generated", "brep-planar.patch"); mkdirSync(dirname(out), { recursive: true }); writeFileSync(out, patch); console.log(`staged ${out}`);
