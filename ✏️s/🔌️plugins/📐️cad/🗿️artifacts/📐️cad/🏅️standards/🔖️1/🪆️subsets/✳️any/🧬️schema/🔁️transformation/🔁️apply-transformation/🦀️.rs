//! 🔁️ `apply-transformation` — the data-driven interpreter of the `spatial.transformation` JSON assets (`📚️examples/🖼️assets/🏗️modelDefinitions/*/🔀️transformations`). TypeScript twin: `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🔁️transformation-apply/🟦️.ts`.
//!
//! 🧾 A transformation derives a target model definition from a source model: the geometry is shared untouched (so every primitive keeps its content hash and the models stay linked, see [`crate::linked_edit`]) and only the object rows change. A spec with a `derive` block collects the source solids, drops faces consumed by contacts, classifies the external faces and groups them into objects; a spec without one keeps the source objects whose typology it lists.

use crate::linked_edit::wire_vertex_chain;
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject, CadObjectName, CadPrimitiveSlot, CadSolid};
use std::collections::{BTreeMap, BTreeSet};

//#region 🗂️Assets
/// 🗂️ Every bundled transformation asset as `(owning model definition, JSON text)`; the qualified id of a transformation is `<owner>.<id>`.
pub const CAD_TRANSFORMATION_ASSETS: [(&str, &str); 10] = [
    ("aec.building", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🔀️transformations/🔀️from_aec.building.structure/🔣️.json")),
    ("aec.building.structure", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/🔀️transformations/🏛️classic/🔣️.json")),
    ("aec.building.structure", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/🔀️transformations/📏️linefem/🔣️.json")),
    ("aec.building.structure", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/🔀️transformations/🔀️from_building/🔣️.json")),
    ("aec.building.structure", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/🔀️transformations/🗺️surfacefem/🔣️.json")),
    ("aec.building.structure", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/🔀️transformations/🧊️solidfem/🔣️.json")),
    ("aec.building", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/📏️aec.building/🔀️transformations/🔀️from_aec.building.structure/🔣️.json")),
    ("aec.building.energy", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🔀️transformations/🔀️from_geometry/🔣️.json")),
    ("aec.building", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🗺️aec.building/🔀️transformations/🔀️from_aec.building.structure/🔣️.json")),
    ("aec.building", include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🧊️aec.building/🔀️transformations/🔀️from_aec.building.structure/🔣️.json")),
];
//#endregion 🗂️Assets

//#region 🧾️Spec
/// 🧭️ One classification rule of a derive block: the first rule that matches a face decides its role and typology.
#[derive(Clone, Debug, PartialEq)]
pub struct CadClassifyRule {
    pub role: String,
    pub typology: String,
    pub dominant_axis: Option<String>,
    pub min_dominant_normal: Option<f64>,
    pub min_axis_normal: Option<f64>,
    pub z_band: Option<String>,
    pub fallback: bool,
}

/// 🪟️ Faces whose metadata names an opening are classified by this rule before any other.
#[derive(Clone, Debug, PartialEq)]
pub struct CadOpeningRule {
    pub fields: Vec<String>,
    pub values: Vec<String>,
    pub typology: String,
    pub role: String,
}

/// 🧪️ The `derive` block of a transformation.
#[derive(Clone, Debug, PartialEq)]
pub struct CadDerive {
    pub primitive_kind: String,
    pub hull_solid_id: Option<String>,
    pub contact_pairs: Vec<(String, String)>,
    pub max_separation: f64,
    pub hull_typology: String,
    pub hull_primitive_kind: String,
    pub z_tol_ratio: f64,
    pub z_tol_min: f64,
    pub opening: Option<CadOpeningRule>,
    pub merge_roles: Vec<String>,
    pub merge_by_plane: bool,
    pub rules: Vec<CadClassifyRule>,
    pub ensure: Vec<(String, bool)>,
}

/// 🔀️ A parsed `spatial.transformation` asset.
#[derive(Clone, Debug, PartialEq)]
pub struct CadTransformationSpec {
    pub owner: String,
    pub id: String,
    pub source_model_definition: String,
    pub target_model_definition: String,
    pub typologies: Vec<String>,
    pub derive: Option<CadDerive>,
}

impl CadTransformationSpec {
    /// 🪪️ `<owning model definition>.<id>`, the id commands and the TypeScript registry address a transformation by.
    pub fn qualified_id(&self) -> String {
        format!("{}.{}", self.owner, self.id)
    }
}

fn text(value: &DslValue, key: &str) -> Option<String> {
    value.get(key).and_then(DslValue::as_str).map(str::to_string)
}

fn texts(value: &DslValue, key: &str) -> Vec<String> {
    value.get(key).and_then(DslValue::as_array).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn scalar_text(value: &DslValue) -> Option<String> {
    value.as_str().map(str::to_string).or_else(|| value.as_bool().map(|flag| flag.to_string()))
}

fn flag(value: &DslValue, key: &str) -> bool {
    value.get(key).and_then(DslValue::as_bool).unwrap_or(false)
}

fn rule_of(value: &DslValue) -> Option<CadClassifyRule> {
    Some(CadClassifyRule {
        role: text(value, "role")?,
        typology: text(value, "typology")?,
        dominant_axis: text(value, "dominantAxis"),
        min_dominant_normal: value.get("minDominantNormal").and_then(DslValue::as_f64),
        min_axis_normal: value.get("minAxisNormal").and_then(DslValue::as_f64),
        z_band: text(value, "zBand"),
        fallback: flag(value, "fallback"),
    })
}

fn derive_of(value: &DslValue) -> Option<CadDerive> {
    let collect = value.get("collect")?;
    let hull = value.get("hull")?;
    let classify = value.get("classify")?;
    let fuse = value.get("fuse");
    Some(CadDerive {
        primitive_kind: text(collect, "primitiveKind")?,
        hull_solid_id: fuse.and_then(|fuse| text(fuse, "hullSolidId")),
        contact_pairs: fuse.and_then(|fuse| fuse.get("contactPairs")).and_then(DslValue::as_array).map(|pairs| pairs.iter().filter_map(|pair| pair.as_array().and_then(|pair| Some((pair.first()?.as_str()?.to_string(), pair.get(1)?.as_str()?.to_string())))).collect()).unwrap_or_default(),
        max_separation: fuse.and_then(|fuse| fuse.get("maxSeparation")).and_then(DslValue::as_f64).unwrap_or(0.0),
        hull_typology: text(hull, "typology")?,
        hull_primitive_kind: text(hull, "primitiveKind")?,
        z_tol_ratio: classify.get("zTolRatio").and_then(DslValue::as_f64).unwrap_or(0.02),
        z_tol_min: classify.get("zTolMin").and_then(DslValue::as_f64).unwrap_or(1e-3),
        opening: classify.get("opening").and_then(|opening| Some(CadOpeningRule { fields: texts(opening, "fields"), values: opening.get("values").and_then(DslValue::as_array)?.iter().filter_map(scalar_text).collect(), typology: text(opening, "typology")?, role: text(opening, "role")? })),
        merge_roles: texts(classify, "mergeRoles"),
        merge_by_plane: flag(classify, "mergeByPlane"),
        rules: classify.get("rules").and_then(DslValue::as_array).map(|rules| rules.iter().filter_map(rule_of).collect()).unwrap_or_default(),
        ensure: value.get("ensure").and_then(DslValue::as_array).map(|rows| rows.iter().filter_map(|row| Some((text(row, "typology")?, flag(row, "empty")))).collect()).unwrap_or_default(),
    })
}

/// 🧾️ Parses one asset; `None` when it is no well-formed `spatial.transformation`.
pub fn parse_transformation_spec(owner: &str, json: &str) -> Option<CadTransformationSpec> {
    let root = semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let value = semio_framework_pack_json::to_dsl_value(&root);
    (text(&value, "schema")? == "spatial.transformation").then_some(())?;
    let derive = value.get("derive");
    Some(CadTransformationSpec {
        owner: owner.to_string(),
        id: text(&value, "id")?,
        source_model_definition: text(value.get("source")?, "modelDefinition")?,
        target_model_definition: text(value.get("target")?, "modelDefinition")?,
        typologies: texts(&value, "typologies"),
        derive: match derive {
            Some(block) => Some(derive_of(block)?),
            None => None,
        },
    })
}

/// 📚️ Every bundled transformation, in asset order.
pub fn bundled_transformations() -> Vec<CadTransformationSpec> {
    CAD_TRANSFORMATION_ASSETS.iter().filter_map(|(owner, json)| parse_transformation_spec(owner, json)).collect()
}

/// 🔎️ The bundled transformation with qualified id `qid`.
pub fn bundled_transformation(qid: &str) -> Option<CadTransformationSpec> {
    bundled_transformations().into_iter().find(|spec| spec.qualified_id() == qid)
}
//#endregion 🧾️Spec

//#region 📐️Faces
type Vec3 = [f64; 3];

struct FaceMeta {
    id: String,
    normal: Vec3,
    centroid: Vec3,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn face_meta(geometry: &CadGeometry, face_id: &str) -> Option<FaceMeta> {
    let face = geometry.faces.iter().find(|face| face.id == face_id)?;
    let length = dot(face.surface.normal, face.surface.normal).sqrt();
    (length > 1e-12).then_some(())?;
    let normal = [face.surface.normal[0] / length, face.surface.normal[1] / length, face.surface.normal[2] / length];
    let ring: Vec<Vec3> = face.wire_ids.first().map(|wire| wire_vertex_chain(geometry, wire)).unwrap_or_default().iter().filter_map(|id| geometry.vertices.iter().find(|vertex| &vertex.id == id).map(|vertex| vertex.position)).collect();
    (ring.len() >= 3).then_some(())?;
    let mut area = 0.0;
    let mut centroid = [0.0; 3];
    for index in 1..ring.len() - 1 {
        let [a, b, c] = [ring[0], ring[index], ring[index + 1]];
        let weight = dot(cross(sub(b, a), sub(c, a)), normal).abs() * 0.5;
        area += weight;
        (0..3).for_each(|axis| centroid[axis] += weight * (a[axis] + b[axis] + c[axis]) / 3.0);
    }
    let centroid = if area > 1e-12 { centroid.map(|value| value / area) } else { ring.iter().fold([0.0; 3], |sum, point| [sum[0] + point[0], sum[1] + point[1], sum[2] + point[2]]).map(|value| value / ring.len() as f64) };
    Some(FaceMeta { id: face_id.to_string(), normal, centroid })
}

fn solid_face_ids(geometry: &CadGeometry, solid_id: &str) -> Vec<String> {
    let Some(solid) = geometry.solids.iter().find(|solid| solid.id == solid_id) else { return Vec::new() };
    solid.shell_ids.iter().filter_map(|id| geometry.shells.iter().find(|shell| &shell.id == id)).flat_map(|shell| shell.face_ids.iter().cloned()).collect()
}

fn in_contact(derive: &CadDerive, a: &FaceMeta, b: &FaceMeta) -> bool {
    let named = derive.contact_pairs.iter().any(|(first, second)| a.id.ends_with(first.as_str()) && b.id.ends_with(second.as_str()));
    let offset = sub(a.centroid, b.centroid);
    named && dot(offset, offset).sqrt() <= derive.max_separation
}

fn plane_key(normal: Vec3, centroid: Vec3) -> String {
    let [ax, ay, az] = normal.map(f64::abs);
    let (name, axis) = if az >= ax && az >= ay { ("z", 2) } else if ax >= ay { ("x", 0) } else { ("y", 1) };
    format!("{name}:{}:{}", (centroid[axis] * 1000.0).round(), if normal[axis] >= 0.0 { "+" } else { "-" })
}

//#endregion 📐️Faces

//#region 🧮️Classify
fn rule_matches(rule: &CadClassifyRule, normal: Vec3, centroid: Vec3, z_min: f64, z_max: f64, z_tol: f64) -> bool {
    if rule.fallback {
        return true;
    }
    let [ax, ay, az] = normal.map(f64::abs);
    if rule.dominant_axis.as_deref() == Some("z") {
        if let Some(minimum) = rule.min_dominant_normal {
            if !(az >= ax && az >= ay && az >= minimum) {
                return false;
            }
            return match rule.z_band.as_deref() {
                Some("max") => centroid[2] >= z_max - z_tol,
                Some("min") => centroid[2] <= z_min + z_tol,
                _ => true,
            };
        }
    }
    rule.min_axis_normal.is_some_and(|minimum| ax >= minimum || ay >= minimum)
}

fn opening_matches(opening: &CadOpeningRule, fields: Option<&BTreeMap<String, String>>) -> bool {
    fields.is_some_and(|fields| opening.fields.iter().any(|name| fields.get(name).is_some_and(|value| opening.values.contains(value))))
}

fn object_id(typology: &str, index: usize) -> String {
    if index == 0 { typology.to_string() } else { format!("{typology}#{index}") }
}

fn object_of(id: String, typology: &str, slot: Option<(&str, &str)>) -> CadObject {
    CadObject {
        id,
        label: CadObjectName::Typology { ordinal: None },
        typology: typology.to_string(),
        visible: true,
        locked: false,
        origin: [0.0, 0.0, 0.0],
        orientation: Some([0.0, 0.0, 0.0, 1.0]),
        scale: None,
        mesh_url: None,
        extent: None,
        solid_handle: None,
        primitives: slot.map(|(kind, primitive)| CadPrimitiveSlot { slot: kind.to_string(), primitive_id: primitive.to_string(), kind: kind.to_string() }).into_iter().collect(),
        styling: Default::default(),
    }
}
//#endregion 🧮️Classify

//#region 🔁️Apply
/// 🏷️ Face metadata by face id and field name, compared as text; the pane geometry carries none, so native callers pass an empty map.
pub type CadFaceFields = BTreeMap<String, BTreeMap<String, String>>;

/// 🔁️ The target model: object rows and geometry that still holds every source primitive under its own id, so equal content keeps equal hashes.
#[derive(Clone, Debug, PartialEq)]
pub struct CadTransformationOutcome {
    pub objects: Vec<CadObject>,
    pub geometry: CadGeometry,
}

fn collected_solids(derive: &CadDerive, objects: &[CadObject], geometry: &CadGeometry) -> Vec<String> {
    let known: BTreeSet<&str> = geometry.solids.iter().map(|solid| solid.id.as_str()).collect();
    let named: BTreeSet<String> = objects.iter().flat_map(|object| object.primitives.iter()).filter(|slot| slot.kind == derive.primitive_kind && known.contains(slot.primitive_id.as_str())).map(|slot| slot.primitive_id.clone()).collect();
    if named.is_empty() { known.into_iter().map(str::to_string).collect() } else { named.into_iter().collect() }
}

fn run_derive(spec: &CadTransformationSpec, derive: &CadDerive, objects: &[CadObject], geometry: &CadGeometry, fields: &CadFaceFields) -> CadTransformationOutcome {
    let mut target = geometry.clone();
    let solids = collected_solids(derive, objects, geometry);
    if solids.is_empty() {
        return CadTransformationOutcome { objects: Vec::new(), geometry: target };
    }
    let hull_id = match solids.as_slice() {
        [only] => only.clone(),
        _ => derive.hull_solid_id.clone().unwrap_or_else(|| format!("{}-hull", spec.id)),
    };
    if solids.len() > 1 {
        target.solids.retain(|solid| solid.id != hull_id);
        target.solids.push(CadSolid { id: hull_id.clone(), shell_ids: Vec::new() });
    }
    let metas: Vec<Vec<FaceMeta>> = solids.iter().map(|solid| solid_face_ids(geometry, solid).iter().filter_map(|face| face_meta(geometry, face)).collect()).collect();
    let mut consumed: BTreeSet<String> = BTreeSet::new();
    for (index, lower) in metas.iter().enumerate() {
        for upper in &metas[index + 1..] {
            for (a, b) in lower.iter().flat_map(|a| upper.iter().map(move |b| (a, b))) {
                if in_contact(derive, a, b) {
                    consumed.extend([a.id.clone(), b.id.clone()]);
                }
            }
        }
    }
    let external: Vec<&FaceMeta> = metas.iter().flatten().filter(|face| !consumed.contains(&face.id)).collect();
    let z_min = external.iter().map(|face| face.centroid[2]).fold(f64::INFINITY, f64::min);
    let z_max = external.iter().map(|face| face.centroid[2]).fold(f64::NEG_INFINITY, f64::max);
    let (z_min, z_max) = if z_min.is_finite() { (z_min, z_max) } else { (0.0, 0.0) };
    let z_tol = ((z_max - z_min) * derive.z_tol_ratio).max(derive.z_tol_min);
    let mut produced = vec![object_of(object_id(&derive.hull_typology, 0), &derive.hull_typology, Some((derive.hull_primitive_kind.as_str(), hull_id.as_str())))];
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut groups: Vec<(String, String)> = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for face in &external {
        let (role, typology) = match derive.opening.as_ref().filter(|opening| opening_matches(opening, fields.get(&face.id))) {
            Some(opening) => (opening.role.clone(), opening.typology.clone()),
            None => match derive.rules.iter().find(|rule| rule_matches(rule, face.normal, face.centroid, z_min, z_max, z_tol)).or(derive.rules.last()) {
                Some(rule) => (rule.role.clone(), rule.typology.clone()),
                None => continue,
            },
        };
        let key = match derive.merge_roles.contains(&role) && derive.merge_by_plane {
            true => format!("{typology}:{}", plane_key(face.normal, face.centroid)),
            false => format!("{typology}:{}", face.id),
        };
        if seen.contains_key(&key) {
            continue;
        }
        seen.insert(key, groups.len());
        groups.push((typology, face.id.clone()));
    }
    for (typology, face_id) in &groups {
        let index = counts.entry(typology.clone()).or_insert(0);
        produced.push(object_of(object_id(typology, *index), typology, Some(("surface", face_id.as_str()))));
        *index += 1;
    }
    for (typology, empty) in &derive.ensure {
        if !counts.contains_key(typology) {
            let surface = external.first().map(|face| face.id.as_str());
            produced.push(object_of(object_id(typology, 0), typology, if *empty { None } else { surface.map(|face| ("surface", face)) }));
        }
    }
    CadTransformationOutcome { objects: produced, geometry: target }
}

/// 🔁️ Applies `spec` to the source `objects` and `geometry`: a derive spec classifies the source solids' external faces into target objects, any other keeps the source objects whose typology the spec lists. The geometry is never edited, so hashes are preserved by construction.
pub fn apply_transformation(spec: &CadTransformationSpec, objects: &[CadObject], geometry: &CadGeometry, fields: &CadFaceFields) -> CadTransformationOutcome {
    match &spec.derive {
        Some(derive) => run_derive(spec, derive, objects, geometry, fields),
        None => CadTransformationOutcome { objects: objects.iter().filter(|object| spec.typologies.contains(&object.typology)).cloned().collect(), geometry: geometry.clone() },
    }
}
//#endregion 🔁️Apply

#[cfg(test)]
include!("../🧪️tests/🔬️apply-transformation-unit/🦀️.rs");
