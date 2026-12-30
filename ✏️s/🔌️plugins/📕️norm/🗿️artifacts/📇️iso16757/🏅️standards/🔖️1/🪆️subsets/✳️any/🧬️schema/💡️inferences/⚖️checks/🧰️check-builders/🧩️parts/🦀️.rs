//! 🧩️ ISO 16757 compliance helpers: pure part 1, 2, 4 and 5 libraries over the document types.

use semio_s_artifact_norm_iso16757_model::{CatalogueValue, IdMap};

//#region 🔖️ComplianceHelpers
/// 📐️ Pure ISO 16757 compliance helpers (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES)
/// — relocated verbatim from the deleted `⚙️engine`. `part_1`, `part_2`, `part_4` and `part_5` are pure
/// function libraries over the artifact's own document types (`Catalogue`, `GeometryNode`,
/// `Dictionary`, …), never over the whole `Iso16757Snapshot`; the snapshot-level composition
/// (`evaluate`) lives in `💡️inferences`, and the JSON serializers live in `🚪️io`.
use std::collections::{BTreeMap, HashMap, HashSet};

// #region Part1
pub mod part_1 {
    use crate::part_libraries::*;
    use semio_s_artifact_norm_iso16757_model::part_1::*;
    use semio_s_artifact_norm_iso16757_model::{CatalogueUnit, DimensionSignature};
    use std::cmp::Ordering;

    /// 📈️ The catalogue lifecycle statuses this application offers; ISO 16757-1 is not known to list any.
    pub const LIFECYCLE_STATUSES: &[&str] = &["draft", "published", "withdrawn", "superseded"];

    /// 📈️ Lifecycle status rows with distinct en/de labels for catalogue tables.
    pub const LIFECYCLE_STATUS_ROWS: &[(&str, &str, &str)] = &[
        ("draft", "Draft", "Entwurf"),
        ("published", "Published", "Veröffentlicht"),
        ("withdrawn", "Withdrawn", "Zurückgezogen"),
        ("superseded", "Superseded", "Ersetzt"),
    ];

    /// 🎛 Selection constraint operators (Part 1 selection).
    pub const CONSTRAINT_OPERATOR_ROWS: &[(&str, &str, &str)] = &[
        ("equal", "Equal", "Gleich"),
        ("notEqual", "Not equal", "Ungleich"),
        ("lessThan", "Less than", "Kleiner als"),
        ("greaterThan", "Greater than", "Größer als"),
        ("inRange", "In range", "Im Bereich"),
    ];

    /// 🏷 Property definition kinds.
    pub const PROPERTY_KIND_ROWS: &[(&str, &str, &str)] = &[
        ("static", "Static", "Statisch"),
        ("dynamic", "Dynamic", "Dynamisch"),
        ("selection", "Selection", "Auswahl"),
        ("external", "External", "Extern"),
    ];

    /// 📏️ A number with its dimension: in SI with a unit of its own or of its definition, as entered without one.
    fn measured(value: &CatalogueValue, unit: Option<&CatalogueUnit>) -> Option<(f64, Option<DimensionSignature>)> {
        let (number, unit) = match value {
            CatalogueValue::Decimal { value } => (*value, unit),
            CatalogueValue::Integer { value } => (*value as f64, unit),
            CatalogueValue::Quantity { value, unit } => (*value, Some(unit)),
            _ => return None,
        };
        Some(unit.map_or((number, None), |unit| (number * unit.si_factor, Some(unit.dimension))))
    }

    /// ⚖️ The order of two numbers of one dimension; numbers that differ by round-off only are equal.
    fn compared(left: Option<(f64, Option<DimensionSignature>)>, right: Option<(f64, Option<DimensionSignature>)>) -> Option<Ordering> {
        let ((left, own), (right, other)) = (left?, right?);
        if own != other {
            return None;
        }
        if (left - right).abs() <= 1e-12 * left.abs().max(right.abs()) { Some(Ordering::Equal) } else { left.partial_cmp(&right) }
    }

    fn text(value: &CatalogueValue) -> Option<&str> {
        match value {
            CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Controlled { value, .. } => Some(value),
            _ => None,
        }
    }

    /// 🎯️ Whether a value meets a condition; numbers without a unit have the unit of their property definition. A missing value and values that cannot be compared meet no condition, "not equal" included.
    pub fn meets_constraint(value: &CatalogueValue, constraint: &SelectionConstraint, unit: Option<&CatalogueUnit>) -> bool {
        let bound = &constraint.value;
        if crate::entries::value_missing(value) || crate::entries::value_missing(bound) {
            return false;
        }
        let order = compared(measured(value, unit), measured(bound, unit));
        let equal = order.map(|order| order == Ordering::Equal).or_else(|| text(value).zip(text(bound)).map(|(value, bound)| value == bound)).or_else(|| (std::mem::discriminant(value) == std::mem::discriminant(bound) && measured(value, unit).is_none()).then(|| value == bound));
        match (&constraint.operator, bound) {
            (ConstraintOperator::Equal, _) => equal == Some(true),
            (ConstraintOperator::NotEqual, _) => equal == Some(false),
            (ConstraintOperator::LessThan, _) => order == Some(Ordering::Less),
            (ConstraintOperator::GreaterThan, _) => order == Some(Ordering::Greater),
            (ConstraintOperator::InRange, CatalogueValue::Range { min, max, unit: own }) => {
                let end = |value: f64| measured(&CatalogueValue::Decimal { value }, own.as_ref().or(unit));
                let number = measured(value, unit);
                compared(number, end(*min)).is_some_and(Ordering::is_ge) && compared(number, end(*max)).is_some_and(Ordering::is_le)
            }
            (ConstraintOperator::InRange, _) => false,
        }
    }

    pub fn evaluate_constraint(value: &CatalogueValue, constraint: &SelectionConstraint) -> bool {
        meets_constraint(value, constraint, None)
    }

    pub fn select_products(catalogue: &Catalogue, request: &SelectionRequest) -> SelectionResult {
        let mut matches = Vec::new();
        let mut misses = Vec::new();
        for index in &catalogue.product_indexes {
            let Some(product) = catalogue.products.iter().find(|p| p.id == index.product_id) else {
                continue;
            };
            let Some(series) = catalogue.product_series.iter().find(|s| s.id == product.series_id) else {
                continue;
            };
            if series.class_id != request.class_id {
                continue;
            }
            if let Some(series_id) = &request.series_id {
                if product.series_id != *series_id {
                    continue;
                }
            }
            let variant = index.variant_id.as_ref().and_then(|vid| product.variants.iter().find(|v| &v.id == vid));
            let properties: Vec<&PropertyValue> = variant.into_iter().flat_map(|v| &v.property_values).chain(&product.static_properties).collect();
            let mut passes = true;
            for constraint in &request.constraints {
                let own = properties.iter().find(|pv| pv.definition_id == constraint.property_id).map(|pv| &pv.value);
                let Some(value) = own.or_else(|| series.shared_property_values.get(constraint.property_id.as_str())) else {
                    passes = false;
                    misses.push(SelectionMiss::MissingProperty { index: index.id.clone(), property: constraint.property_id.clone() });
                    break;
                };
                let unit = catalogue.property_definitions.iter().find(|definition| definition.id == constraint.property_id).and_then(|definition| definition.unit.as_ref());
                if !meets_constraint(value, constraint, unit) {
                    passes = false;
                    misses.push(SelectionMiss::ConstraintNotMet { index: index.id.clone(), property: constraint.property_id.clone() });
                    break;
                }
            }
            if passes {
                matches.push(index.clone());
            }
        }
        let ambiguity = matches.len() > 1;
        SelectionResult { matches, ambiguity, misses }
    }

    /// 🔁️ The products whose parts lead back into a cycle, in one pass: a product drops out once all its parts have. A part used twice is no cycle.
    pub fn composition_cycles(catalogue: &Catalogue) -> HashSet<&str> {
        let mut users: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut open: HashMap<&str, usize> = HashMap::new();
        for (product, parts) in catalogue.compositions.iter() {
            *open.entry(product).or_default() += parts.len();
            for part in parts {
                open.entry(&part.component_product_id).or_default();
                users.entry(&part.component_product_id).or_default().push(product);
            }
        }
        let mut ready: Vec<&str> = open.iter().filter_map(|(&product, &parts)| (parts == 0).then_some(product)).collect();
        while let Some(done) = ready.pop() {
            open.remove(done);
            for &user in users.get(done).into_iter().flatten() {
                let parts = open.get_mut(user).expect("a user waits for its parts");
                *parts -= 1;
                if *parts == 0 { ready.push(user); }
            }
        }
        open.into_keys().collect()
    }

    pub fn detect_composition_cycle(catalogue: &Catalogue, root_product_id: &str) -> bool {
        composition_cycles(catalogue).contains(root_product_id)
    }

    /// 🚫️ Why a product index leads to no embedding.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum EmbeddingError {
        UnknownIndex(String),
        UnknownProduct(String),
        UnknownVariant(Option<String>),
        OutsideDomain(String),
    }

    impl EmbeddingError {
        /// 🗣️ The cause in English and German, as a part of a sentence.
        pub fn words(&self) -> (String, String) {
            match self {
                Self::UnknownIndex(id) => (format!("the product index '{id}' does not exist"), format!("den Produktindex '{id}' gibt es nicht")),
                Self::UnknownProduct(id) => (format!("the product '{id}' does not exist"), format!("das Produkt '{id}' gibt es nicht")),
                Self::UnknownVariant(Some(id)) => (format!("the product has no variant '{id}'"), format!("das Produkt hat keine Variante '{id}'")),
                Self::UnknownVariant(None) => ("no variant is entered".into(), "es ist keine Variante eingetragen".into()),
                Self::OutsideDomain(id) => (format!("the value of the parameter '{id}' is not one of its allowed values"), format!("der Wert des Parameters '{id}' gehört nicht zu seinen zulässigen Werten")),
            }
        }
    }

    pub fn resolve_bim_embedding(catalogue: &Catalogue, index_id: &str, parameters: BTreeMap<String, CatalogueValue>) -> Result<BimEmbedding, EmbeddingError> {
        let index = catalogue.product_indexes.iter().find(|i| i.id == index_id).ok_or_else(|| EmbeddingError::UnknownIndex(index_id.into()))?;
        let product = catalogue.products.iter().find(|p| p.id == index.product_id).ok_or_else(|| EmbeddingError::UnknownProduct(index.product_id.clone()))?;
        let variant = index.variant_id.as_ref().and_then(|vid| product.variants.iter().find(|v| &v.id == vid)).ok_or_else(|| EmbeddingError::UnknownVariant(index.variant_id.clone()))?;
        for (param_id, value) in &parameters {
            let domain = product.parameter_domains.iter().find(|d| &d.parameter_id == param_id);
            if let Some(domain) = domain {
                if !domain.allowed_values.is_empty() && !domain.allowed_values.contains(value) {
                    return Err(EmbeddingError::OutsideDomain(param_id.clone()));
                }
            }
        }
        let mut resolved_properties = product.static_properties.clone();
        resolved_properties.extend(variant.property_values.clone());
        Ok(BimEmbedding {
            selected_index_id: index_id.to_string(),
            frozen_parameters: parameters.into_iter().collect(),
            resolved_article_number: variant.article_number.clone(),
            resolved_geometry_id: variant.geometry_id.clone().or_else(|| catalogue.product_series.iter().find(|s| s.id == product.series_id).and_then(|s| s.geometry_id.clone())),
            resolved_properties,
            catalogue_provenance: catalogue.id.clone(),
            dictionary_provenance: catalogue.dictionary.clone(),
        })
    }

    pub fn validate_catalogue_structure(catalogue: &Catalogue) -> Vec<String> {
        let mut issues = Vec::new();
        if catalogue.products.is_empty() {
            issues.push("catalogue has no products".into());
        }
        let cyclic = composition_cycles(catalogue);
        for product in &catalogue.products {
            if catalogue.product_series.iter().all(|s| s.id != product.series_id) {
                issues.push(format!("product {} references unknown series {}", product.id, product.series_id));
            }
            if cyclic.contains(product.id.as_str()) {
                issues.push(format!("composition cycle at product {}", product.id));
            }
        }
        for def in &catalogue.property_definitions {
            if def.id.is_empty() {
                issues.push("empty property definition id".into());
            }
        }
        issues
    }
}
// #endregion Part1

// #region Part2
pub mod part_2 {
    use crate::part_libraries::*;
    use semio_s_artifact_norm_iso16757_model::part_2::*;

    /// 📐️ Controlled SpaceKind wire codes with en/de labels (Part 2 geometry spaces).
    pub const SPACE_KIND_ROWS: &[(&str, &str, &str)] = &[
        ("overall", "Overall space", "Gesamtraum"),
        ("operation", "Operating space", "Bedienraum"),
        ("access", "Access space", "Zugangsraum"),
        ("placementTransportation", "Placement and transport space", "Einbring- und Transportraum"),
        ("installation", "Installation space", "Montageraum"),
    ];

    pub fn substitute_parameters(node: &GeometryNode, values: &HashMap<String, f64>) -> GeometryNode {
        match node {
            GeometryNode::Primitive { kind, parameters } => {
                let mut resolved = IdMap::new();
                for (key, value) in parameters.iter() {
                    resolved.cold_insert(key.clone(), *values.get(key).unwrap_or(value));
                }
                GeometryNode::Primitive { kind: kind.clone(), parameters: resolved }
            }
            GeometryNode::Transform { translation, rotation_deg, child } => GeometryNode::Transform { translation: *translation, rotation_deg: *rotation_deg, child: Box::new(substitute_parameters(child, values)) },
            GeometryNode::Boolean { operator, children } => GeometryNode::Boolean { operator: *operator, children: children.iter().map(|c| substitute_parameters(c, values)).collect() },
            GeometryNode::Reference { geometry_id } => GeometryNode::Reference { geometry_id: geometry_id.clone() },
        }
    }

    /// 📦️ Exact world bounds with rotations applied (ISO 16757-2 7.1).
    pub fn evaluate_bounding_box(node: &GeometryNode, catalogue: &GeometryCatalogue) -> Result<BoundingBox, crate::solid_volume::SolidError> {
        crate::solid_volume::bounding_box(node, catalogue)
    }

    /// 🧊️ Solid volume with primitive closed forms, rigid transforms and boolean algebra (ISO 16757-2 7.1).
    pub fn evaluate_solid_volume(node: &GeometryNode, catalogue: &GeometryCatalogue) -> Result<crate::solid_volume::SolidVolume, crate::solid_volume::SolidError> {
        crate::solid_volume::solid_volume(node, catalogue)
    }

    /// 🕸️ What is wrong in the graph of a geometry object; every variant names the object where it lies.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum GraphIssue {
        SelfReference(String),
        Cycle(String),
        EmptyBinding(String),
    }

    impl GraphIssue {
        /// 🔖️ The code of the issue and the object where it lies, as the row id carries them.
        pub fn code(&self) -> (&'static str, &str) {
            match self {
                Self::SelfReference(id) => ("selfReference", id),
                Self::Cycle(id) => ("cycle", id),
                Self::EmptyBinding(id) => ("emptyBinding", id),
            }
        }

        /// 🗣️ The cause in English and German, as a part of a sentence.
        pub fn words(&self) -> (String, String) {
            match self {
                Self::SelfReference(id) => (format!("the object '{id}' refers to itself"), format!("das Objekt '{id}' verweist auf sich selbst")),
                Self::Cycle(id) => (format!("the references lead back to the object '{id}'"), format!("die Verweise führen auf das Objekt '{id}' zurück")),
                Self::EmptyBinding(id) => (format!("a parameter binding of the object '{id}' is empty"), format!("eine Parameterbindung des Objekts '{id}' ist leer")),
            }
        }
    }

    pub fn validate_geometry_graph(object: &GeometryObject, catalogue: &GeometryCatalogue, visited: &mut HashSet<String>) -> Vec<GraphIssue> {
        let mut issues = Vec::new();
        let mut entered = Vec::new();
        let mut current = Some(object);
        while let Some(object) = current.take() {
            if let Some(GeometryNode::Reference { geometry_id }) = &object.shape {
                if geometry_id == &object.id {
                    issues.push(GraphIssue::SelfReference(object.id.clone()));
                } else if entered.len() >= crate::solid_volume::MAX_SHAPE_DEPTH {
                } else if !visited.insert(geometry_id.clone()) {
                    issues.push(GraphIssue::Cycle(geometry_id.clone()));
                } else {
                    entered.push(geometry_id.clone());
                    current = catalogue.objects.get(geometry_id);
                }
            }
            if object.parameter_bindings.values().any(|binding| binding.is_empty()) {
                issues.push(GraphIssue::EmptyBinding(object.id.clone()));
            }
        }
        for id in entered {
            visited.remove(&id);
        }
        issues
    }

    pub fn project_step_entity(_object: &GeometryObject, bbox: BoundingBox) -> String {
        format!("#1=IFCCARTESIANPOINT(({:.3},{:.3},{:.3}));\n#2=IFCBOUNDINGBOX(#1,{:.3},{:.3},{:.3});", bbox.min[0], bbox.min[1], bbox.min[2], bbox.max[0] - bbox.min[0], bbox.max[1] - bbox.min[1], bbox.max[2] - bbox.min[2])
    }
}
// #endregion Part2

// #region Part4
pub mod part_4 {
    use crate::part_libraries::*;
    use semio_s_artifact_norm_iso16757_model::part_4::*;

    pub fn subtype_closure(dictionary: &Dictionary, subject_id: &str) -> HashSet<String> {
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        for rel in dictionary.relationships.iter().filter(|rel| rel.kind == RelationshipKind::IsSubtypeOf) {
            parents.entry(&rel.source_id).or_default().push(&rel.target_id);
        }
        let mut closure = HashSet::from([subject_id.to_string()]);
        let mut pending = vec![subject_id];
        while let Some(subject) = pending.pop() {
            for &parent in parents.get(subject).into_iter().flatten() {
                if closure.insert(parent.to_string()) {
                    pending.push(parent);
                }
            }
        }
        closure
    }

    pub fn detect_subtype_cycle(dictionary: &Dictionary) -> bool {
        let mut outgoing: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut incoming: HashMap<&str, usize> = HashMap::new();
        for r in dictionary.relationships.iter().filter(|r| r.kind == RelationshipKind::IsSubtypeOf) {
            outgoing.entry(&r.source_id).or_default().push(&r.target_id);
            incoming.entry(&r.source_id).or_default();
            *incoming.entry(&r.target_id).or_default() += 1;
        }
        let mut ready: Vec<_> = incoming.iter().filter_map(|(&subject, &count)| (count == 0).then_some(subject)).collect();
        let mut removed = 0;
        while let Some(subject) = ready.pop() {
            removed += 1;
            for &parent in outgoing.get(subject).into_iter().flatten() {
                let count = incoming.get_mut(parent).expect("every relationship endpoint was indexed");
                *count -= 1;
                if *count == 0 { ready.push(parent); }
            }
        }
        removed != incoming.len()
    }

    /// 🎛️ Whether `list` offers its values in the context of `subject_id`: without a context, for a named subject, or for a subtype of one.
    pub fn offers_values(list: &ControlledValueList, subject_id: &str, dictionary: &Dictionary) -> bool {
        let named = |id: &str| list.context_subject_ids.iter().any(|context| context == id);
        list.context_subject_ids.is_empty() || named(subject_id) || subtype_closure(dictionary, subject_id).iter().any(|id| named(id))
    }

    pub fn filter_controlled_values(list: &ControlledValueList, subject_id: &str, dictionary: &Dictionary) -> Vec<String> {
        if offers_values(list, subject_id, dictionary) { list.values.clone() } else { Vec::new() }
    }

    pub fn resolve_property<'a>(dictionary: &'a Dictionary, property_id: &str) -> Option<&'a DictionaryProperty> {
        dictionary.properties.iter().find(|p| p.id == property_id)
    }

    /// 🔚️ One end of a dictionary relationship.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum RelationshipEnd {
        Source,
        Target,
    }

    /// 🌳️ What is wrong in the relationships of a dictionary.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum DictionaryIssue {
        SubtypeCycle,
        Cardinality { relationship: String },
        UnknownSubject { relationship: String, end: RelationshipEnd, subject: String },
    }

    impl DictionaryIssue {
        /// 🔖️ The code of the issue with the relationship it lies in, as the row id carries it.
        pub fn code(&self) -> String {
            match self {
                Self::SubtypeCycle => "subtypeCycle".into(),
                Self::Cardinality { relationship } => format!("cardinality.{relationship}"),
                Self::UnknownSubject { relationship, end: RelationshipEnd::Source, .. } => format!("unknownSource.{relationship}"),
                Self::UnknownSubject { relationship, end: RelationshipEnd::Target, .. } => format!("unknownTarget.{relationship}"),
            }
        }

        /// 🗣️ The cause in English and German, as a part of a sentence.
        pub fn words(&self) -> (String, String) {
            match self {
                Self::SubtypeCycle => ("the subtype relationships lead back to their start".into(), "die Untertypbeziehungen führen auf ihren Anfang zurück".into()),
                Self::Cardinality { relationship } => (format!("the cardinality of the relationship '{relationship}' does not allow its one target"), format!("die Kardinalität der Beziehung '{relationship}' lässt ihr eines Ziel nicht zu")),
                Self::UnknownSubject { relationship, end: RelationshipEnd::Source, subject } => (format!("the relationship '{relationship}' starts at the unknown subject '{subject}'"), format!("die Beziehung '{relationship}' beginnt beim unbekannten Subjekt '{subject}'")),
                Self::UnknownSubject { relationship, end: RelationshipEnd::Target, subject } => (format!("the relationship '{relationship}' leads to the unknown subject '{subject}'"), format!("die Beziehung '{relationship}' führt zum unbekannten Subjekt '{subject}'")),
            }
        }
    }

    pub fn validate_dictionary(dictionary: &Dictionary) -> Vec<DictionaryIssue> {
        let mut issues = Vec::new();
        if detect_subtype_cycle(dictionary) {
            issues.push(DictionaryIssue::SubtypeCycle);
        }
        let subjects: HashSet<&str> = dictionary.subjects.iter().map(|subject| subject.id.as_str()).collect();
        for rel in &dictionary.relationships {
            if (rel.kind == RelationshipKind::HasPart || rel.kind == RelationshipKind::HasBlock) && !rel.cardinality.satisfies(1) && rel.cardinality.min > 0 {
                issues.push(DictionaryIssue::Cardinality { relationship: rel.id.clone() });
            }
            let ends = [(RelationshipEnd::Source, &rel.source_id), (RelationshipEnd::Target, &rel.target_id)];
            issues.extend(ends.into_iter().filter(|(_, id)| !subjects.contains(id.as_str())).map(|(end, id)| DictionaryIssue::UnknownSubject { relationship: rel.id.clone(), end, subject: id.clone() }));
        }
        issues
    }

    pub fn to_iso12006_mappings(dictionary: &Dictionary) -> Vec<Iso12006Mapping> {
        dictionary.subjects.iter().map(|subject| Iso12006Mapping { dictionary_object_id: subject.id.clone(), iso12006_uri: format!("iso12006://subject/{}", subject.id), object_kind: format!("{:?}", subject.kind) }).collect()
    }
}
// #endregion Part4

#[path = "🏛️ifc/🦀️.rs"]
mod ifc_library;

// #region Part5
pub mod part_5 {
    use crate::part_libraries::*;
    use semio_s_artifact_norm_iso16757_model::part_5::*;
    use std::time::{Duration, Instant};

    /// 🔄 ISO 16757-5 edition profile wire codes with en/de labels.
    pub const EDITION_PROFILE_ROWS: &[(&str, &str, &str)] = &[
        ("fullPublished", "Full published edition", "Vollständig veröffentlichte Ausgabe"),
        ("part1_2015", "Part 1 (2015)", "Teil 1 (2015)"),
        ("part2_2016", "Part 2 (2016)", "Teil 2 (2016)"),
        ("part4_2025", "Part 4 (2025)", "Teil 4 (2025)"),
        ("part5_2025", "Part 5 (2025)", "Teil 5 (2025)"),
    ];

    /// 🔄 Exchange process stages with en/de labels.
    pub const EXCHANGE_PROCESS_ROWS: &[(&str, &str, &str)] = &[
        ("createFromDictionary", "Create from dictionary", "Aus Merkmalsverzeichnis erstellen"),
        ("provideCatalogue", "Provide catalogue", "Katalog bereitstellen"),
        ("determineProduct", "Determine product", "Produkt bestimmen"),
        ("integrateIntoSystem", "Integrate into system", "In System einbinden"),
        ("exchangeSystemModel", "Exchange system model", "Systemmodell austauschen"),
    ];

    /// 🚧️ The highest script limits this application runs with; higher entries are held at these. ISO 16757-5 is not known to give any.
    pub const SCRIPT_CEILING: ScriptLimits = ScriptLimits { max_steps: 1_000_000, max_recursion: 1_000, timeout_ms: 10_000 };

    /// 🚧️ The longest script source this application runs, in bytes.
    pub const MAX_SCRIPT_BYTES: usize = 10_000;

    /// 🚧️ Whether a script stopped at a limit of this application rather than at one the document entered.
    pub fn stopped_by_ceiling(error: &ScriptError, limits: ScriptLimits) -> bool {
        match error {
            ScriptError::StepLimit(_) => limits.max_steps > SCRIPT_CEILING.max_steps,
            ScriptError::RecursionLimit(_) => limits.max_recursion > SCRIPT_CEILING.max_recursion,
            ScriptError::Timeout(_) => limits.timeout_ms > SCRIPT_CEILING.timeout_ms,
            ScriptError::TooLong(_) | ScriptError::ForbiddenConstruct | ScriptError::DivisionByZero | ScriptError::InvalidExpression(_) | ScriptError::MissingInput(_) => false,
        }
    }

    /// 🚫️ The names of file, network and import calls this application refuses in a script.
    pub const REFUSED_NAMES: [&str; 4] = ["fetch", "fs", "import", "require"];

    /// 🚫️ Whether a whole word of `source` is a refused name, also behind a dot or in quotes; `offset` or `prefetch` only contain one. This gives the user the reason early: [`DefaultScriptRuntime`] calculates and has no calls, so it reaches no file or network without this check either.
    pub fn names_refused_call(source: &str) -> bool {
        source.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| REFUSED_NAMES.contains(&word))
    }

    /// 🧮️ Sandboxed calculation runtime (constrained numeric expressions).
    pub trait ScriptRuntime {
        fn execute(&self, source: &str, inputs: &HashMap<String, f64>, limits: ScriptLimits) -> Result<ScriptResult, ScriptError>;
    }

    /// 🔢️ Default deterministic script runtime.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct DefaultScriptRuntime;

    impl ScriptRuntime for DefaultScriptRuntime {
        fn execute(&self, source: &str, inputs: &HashMap<String, f64>, limits: ScriptLimits) -> Result<ScriptResult, ScriptError> {
            let trimmed = source.trim();
            if names_refused_call(trimmed) {
                return Err(ScriptError::ForbiddenConstruct);
            }
            if source.len() > MAX_SCRIPT_BYTES {
                return Err(ScriptError::TooLong(MAX_SCRIPT_BYTES));
            }
            let held = ScriptLimits { max_steps: limits.max_steps.min(SCRIPT_CEILING.max_steps), max_recursion: limits.max_recursion.min(SCRIPT_CEILING.max_recursion), timeout_ms: limits.timeout_ms.min(SCRIPT_CEILING.timeout_ms) };
            let result = eval_expression(trimmed, inputs, held)?;
            Ok(ScriptResult { value: result, diagnostics: Vec::new() })
        }
    }

    /// 🧮️ The value of an expression, worked off a list instead of the call stack, so that nesting costs no stack. `limits` count expressions, their nesting and milliseconds.
    fn eval_expression(source: &str, inputs: &HashMap<String, f64>, limits: ScriptLimits) -> Result<f64, ScriptError> {
        enum Work<'a> { Evaluate(&'a str, u32), Apply(&'static str) }
        let (started, mut steps) = (Instant::now(), limits.max_steps);
        let (mut work, mut values) = (vec![Work::Evaluate(source, 0)], Vec::new());
        while let Some(next) = work.pop() {
            let (expr, depth) = match next {
                Work::Evaluate(expr, depth) => (expr.trim(), depth),
                Work::Apply(operation) => {
                    let (right, left) = (values.pop().expect("a right value"), values.pop().expect("a left value"));
                    values.push(apply_operation(operation, left, right)?);
                    continue;
                }
            };
            if started.elapsed() > Duration::from_millis(limits.timeout_ms) {
                return Err(ScriptError::Timeout(limits.timeout_ms));
            }
            if depth > limits.max_recursion {
                return Err(ScriptError::RecursionLimit(limits.max_recursion));
            }
            steps = steps.checked_sub(1).ok_or(ScriptError::StepLimit(limits.max_steps))?;
            if let Some(value) = expr.parse().ok().or_else(|| inputs.get(expr).copied()) {
                values.push(value);
            } else if let Some((operation, (left, right))) = ["+", "-", "*", "/"].into_iter().find_map(|operation| Some((operation, split_binary(expr, operation)?))) {
                work.extend([Work::Apply(operation), Work::Evaluate(right, depth + 1), Work::Evaluate(left, depth + 1)]);
            } else if let Some(inner) = expr.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
                work.push(Work::Evaluate(inner, depth + 1));
            } else {
                return Err(ScriptError::InvalidExpression(expr.into()));
            }
        }
        Ok(values.pop().expect("the value of the source"))
    }

    fn apply_operation(operation: &str, left: f64, right: f64) -> Result<f64, ScriptError> {
        match operation {
            "+" => Ok(left + right),
            "-" => Ok(left - right),
            "*" => Ok(left * right),
            _ if right.abs() < f64::EPSILON => Err(ScriptError::DivisionByZero),
            _ => Ok(left / right),
        }
    }

    fn split_binary<'a>(expr: &'a str, operation: &str) -> Option<(&'a str, &'a str)> {
        let mut depth = 0i32;
        for (idx, ch) in expr.char_indices().rev() {
            if ch == ')' {
                depth += 1;
            } else if ch == '(' {
                depth -= 1;
            } else if depth == 0 && expr[idx..].starts_with(operation) {
                let left = expr[..idx].trim();
                let right = expr[idx + operation.len()..].trim();
                if !left.is_empty() && !right.is_empty() {
                    return Some((left, right));
                }
            }
        }
        None
    }

    fn catalogue_value_as_str(value: &CatalogueValue) -> Option<String> {
        match value {
            CatalogueValue::Text { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Identifier { value } => Some(value.clone()),
            CatalogueValue::Decimal { value } => Some(value.to_string()),
            CatalogueValue::Integer { value } => Some(value.to_string()),
            _ => None,
        }
    }

    /// 🚫️ Why a rule gives no part number.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum PartNumberError {
        MissingOutput(String),
        NoMatchingRow,
        Ambiguous(String, String),
        NotWhole(String),
        Script(ScriptError),
    }

    impl PartNumberError {
        /// 🗣️ The cause in English and German, as a part of a sentence.
        pub fn words(&self) -> (String, String) {
            match self {
                Self::MissingOutput(column) => (format!("the matching row has no column '{column}'"), format!("die passende Zeile hat keine Spalte '{column}'")),
                Self::NoMatchingRow => ("no row of the table matches the inputs".into(), "keine Zeile der Tabelle passt zu den Eingaben".into()),
                Self::Ambiguous(first, other) => (format!("two rows of the table match the inputs and give '{first}' and '{other}'"), format!("zwei Zeilen der Tabelle passen zu den Eingaben und ergeben '{first}' und '{other}'")),
                Self::NotWhole(value) => (format!("the script gives {value}, which is not a whole number"), format!("das Skript ergibt {}, das ist keine ganze Zahl", semio_s_plugin_norm_compliance::german_number(value))),
                Self::Script(error) => error.words(),
            }
        }
    }

    /// 🔢️ The digits of a script result; only the representation error of binary numbers (1.1 * 10) is removed, a real fraction is an error.
    pub fn whole_part_number(value: f64) -> Result<String, PartNumberError> {
        let whole = value.round();
        if (value - whole).abs() <= 8.0 * f64::EPSILON * value.abs().max(1.0) { Ok(format!("{whole:.0}")) } else { Err(PartNumberError::NotWhole(value.to_string())) }
    }

    // 🔀️ O1 de-dyn: `ScriptRuntime` has exactly one impl (`DefaultScriptRuntime`) — the trait object is
    // deleted in favor of the concrete type (an enum of one is worse than none, R11).
    pub fn calculate_part_number(rule: &PartNumberRule, inputs: &IdMap<CatalogueValue>, runtime: &DefaultScriptRuntime) -> Result<String, PartNumberError> {
        match rule {
            PartNumberRule::Literal { value } => Ok(value.clone()),
            PartNumberRule::Table { rows, output_column } => {
                let mut found: Option<&String> = None;
                for row in rows {
                    let mut matches = true;
                    for (key, expected) in row.iter().filter(|(k, _)| *k != output_column) {
                        let actual = inputs.get(key).and_then(catalogue_value_as_str);
                        if actual.as_deref() != Some(expected.as_str()) {
                            matches = false;
                            break;
                        }
                    }
                    if matches {
                        let number = row.get(output_column).ok_or_else(|| PartNumberError::MissingOutput(output_column.clone()))?;
                        if let Some(first) = found.filter(|first| *first != number) {
                            return Err(PartNumberError::Ambiguous(first.clone(), number.clone()));
                        }
                        found = Some(number);
                    }
                }
                found.cloned().ok_or(PartNumberError::NoMatchingRow)
            }
            PartNumberRule::Script { source, .. } => {
                let numeric: HashMap<String, f64> = inputs
                    .iter()
                    .filter_map(|(k, v)| match v {
                        CatalogueValue::Decimal { value } => Some((k.clone(), *value)),
                        CatalogueValue::Integer { value } => Some((k.clone(), *value as f64)),
                        _ => None,
                    })
                    .collect();
                let result = runtime.execute(source, &numeric, ScriptLimits::default()).map_err(PartNumberError::Script)?;
                whole_part_number(result.value)
            }
        }
    }

    pub use super::ifc_library::{IFC_IDENTIFIER_BYTES, IFC_TEXT_BYTES, IfcByteProgress, IfcCatalogueIndex, IfcCatalogueOrders, IfcCatalogueSource, IfcCatalogueWalk, IfcExportJob, IfcExportPhase, IfcExportProgress, IfcIndexProgress, IfcLibraryError, IfcNote, IfcNotice, IfcOrder, IfcOutputCursor, IfcProjection, IfcProjectionPhase, IfcProjectionProgress, IfcStepWriter, export_ifc_step, ifc_notices};

}
// #endregion Part5

//#endregion 🔖️ComplianceHelpers

//#region 🧪️ComplianceTests
#[cfg(test)]
#[path = "../../../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;
//#endregion 🧪️ComplianceTests
