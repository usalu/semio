//! 📐️ Part 2 of the ISO 16757 snapshot: the space classification, ports, bounding box, geometry nodes and objects, surfaces and the geometry catalogue. See [`super`].

use super::catalogue_core::IdMap;

#[path = "🧊️solid-volume/🦀️.rs"]
pub mod solid;

#[path = "📦️space-envelopes/🦀️.rs"]
pub mod space_envelopes;

#[path = "🗣️words/🦀️.rs"]
pub mod words;

#[path = "🔗️bound-dimensions/🦀️.rs"]
pub mod bound_dimensions;

#[path = "🔏️shape-fingerprint/🦀️.rs"]
mod shape_identity;
pub use shape_identity::{shape_fingerprint, ShapeFingerprintError};

/// 📐️ Space classification per Part 2 §5.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum SpaceKind {
    Overall,
    Operation,
    Access,
    #[dsl(key = "placementTransportation")]
    PlacementTransportation,
    Installation,
}

/// 🔌️ Port medium and direction.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct PortDefinition {
    pub id: String,
    pub medium: String,
    pub position: [f64; 3],
    pub direction: [f64; 3],
    pub port_type: String,
}

/// 📦️ Axis-aligned bounding box.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct BoundingBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl BoundingBox {
    pub fn from_size(width: f64, height: f64, depth: f64) -> Self {
        Self { min: [0.0, 0.0, 0.0], max: [width, height, depth] }
    }

    pub fn volume_m3(self) -> f64 {
        let dx = self.max[0] - self.min[0];
        let dy = self.max[1] - self.min[1];
        let dz = self.max[2] - self.min[2];
        dx * dy * dz
    }

    pub fn overlaps(self, other: Self, clearance_m: f64) -> bool {
        self.min[0] - clearance_m < other.max[0]
            && self.max[0] + clearance_m > other.min[0]
            && self.min[1] - clearance_m < other.max[1]
            && self.max[1] + clearance_m > other.min[1]
            && self.min[2] - clearance_m < other.max[2]
            && self.max[2] + clearance_m > other.min[2]
    }
}

/// 🧱️ CSG primitive kind registry entry.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct PrimitiveKind {
    pub id: String,
    pub parameters: Vec<String>,
}

/// 🌳️ Geometry node in a CSG tree — recursive `#[derive(dsl::DslEnum)]`: `Transform.child` is
/// `#[dsl(statements)] Box<GeometryNode>` (exactly one nested tagged value) and
/// `Boolean.children` is `#[dsl(statements, block)] Vec<GeometryNode>` (a nested tagged
/// collection), both recursing back into this same enum's own `DslVariants` impl.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "node", rename_all = "camelCase", rename_all_fields = "camelCase"))]
#[value(tag = "node", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[dsl(retire_with="crate::retire_decoded_catalogue_geometry")]
pub enum GeometryNode {
    Primitive {
        kind: String,
        parameters: IdMap<f64>,
    },
    Transform {
        translation: [f64; 3],
        rotation_deg: [f64; 3],
        #[dsl(statements, block)]
        child: Box<GeometryNode>,
    },
    Boolean {
        operator: BooleanOperator,
        #[dsl(statements, block)]
        children: Vec<GeometryNode>,
    },
    Reference {
        geometry_id: String,
    },
}

/// ➕️ Boolean CSG operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum BooleanOperator {
    Union,
    Intersection,
    Difference,
}

/// 🏗️ Complete geometry object.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct GeometryObject {
    pub id: String,
    #[dsl(statements, block)]
    pub shape: Option<GeometryNode>,
    #[dsl(statements, block)]
    pub symbolic: Option<GeometryNode>,
    pub spaces: Vec<SpaceEnvelope>,
    pub surfaces: Vec<SurfaceDefinition>,
    pub ports: Vec<PortDefinition>,
    pub parameter_bindings: IdMap<String>,
}

/// 📦️ Space envelope with kind.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct SpaceEnvelope {
    #[cfg_attr(any(test, feature = "test-support"), serde(default = "default_installation_space_id"))]
    pub id: String,
    pub kind: SpaceKind,
    pub bounds: BoundingBox,
}

fn default_installation_space_id() -> String {
    "installation".into()
}

/// 🎨️ Semantic surface.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct SurfaceDefinition {
    pub id: String,
    pub purpose: String,
    pub bounds: BoundingBox,
}

/// 📚️ Geometry catalogue index.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct GeometryCatalogue {
    pub objects: IdMap<GeometryObject>,
    #[dsl(table)]
    pub primitive_registry: Vec<PrimitiveKind>,
}

impl GeometryCatalogue {
    pub fn default_primitives() -> Vec<PrimitiveKind> {
        vec![
            PrimitiveKind { id: "box".into(), parameters: vec!["width".into(), "height".into(), "depth".into()] },
            PrimitiveKind { id: "cylinder".into(), parameters: vec!["radius".into(), "height".into()] },
            PrimitiveKind { id: "sphere".into(), parameters: vec!["radius".into()] },
        ]
    }
}

/// 🚧️ A geometry occurrence count can be incomplete when traversal cannot safely finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OccurrenceCountError { MissingGeometry(String), MissingShape(String), CyclicReference(String), WorkLimit, Cancelled }

impl OccurrenceCountError {
    /// 🗣️ The cause in English and German, as a part of a sentence.
    pub fn words(&self) -> (String, String) {
        match self {
            Self::MissingGeometry(id) => (format!("the geometry object '{id}' does not exist"), format!("das Geometrieobjekt '{id}' gibt es nicht")),
            Self::MissingShape(id) => (format!("the geometry object '{id}' has no shape"), format!("das Geometrieobjekt '{id}' hat keine Form")),
            Self::CyclicReference(id) => (format!("the references of the geometry object '{id}' lead back to it"), format!("die Verweise des Geometrieobjekts '{id}' führen auf es zurück")),
            Self::WorkLimit => ("more nodes than this application counts".into(), "mehr Knoten, als diese Anwendung zählt".into()),
            Self::Cancelled => ("the count was cancelled".into(), "die Zählung wurde abgebrochen".into()),
        }
    }
}

/// 👁️ A referenced geometry object or one node of its expanded shape.
pub enum ShapeVisit<'a> { Object(&'a str, &'a GeometryObject), Node(&'a GeometryNode) }

/// 🚶️ Visits every referenced occurrence in order with bounded work and cycle detection.
pub fn visit_shape<'a, E: From<OccurrenceCountError>>(
    catalogue: &'a GeometryCatalogue, geometry_id: &'a str, max_nodes: usize,
    mut progress: impl FnMut(usize) -> bool, mut visit: impl FnMut(ShapeVisit<'a>) -> Result<(), E>,
) -> Result<(), E> {
    enum Task<'a> { Object(&'a str), Leave(&'a str), Node(&'a GeometryNode) }
    let mut stack = vec![Task::Object(geometry_id)];
    let mut active = std::collections::HashSet::new();
    let mut nodes = 0usize;
    while let Some(task) = stack.pop() {
        match task {
            Task::Leave(id) => { active.remove(id); }
            Task::Object(id) => {
                if !active.insert(id) { return Err(OccurrenceCountError::CyclicReference(id.into()).into()); }
                let object = catalogue.objects.get(id).ok_or_else(|| E::from(OccurrenceCountError::MissingGeometry(id.into())))?;
                let shape = object.shape.as_ref().ok_or_else(|| E::from(OccurrenceCountError::MissingShape(id.into())))?;
                visit(ShapeVisit::Object(id, object))?;
                stack.push(Task::Leave(id)); stack.push(Task::Node(shape));
            }
            Task::Node(node) => {
                if nodes >= max_nodes { return Err(OccurrenceCountError::WorkLimit.into()); }
                nodes += 1;
                if !progress(nodes) { return Err(OccurrenceCountError::Cancelled.into()); }
                visit(ShapeVisit::Node(node))?;
                match node {
                    GeometryNode::Primitive { .. } => {},
                    GeometryNode::Transform { child, .. } => stack.push(Task::Node(child)),
                    GeometryNode::Boolean { children, .. } => {
                        if children.len() > max_nodes.saturating_sub(nodes) || stack.len().saturating_add(children.len()) > max_nodes.saturating_mul(2) { return Err(OccurrenceCountError::WorkLimit.into()); }
                        stack.extend(children.iter().rev().map(Task::Node));
                    }
                    GeometryNode::Reference { geometry_id } => stack.push(Task::Object(geometry_id)),
                }
            }
        }
    }
    Ok(())
}

/// 🔢️ Counts primitive occurrences, including each resolved reference, under the traversal budget.
pub fn count_shape_occurrences(catalogue: &GeometryCatalogue, geometry_id: &str, max_nodes: usize, progress: impl FnMut(usize) -> bool) -> Result<usize, OccurrenceCountError> {
    let mut count = 0usize;
    visit_shape(catalogue, geometry_id, max_nodes, progress, |event| {
        if matches!(event, ShapeVisit::Node(GeometryNode::Primitive { .. })) {
            count = count.checked_add(1).ok_or(OccurrenceCountError::WorkLimit)?;
        }
        Ok(())
    })?;
    Ok(count)
}

/// 🔢️ A Type 5 count requires resolved supported static solids and unions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type5CountError { Traversal(OccurrenceCountError), Unresolved, Unsupported }
impl From<OccurrenceCountError> for Type5CountError { fn from(value: OccurrenceCountError) -> Self { Self::Traversal(value) } }

/// 📏️ Counts supported geometric elements in a resolved Type 5 shape.
pub fn count_type5_elements(catalogue: &GeometryCatalogue, geometry_id: &str, max_nodes: usize, progress: impl FnMut(usize) -> bool) -> Result<usize, Type5CountError> {
    let mut count = 0usize;
    visit_shape(catalogue, geometry_id, max_nodes, progress, |event| {
        match event {
            ShapeVisit::Object(_, object) if !object.parameter_bindings.is_empty() => return Err(Type5CountError::Unresolved),
            ShapeVisit::Node(GeometryNode::Primitive { kind, parameters }) => {
                let required: &[&str] = match kind.as_str() { "box" => &["width", "height", "depth"], "cylinder" => &["radius", "height"], "sphere" => &["radius"], _ => return Err(Type5CountError::Unsupported) };
                if parameters.len() != required.len() || required.iter().any(|key| !parameters.get(*key).is_some_and(|v| v.is_finite() && *v > 0.0)) { return Err(Type5CountError::Unsupported); }
                count = count.checked_add(1).ok_or(OccurrenceCountError::WorkLimit)?;
            }
            ShapeVisit::Node(GeometryNode::Transform { translation, rotation_deg, .. }) if translation.iter().chain(rotation_deg).any(|value| !value.is_finite()) => return Err(Type5CountError::Unsupported),
            ShapeVisit::Node(GeometryNode::Boolean { operator, children }) if *operator != BooleanOperator::Union || children.is_empty() => return Err(Type5CountError::Unsupported),
            _ => {},
        }
        Ok(())
    })?;
    Ok(count)
}

#[cfg(test)]
mod occurrence_tests {
    use super::*;

    #[test]
    fn primitive_occurrences_preserve_repeated_references_and_refusals() {
        let object = |id: &str, shape| GeometryObject {
            id: id.into(), shape, symbolic: None, spaces: vec![], surfaces: vec![], ports: vec![], parameter_bindings: IdMap::new(),
        };
        let mut catalogue = GeometryCatalogue::default();
        catalogue.objects.cold_insert("leaf".into(), object("leaf", Some(GeometryNode::Primitive { kind: "box".into(), parameters: IdMap::new() })));
        catalogue.objects.cold_insert("root".into(), object("root", Some(GeometryNode::Boolean {
            operator: BooleanOperator::Union,
            children: vec![GeometryNode::Reference { geometry_id: "leaf".into() }, GeometryNode::Reference { geometry_id: "leaf".into() }],
        })));
        assert_eq!(count_shape_occurrences(&catalogue, "root", 10, |_| true), Ok(2));
        assert_eq!(count_shape_occurrences(&catalogue, "root", 2, |_| true), Err(OccurrenceCountError::WorkLimit));
        assert_eq!(count_shape_occurrences(&catalogue, "root", 10, |_| false), Err(OccurrenceCountError::Cancelled));
        assert_eq!(count_shape_occurrences(&catalogue, "missing", 10, |_| true), Err(OccurrenceCountError::MissingGeometry("missing".into())));
        catalogue.objects.cold_insert("cycle".into(), object("cycle", Some(GeometryNode::Reference { geometry_id: "cycle".into() })));
        assert_eq!(count_shape_occurrences(&catalogue, "cycle", 10, |_| true), Err(OccurrenceCountError::CyclicReference("cycle".into())));
        catalogue.objects.cold_insert("empty".into(), object("empty", None));
        assert_eq!(count_shape_occurrences(&catalogue, "empty", 10, |_| true), Err(OccurrenceCountError::MissingShape("empty".into())));
    }

    #[test]
    fn refuses_missing_geometry() {
        let catalogue = GeometryCatalogue::default();
        assert!(matches!(count_type5_elements(&catalogue, "missing", 10, |_| true), Err(Type5CountError::Traversal(OccurrenceCountError::MissingGeometry(_)))));
    }
}
