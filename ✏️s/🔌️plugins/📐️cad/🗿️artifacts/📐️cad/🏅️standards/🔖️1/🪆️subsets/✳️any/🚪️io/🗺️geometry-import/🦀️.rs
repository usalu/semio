//! 📥️ Native mesh and fixture projection into owned CAD geometry.

#[path = "🏠️house/🦀️.rs"]
pub mod house;

#[path = "🌍️world-scene/🦀️.rs"]
pub mod world_scene;

#[path = "🗄️pane-cache/🦀️.rs"]
mod pane_cache;
pub use pane_cache::{cad_composed_pane_count, cad_pane_revision_key, cad_tessellated_brep_count, cad_unreadable_child, CadChildRead, CadPaneFault};

use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CAD_DRAWINGS_SLOT, snapshot::CadPaneId, snapshot::CadWorkingScene, snapshot::cad_empty_pane_child, snapshot::cad_pane_model, snapshot::cad_pane_model_slot, snapshot::cad_scene_pane_geometry, snapshot::cad_scene_pane_objects};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;
use semio_s_artifact_cad_cad_model::geometry::*;
use semio_plugin::{ArtifactSerializer, MeshData};
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_stdio_obj::standards::v3_0::engine::encode_obj;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::obj::v3_0::any::SemioMeshToObj;
fn mesh_to_obj_text(mesh: &MeshData) -> Option<String> {
    let semio_mesh = semio_mesh_snapshot_from_mesh_data(mesh)?;
    let obj_snapshot = ::semio_framework_async::poll::resolve_ready(SemioMeshToObj::serialize(&semio_mesh)).ok()?;
    Some(encode_obj(&obj_snapshot))
}
pub fn cad_object_from_mesh(kernel: &mut Brep, id: impl Into<String>, label: impl Into<String>, typology: impl Into<String>, mesh: &MeshData) -> CadObject {
    let extent = mesh_extent(mesh);
    let solid_handle = mesh_to_obj_text(mesh).and_then(|text| kernel.import_obj(&text, semio_framework_3d_brep_engine::AUTOMATIC_WELD).ok()).map(|handle| handle.0);
    let primitives = solid_handle.clone().map(|primitive_id| vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id, kind: "solid".into() }]).unwrap_or_default();
    CadObject { id: id.into(), label: CadObjectName::literal(label), typology: typology.into(), visible: true, locked: false, origin: [0.0, 0.0, 0.0], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent, solid_handle, primitives, styling: Default::default() }
}

use semio_s_artifact_cad_cad_inferences::cad_brep_kernel;
use std::sync::{Arc,OnceLock};
    const FOREST_LEFT_MODEL_JSON: &str = semio_s_artifact_cad_cad_play_model_document::CAD_PLAY_MODEL_JSON;
    const CAD_MODEL_INDEX_STRUCTURE_CLASSIC: usize = 3;
    const CAD_MODEL_INDEX_ENERGY: usize = 2;
    const CAD_MODEL_INDEX_BUILDING: usize = 1;
    const CAD_MODEL_INDEX_SHAPE: usize = 0;
    pub(crate) fn cad_document_pane_bundle(source_json: &str, model_index: usize) -> (Vec<CadObject>, CadGeometry) {
        let Ok(root) = semio_framework_pack_json::parse(source_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else {
            return (Vec::new(), CadGeometry::default());
        };
        let geometry_value = root.pointer(&format!("/models/{model_index}/model/geometry")).map(semio_framework_pack_json::to_dsl_value);
        let geometry = parse_geometry(geometry_value.as_ref());
        let Some(objects_value) = root.pointer(&format!("/models/{model_index}/model/objects")).and_then(|value| value.as_array()) else {
            return (Vec::new(), geometry);
        };
        let objects_value: Vec<semio_framework_value::DslValue> = objects_value.iter().map(semio_framework_pack_json::to_dsl_value).collect();
        let mut kernel = cad_brep_kernel();
        let objects = objects_from_host_snapshot_model(&mut kernel, &objects_value, &geometry);
        (objects, geometry)
    }
    pub fn forest_pane_bundle(pane: CadPaneId) -> (Vec<CadObject>, CadGeometry) {
        let model_index = match pane {
            CadPaneId::Shape => CAD_MODEL_INDEX_SHAPE,
            CadPaneId::Building => CAD_MODEL_INDEX_BUILDING,
            CadPaneId::Energy => CAD_MODEL_INDEX_ENERGY,
            CadPaneId::StructureClassic => CAD_MODEL_INDEX_STRUCTURE_CLASSIC,
        };
        cad_document_pane_bundle(FOREST_LEFT_MODEL_JSON, model_index)
    }
    pub(crate) fn forest_pane_scene(pane: CadPaneId) -> Arc<CadWorkingScene> {
        static FOREST_PANE_SCENES: OnceLock<[Arc<CadWorkingScene>; 4]> = OnceLock::new();
        FOREST_PANE_SCENES
            .get_or_init(|| {
                CadPaneId::all().map(|pane| {
                    let (objects, geometry) = forest_pane_bundle(pane);
                    let geometry = Some(geometry);
                    Arc::new(match pane {
                        CadPaneId::Shape => CadWorkingScene { objects, geometry, ..Default::default() },
                        CadPaneId::Building => CadWorkingScene { building_objects: objects, building_geometry: geometry, ..Default::default() },
                        CadPaneId::Energy => CadWorkingScene { energy_objects: objects, energy_geometry: geometry, ..Default::default() },
                        CadPaneId::StructureClassic => CadWorkingScene { structure_classic_objects: objects, structure_classic_geometry: geometry, ..Default::default() },
                    })
                })
            })[pane.index()]
        .clone()
    }


const CONCRETE_FOREST_LEFT_SHAPE_MODEL_JSON: &str = semio_s_artifact_cad_cad_play_model_document::CAD_PLAY_MODEL_JSON;

/// 🌲️ Face loops for the shape-pane solid in the Hexagonal Cut Concrete Forest Left play fixture.
pub fn concrete_forest_left_shape_solid_face_loops() -> Result<semio_framework_3d_brep_engine::SolidFaceLoops, String> {
    use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
    let root = semio_framework_pack_json::parse(CONCRETE_FOREST_LEFT_SHAPE_MODEL_JSON, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    let geometry_value = root.pointer("/models/0/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let objects_value = root
        .pointer("/models/0/model/objects")
        .and_then(|value| value.as_array())
        .map(|entries| entries.iter().map(semio_framework_pack_json::to_dsl_value).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut kernel = Brep::new();
    let imported = objects_from_host_snapshot_model(&mut kernel, &objects_value, &geometry);
    let handle = GeometryHandle(imported.first().and_then(|object| object.solid_handle.clone()).ok_or_else(|| "concrete forest shape object has no solid handle".to_string())?);
    kernel.solid_face_loops_sync(&handle).map_err(|error: BrepError| error.to_string())
}

//#region 🔖️Domain
//#region 🔖️WorkingScene
/// 📚️ The immutable catalogue of every pane genesis scene the plugin ships, keyed by the pane child's stable `child_id`
/// ([`cad_named_pane_child`]): the bundled examples' panes and the four empty panes ([`cad_empty_pane_child`]). A hit is
/// the scene the document was born with: its objects are the child's genesis content and its raw geometry is what
/// `SemioModelSnapshot` has no field for. This resolves shipped assets; it never shares one live document's state with
/// another.
static CAD_PANE_CATALOGUE: std::sync::OnceLock<Vec<(String, std::sync::Arc<CadWorkingScene>)>> = std::sync::OnceLock::new();

pub fn cad_bundled_pane_scene(child_id: &str) -> Option<std::sync::Arc<CadWorkingScene>> {
    CAD_PANE_CATALOGUE
        .get_or_init(|| {
            let forest = semio_s_artifact_cad_cad_inferences::forest_play_scene();
            let empty = std::sync::Arc::new(CadWorkingScene::default());
            let bundled = CadPaneId::all().into_iter().filter_map(|pane| Some((cad_pane_model(&forest, pane)?.child_id.clone(), crate::forest_pane_scene(pane))));
            let house = CadPaneId::all().into_iter().map(|pane| (semio_s_artifact_cad_cad_model::snapshot::cad_named_pane_child(house::CAD_HOUSE_DOCUMENT_ID, pane).child_id, house::house_pane_scene(pane)));
            bundled.chain(house).chain(CadPaneId::all().into_iter().map(|pane| (cad_empty_pane_child(pane).child_id, empty.clone()))).collect()
        })
        .iter()
        .find(|(id, _)| id == child_id)
        .map(|(_, scene)| scene.clone())
}
/// 🧊️ The topology every bundled pane scene is born with, keyed by the stable id of the pane's topology child ([`semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id`]): the scene's raw geometry as the initial content of its brep child, so shipped examples are topology-backed like every pane the user builds.
static CAD_TOPOLOGY_CATALOGUE: std::sync::OnceLock<Vec<(String, std::sync::Arc<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>)>> = std::sync::OnceLock::new();

/// 🧊️ The bundled topology the topology child `child_id` is born with, when it names one.
pub fn cad_bundled_pane_topology(child_id: &str) -> Option<std::sync::Arc<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>> {
    CAD_TOPOLOGY_CATALOGUE
        .get_or_init(|| {
            let forest = semio_s_artifact_cad_cad_inferences::forest_play_scene();
            CadPaneId::all()
                .into_iter()
                .filter_map(|pane| {
                    let model_child = cad_pane_model(&forest, pane)?.child_id.clone();
                    let scene = cad_bundled_pane_scene(&model_child)?;
                    let geometry = cad_scene_pane_geometry(&scene, pane)?;
                    Some((semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id(&model_child), std::sync::Arc::new(semio_s_artifact_cad_cad_transformation::brep_bridge::brep_of_geometry(geometry))))
                })
                .collect()
        })
        .iter()
        .find(|(id, _)| id == child_id)
        .map(|(_, brep)| brep.clone())
}
/// 🌱️ `ArtifactEditor`/`ArtifactViewer::genesis_child_pack`: the pack an owned child the snapshot declares is born with
/// when no store carries it (design §20.15, §22.36). A pane model child whose stable id names a catalogue scene
/// ([`cad_bundled_pane_scene`]) is born with that scene's objects; every other declared child — the one a
/// `create-*-model` or `create-drawing` leaf hands out — is born EMPTY, because a handle is two strings: content reaches
/// a child only as an archive member or as child-lane leaves, never through its name. So a parent decoded from pack or
/// text with no archive members (the React shell's `loadDocumentPair` sends `members: []`) composes every declared
/// child, and a fresh instance plus a creation leaf is a loadable document. A child the snapshot does not declare has
/// no genesis.
pub fn cad_genesis_child_pack(snapshot: &CadSnapshot, slot: &str, child_id: &str) -> Option<Vec<u8>> {
    use pack::snapshot::ArtifactPack;
    if slot == "breps" {
        return snapshot.breps.iter().any(|child| child.child_id == child_id).then(|| match cad_bundled_pane_topology(child_id) {
            Some(topology) => <semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot as ArtifactPack>::encode_pack(&topology),
            None => <semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot as ArtifactPack>::encode_pack(&Default::default()),
        });
    }
    if slot == CAD_DRAWINGS_SLOT {
        return snapshot.drawings.iter().any(|child| child.child_id == child_id).then(|| <SemioDrawingSnapshot as ArtifactPack>::encode_pack(&SemioDrawingSnapshot::default()));
    }
    cad_genesis_model(snapshot, slot, child_id).map(|model| model.encode_pack())
}
/// 🌱️ Derives the declared pane's typed original before canonical Pack encoding.
pub fn cad_genesis_model(snapshot: &CadSnapshot, slot: &str, child_id: &str) -> Option<SemioModelSnapshot> {
    let pane = CadPaneId::all().into_iter().find(|pane| cad_pane_model_slot(*pane) == slot)?;
    cad_pane_model(snapshot, pane).filter(|child| child.child_id == child_id)?;
    let genesis = cad_bundled_pane_scene(child_id);
    let objects = genesis.as_deref().map_or(&[][..], |scene| cad_scene_pane_objects(scene, pane));
    Some(semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects(objects))
}
/// 🧷️ A validated, already warmed CAD Model projection source.
#[derive(semio_framework_value::RetireOwned)]
pub struct CadModelGenesisSource { catalogue_index: usize, pane_index: usize }
impl CadModelGenesisSource {
    fn objects(&self) -> &'static [CadObject] { CAD_PANE_CATALOGUE.get().and_then(|entries| entries.get(self.catalogue_index)).map_or(&[], |(_, scene)| cad_scene_pane_objects(scene, CadPaneId::all()[self.pane_index])) }
    /// 🔢️ Reports the number of source objects.
    pub fn len(&self) -> usize { self.objects().len() }
    /// 🈳️ Reports whether the source has no objects.
    pub fn is_empty(&self) -> bool { self.objects().is_empty() }
}
/// 🔎️ Borrows the already warmed catalogue without triggering scene initialization.
pub fn cad_warmed_model_genesis_objects(snapshot: &CadSnapshot, slot: &str, child_id: &str) -> Option<CadModelGenesisSource> {
    let pane = CadPaneId::all().into_iter().find(|pane| cad_pane_model_slot(*pane) == slot)?;
    let child = cad_pane_model(snapshot, pane).filter(|child| child.child_id == child_id)?;
    let dialect = &child.target.dialect;
    if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "model" { return None; }
    let catalogue = CAD_PANE_CATALOGUE.get()?;
    Some(CadModelGenesisSource { catalogue_index: catalogue.iter().position(|(id, _)| id == child_id).unwrap_or(usize::MAX), pane_index: pane.index() })
}

/// 🌱️ Retains partial Model assembly while one object is funded at a time.
#[derive(semio_framework_value::RetireOwned)]
pub struct CadModelGenesisAssembly { model: Option<SemioModelSnapshot>, source_address: usize, source_len: usize, next: usize, transferred: bool }
impl CadModelGenesisAssembly {
    /// 📌️ Captures the already warmed immutable object slice without allocating.
    pub fn new(source: &CadModelGenesisSource) -> Self { Self { model: None, source_address: source.objects().as_ptr() as usize, source_len: source.objects().len(), next: 0, transferred: false } }
    /// 📏️ Quotes the next schema/vector allocation or exact single-element allocation.
    pub fn next_demand(&self, source: &CadModelGenesisSource) -> Option<semio_framework_value::RetirementDemand> {
        let objects = source.objects();
        use semio_s_artifact_stdio_semio_model::schema::snapshot::{SemioModelElement, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};
        if self.transferred || self.source_address != objects.as_ptr() as usize || self.source_len != objects.len() { return None; }
        let (capacity, copy) = if self.model.is_none() {
            (objects.len().checked_mul(std::mem::size_of::<SemioModelElement>())?.checked_add(STDIO_SEMIOMODEL_DOCUMENT_SCHEMA.len())?, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA.len().checked_add(std::mem::size_of::<SemioModelSnapshot>())?)
        } else if self.next < self.source_len {
            let capacity = model_element_allocation_bytes(&objects[self.next])?;
            (capacity, capacity.checked_add(std::mem::size_of::<SemioModelElement>())?)
        } else { return self.ready().then_some(Default::default()); };
        Some(semio_framework_value::RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, depth: 1, ..Default::default() })
    }
    /// 🧱️ Builds only the next quoted unit and reports its retained bytes.
    pub fn step(&mut self, source: &CadModelGenesisSource, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_s_artifact_stdio_semio_model::schema::snapshot::STDIO_SEMIOMODEL_DOCUMENT_SCHEMA;
        let objects = source.objects();
        let demand = self.next_demand(source).ok_or_else(|| semio_framework_value::ValueError::invariant("CAD Model genesis changed its warmed source or exceeded its allocation quote"))?;
        if self.model.is_some() && self.next == self.source_len { return Ok(Default::default()); }
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(u64::try_from(demand.copy_bytes.max(1)).unwrap_or(u64::MAX))? { return Ok(Default::default()); }
        if self.model.is_none() {
            self.model = Some(SemioModelSnapshot { schema: STDIO_SEMIOMODEL_DOCUMENT_SCHEMA.into(), spatial: Vec::new(), elements: Vec::with_capacity(objects.len()), relations: Vec::new() });
        } else {
            self.model.as_mut().unwrap().elements.push(model_element_from_cad_object(&objects[self.next])); self.next += 1;
        }
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })
    }
    /// ✅️ Reports whether all exact objects have been assembled.
    pub fn ready(&self) -> bool { self.next == self.source_len && self.model.as_ref().is_some_and(semio_framework_value::retirement::RetireOwned::retirement_ready) }
    /// 📏️ Quotes the final Model handoff.
    pub fn take_demand(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<SemioModelSnapshot>>(), depth: 1, ..Default::default() } }
    /// 🫴️ Transfers the completed Model after the original caller funds its handoff.
    pub fn take_model(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(SemioModelSnapshot, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        let demand = self.take_demand();
        if !self.ready() || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        self.transferred = true;
        Ok(Some((self.model.take().unwrap(), semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
    /// 🧳️ Wraps the same funded transfer for the CAD exporter.
    pub fn take(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(CadPreparedModelGenesis, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Ok(self.take_model(effect)?.map(|(model, progress)| (CadPreparedModelGenesis { model: Some(model) }, progress)))
    }
}
/// 🧩️ The source-sealed CAD producer retained by the local member stage.
#[derive(semio_framework_value::RetireOwned)]
pub struct CadLocalModelGenesisProducer { source: CadModelGenesisSource, assembly: CadModelGenesisAssembly }
impl CadLocalModelGenesisProducer {
    /// 🎟️ Creates a nonallocating producer from a validated warmed source.
    pub fn new(source: CadModelGenesisSource) -> Self { let assembly = CadModelGenesisAssembly::new(&source); Self { source, assembly } }
}
impl semio_plugin::plugin_app_close_prelude::store::os_store::member_open::LocalMemberGenesisProducer<SemioModelSnapshot> for CadLocalModelGenesisProducer {
    fn next_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.assembly.next_demand(&self.source).ok_or_else(|| semio_framework_value::ValueError::invariant("CAD Model genesis source changed or exceeded its allocation quote")) }
    fn advance(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { self.assembly.step(&self.source, effect) }
    fn ready(&self) -> bool { self.assembly.ready() }
    fn take_demand(&self) -> semio_framework_value::RetirementDemand { self.assembly.take_demand() }
    fn take(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(SemioModelSnapshot, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> { self.assembly.take_model(effect) }
}
/// 📏️ Quotes the stage that retains the exact prepared CAD Model source and member request.
pub fn local_model_genesis_birth_demands<O>() -> semio_framework_value::RetirementDemand
where O: semio_plugin::plugin_app_close_prelude::store::os_store::member_open::MemberOpenOperation + Send + 'static {
    semio_plugin::plugin_app_close_prelude::store::os_store::member_open::RetainedLocalMemberGenesis::<SemioModelSnapshot, O, CadLocalModelGenesisProducer>::prepared_birth_demands()
}
/// 🚀️ Launches the exact declared, already warmed CAD Model as a retained local member.
pub fn launch_local_model_genesis<O>(parent: &CadSnapshot, parent_id: &str, request: &mut Option<semio_plugin::plugin_app_close_prelude::store::os_store::member_open::MemberOpenRequest>, cx: &mut semio_plugin::__job::StepContext<'_>, output: &mut Option<Box<dyn semio_plugin::plugin_app_close_prelude::store::os_store::member_open::LocalMemberGenesisStage<O>>>, schema: &'static str, start: semio_plugin::plugin_app_close_prelude::store::os_store::member_open::StartLocalMember<SemioModelSnapshot, O>, start_demand: semio_plugin::plugin_app_close_prelude::store::os_store::member_open::StartLocalMemberDemand<SemioModelSnapshot>) -> Result<semio_plugin::plugin_app_close_prelude::store::os_store::member_open::LocalMemberGenesisLaunch, semio_plugin::__job::OriginalTurnFailure>
where O: semio_plugin::plugin_app_close_prelude::store::os_store::member_open::MemberOpenOperation + Send + 'static {
    use semio_plugin::plugin_app_close_prelude::store::os_store::member_open::{LocalMemberGenesisLaunch, RetainedLocalMemberGenesis};
    let invalid = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "CAD local Model genesis differs from its declared parent or member");
    let member = request.as_ref().ok_or_else(invalid)?;
    let dialect = &member.expected().dialect;
    if dialect.artifact_kind != "s.stdio.semio" || dialect.subset != "model" { return Ok(LocalMemberGenesisLaunch::Unavailable); }
    if dialect.standard != "v1" { return Err(invalid().into()); }
    let owner = member.owner().ok_or_else(invalid)?;
    if owner.parent.artifact_id != parent_id || owner.parent.dialect.artifact_kind != "s.cad.cad" || owner.parent.dialect.standard != "1" || owner.parent.dialect.subset != "*" { return Err(invalid().into()); }
    let pane = CadPaneId::all().into_iter().find(|pane| cad_pane_model_slot(*pane) == owner.slot).ok_or_else(invalid)?;
    let child = cad_pane_model(parent, pane).filter(|child| child.child_id == owner.child_id && child.target == *member.expected()).ok_or_else(invalid)?;
    let source = cad_warmed_model_genesis_objects(parent, &owner.slot, &child.child_id).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "CAD local Model genesis catalogue is not warmed"))?;
    let epoch = member.generation().0;
    let maximum_pack_bytes = member.retained_input_bytes();
    let mut producer = Some(CadLocalModelGenesisProducer::new(source));
    let admitted = RetainedLocalMemberGenesis::<SemioModelSnapshot, O, CadLocalModelGenesisProducer>::admit_prepared(&mut producer, request, schema, epoch, maximum_pack_bytes, start, start_demand, cx, output)?;
    Ok(if admitted { LocalMemberGenesisLaunch::Admitted } else { LocalMemberGenesisLaunch::Pending })
}
/// 🌱️ A prepared CAD Model is retained until its canonical exporter transfers or retires it.
#[derive(semio_framework_value::RetireOwned)]
pub struct CadPreparedModelGenesis { model: Option<SemioModelSnapshot> }
impl CadPreparedModelGenesis {
    /// 👁️ Borrows the retained original Model for inspection.
    pub fn snapshot(&self) -> Option<&SemioModelSnapshot> { self.model.as_ref() }
    /// 🧱️ Prepares the declared Model using the existing synchronous geometry projection.
    pub fn prepare(snapshot: &CadSnapshot, slot: &str, child_id: &str) -> Option<Self> {
        let pane = CadPaneId::all().into_iter().find(|pane| cad_pane_model_slot(*pane) == slot)?;
        let child = cad_pane_model(snapshot, pane).filter(|child| child.child_id == child_id)?;
        let dialect = &child.target.dialect;
        if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "model" { return None; }
        Some(Self { model: Some(cad_genesis_model(snapshot, slot, child_id)?) })
    }

    /// 📏️ Quotes the bounded exporter admission; the caller must keep this owner at a stable address.
    pub fn admission_demands() -> semio_framework_value::RetirementDemand {
        semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalSnapshotPackExport::capture_demands()
    }

    /// 🎟️ Admits the exporter without moving the prepared Model on an underfunded turn.
    pub fn admit(&self, epoch: u64, maximum_pack_bytes: usize, cx: &mut semio_plugin::__job::StepContext<'_>, output: &mut Option<Box<semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalSnapshotPackExport>>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        use semio_plugin::plugin_app_close_prelude::store::os_store::serialization::ArtifactStoreSnapshot;
        let view = self.model.as_ref().and_then(ArtifactStoreSnapshot::native_pack_source).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "prepared CAD Model genesis is absent"))?;
        semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalSnapshotPackExport::admit(view, epoch, maximum_pack_bytes, cx, output)
    }

    /// ✍️ Advances canonical Pack encoding against the same prepared Model owner.
    pub fn advance(&self, export: &mut semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalSnapshotPackExport, epoch: u64, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        use semio_plugin::plugin_app_close_prelude::store::os_store::serialization::ArtifactStoreSnapshot;
        let view = self.model.as_ref().and_then(ArtifactStoreSnapshot::native_pack_source).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "prepared CAD Model genesis is absent"))?;
        export.advance(view, epoch, cx)
    }

    /// 🫴️ Moves the original Model only when its encoded genesis transfer is funded.
    pub fn take_encoded(&mut self, export: &mut semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalSnapshotPackExport, epoch: u64, output: &mut Option<semio_plugin::plugin_app_close_prelude::store::os_store::serialization::OriginalEncodedArtifactGenesis<SemioModelSnapshot>>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        export.take_encoded_genesis(&mut self.model, epoch, output, cx)
    }
}
/// 🪆️ One pane as every reader sees it: its objects read out of the pane's composed `s.stdio.semio@v1/model` child, over
/// the immutable genesis scene its stable child id names ([`cad_bundled_pane_scene`]) — the raw geometry the model has no
/// field for, and the `Arc` whose identity keys the pane's tessellation cache.
#[derive(Clone, Debug, Default)]
pub struct CadComposedPane {
    pub objects: Vec<semio_s_artifact_cad_cad_model::geometry::CadObject>,
    pub(crate) owned_geometry: Option<semio_s_artifact_cad_cad_model::geometry::CadGeometry>,
    pub genesis: Option<std::sync::Arc<CadWorkingScene>>,
    /// 🚨️ The live child this pane could not read; such a pane shows nothing and refuses commits.
    pub fault: Option<CadPaneFault>,
    brep_revisions: std::collections::HashMap<String, [u8; 32]>,
    geometry_stamp: u64,
}
fn pane_geometry(original: Option<&semio_s_artifact_cad_cad_model::geometry::CadGeometry>, topology: Option<&semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>) -> semio_s_artifact_cad_cad_model::geometry::CadGeometry {
    match (original, topology) {
        (Some(original), Some(content)) => { let mut geometry = original.clone(); semio_s_artifact_cad_cad_transformation::brep_bridge::overlay_brep_on_geometry(&mut geometry, content); geometry },
        (Some(original), None) => original.clone(),
        (None, Some(content)) => semio_s_artifact_cad_cad_transformation::brep_bridge::cad_geometry_of_brep(content),
        (None, None) => Default::default(),
    }
}
#[cfg(test)]
mod spatial_topology_tests {
    use super::*;
    use semio_framework_value::FromValue;

    #[test]
    fn nonbundled_topology_builds_geometry_and_bundled_topology_keeps_anchors() {
        let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = value.get("breps").unwrap().as_array().unwrap()[0].get("snapshot").unwrap().clone();
        let topology = semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot::from_value(snapshot).unwrap();
        let geometry = pane_geometry(None, Some(&topology));
        assert_eq!(geometry.vertices[0].id, "vertex-a");
        assert_eq!(geometry.vertices[0].position, [1.0, 2.0, 3.0]);
        let mut bundled = geometry.clone(); bundled.anchors.push(semio_framework_value::DslValue::String("keep".into()));
        assert_eq!(pane_geometry(Some(&bundled), Some(&topology)).anchors, bundled.anchors);
    }
}
impl CadComposedPane {
    /// 🧲️ Composes one pane from its live child, falling back to its bundled genesis only for a child that is absent.
    pub fn compose(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId) -> Self {
        Self::compose_live(snapshot, children, pane, None)
    }

    /// 🧩️ [`Self::compose`] over any reader of the pane's model child and the brep children, so a conversion reading a document
    /// archive sees the same pane as the viewport.
    pub fn compose_from<M, B>(snapshot: &CadSnapshot, pane: CadPaneId, model: impl FnOnce(&str) -> Option<M>, topology: impl Fn(&str) -> Option<B>) -> Self
    where
        M: std::ops::Deref<Target = SemioModelSnapshot>,
        B: std::ops::Deref<Target = semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>,
    {
        Self::compose_read(snapshot, pane, |child_id| model(child_id).map_or(CadChildRead::Absent, CadChildRead::Content), |child_id| topology(child_id).map_or(CadChildRead::Absent, CadChildRead::Content), |_| None, None)
    }

    /// 🧮️ [`Self::compose_from`] that tells an absent child from an unreadable one, and reuses the tessellation of every
    /// brep `previous` holds at the revision `revision_of` names.
    pub fn compose_read<M, B>(snapshot: &CadSnapshot, pane: CadPaneId, model: impl FnOnce(&str) -> CadChildRead<M>, topology: impl Fn(&str) -> CadChildRead<B>, revision_of: impl Fn(&str) -> Option<[u8; 32]>, previous: Option<&Self>) -> Self
    where
        M: std::ops::Deref<Target = SemioModelSnapshot>,
        B: std::ops::Deref<Target = semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>,
    {
        use semio_s_artifact_cad_cad_model::geometry::objects_from_model_snapshot;
        let Some(handle) = cad_pane_model(snapshot, pane) else { return Self::default() };
        let unreadable = |slot: &str, child_id: &str| Self { fault: Some(CadPaneFault { pane, slot: slot.to_string(), child_id: child_id.to_string() }), ..Self::default() };
        let genesis = cad_bundled_pane_scene(&handle.child_id);
        let objects = match model(&handle.child_id) {
            CadChildRead::Content(content) => objects_from_model_snapshot(&content),
            CadChildRead::Absent => genesis.as_deref().map(|scene| cad_scene_pane_objects(scene, pane).to_vec()).unwrap_or_default(),
            CadChildRead::Unreadable => return unreadable(cad_pane_model_slot(pane), &handle.child_id),
        };
        let handles: std::collections::HashSet<&str> = objects.iter().filter_map(|object| object.solid_handle.as_deref()).collect();
        let bound: Vec<_> = snapshot.breps.iter().filter(|child| handles.contains(child.child_id.as_str())).collect();
        let topology_id = semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id(&handle.child_id);
        let mut edited_topology = None;
        if let Some(child) = snapshot.breps.iter().find(|child| child.child_id == topology_id) {
            match topology(&child.child_id) {
                CadChildRead::Content(content) => edited_topology = cad_bundled_pane_topology(&topology_id).map_or(true, |born| *born != *content).then_some(content),
                CadChildRead::Absent => {}
                CadChildRead::Unreadable => return unreadable("breps", &child.child_id),
            }
        }
        let mut brep_revisions = std::collections::HashMap::new();
        let mut owned_geometry = None;
        if !bound.is_empty() || edited_topology.is_some() {
            let original = genesis.as_deref().and_then(|scene| cad_scene_pane_geometry(scene, pane));
            let mut geometry = pane_geometry(original, edited_topology.as_deref());
            for child in &bound {
                let id = &child.child_id;
                let revision = revision_of(id);
                if let Some(revision) = revision {
                    brep_revisions.insert(id.clone(), revision);
                    let held = previous.filter(|previous| previous.brep_revisions.get(id) == Some(&revision)).and_then(|previous| previous.owned_geometry.as_ref());
                    if let Some((brep, mesh)) = held.and_then(|held| Some((held.owned_breps.get(id)?.clone(), held.owned_meshes.get(id)?.clone()))) {
                        geometry.owned_breps.insert(id.clone(), brep);
                        geometry.owned_meshes.insert(id.clone(), mesh);
                        continue;
                    }
                }
                geometry.owned_meshes.insert(id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(semio_plugin::MeshData::default())));
                match topology(id) {
                    CadChildRead::Content(content) => {
                        geometry.owned_breps.insert(id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new((*content).clone())));
                        pane_cache::count_tessellated_brep();
                        if let Ok(mesh) = semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(&content) {
                            geometry.owned_meshes.insert(id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(mesh)));
                        }
                    }
                    CadChildRead::Absent => {}
                    CadChildRead::Unreadable => return unreadable("breps", id),
                }
            }
            owned_geometry = Some(geometry);
        }
        let geometry_stamp = pane_cache::geometry_stamp(revision_of(&topology_id));
        Self { objects, genesis, owned_geometry, fault: None, brep_revisions, geometry_stamp }
    }

    /// 🧱️ A pane of exactly `objects`, without genesis or owned geometry.
    pub fn of_objects(objects: Vec<semio_s_artifact_cad_cad_model::geometry::CadObject>) -> Self {
        Self { objects, ..Self::default() }
    }

    /// 🔏️ Changes whenever the edited topology the pane's primitives are read from does.
    pub fn geometry_stamp(&self) -> u64 {
        self.geometry_stamp
    }

    /// 📐️ The pane's raw genesis geometry, when its child id names a bundled scene.
    pub fn geometry(&self, pane: CadPaneId) -> Option<&semio_s_artifact_cad_cad_model::geometry::CadGeometry> {
        self.owned_geometry.as_ref().or_else(|| self.genesis.as_deref().and_then(|scene| cad_scene_pane_geometry(scene, pane)))
    }
}
/// 👶️ The four panes every reader works on (design §20.15): each pane's composed child read through the child view only.
/// The child is the pane's one source of truth, so an edit, an undo, a remote change or a reload is seen the moment its
/// child store has it; a pane whose child is not composed yet reads the genesis content its stable id names, and a pane
/// without a handle has no objects.
#[derive(Clone, Debug, Default)]
pub struct CadComposedPanes([std::sync::Arc<CadComposedPane>; 4]);
impl CadComposedPanes {
    /// 🧲️ Composes `snapshot`'s pane handles with their live child content, each pane once per child revision
    /// ([`CadComposedPane::compose_cached`]).
    pub fn compose(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView) -> Self {
        let breps = pane_cache::brep_roster_revision(snapshot, children);
        Self(CadPaneId::all().map(|pane| CadComposedPane::compose_cached_with_brep_revision(snapshot, children, pane, breps)))
    }

    /// 🧱️ Exactly these panes, in [`CadPaneId::all`] order.
    pub fn from_panes(panes: [std::sync::Arc<CadComposedPane>; 4]) -> Self {
        Self(panes)
    }

    /// 🔗️ `pane` as composed, shared; its allocation identifies the content it was composed from.
    pub fn shared(&self, pane: CadPaneId) -> &std::sync::Arc<CadComposedPane> {
        &self.0[pane.index()]
    }

    /// 🚨️ The first pane child that is live but unreadable.
    pub fn fault(&self) -> Option<&CadPaneFault> {
        self.0.iter().find_map(|pane| pane.fault.as_ref())
    }

    /// 🔎️ `pane` as composed.
    pub fn pane(&self, pane: CadPaneId) -> &CadComposedPane {
        &self.0[pane.index()]
    }
}
//#endregion 🔖️WorkingScene
//#endregion 🔖️Domain
