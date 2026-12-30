//! 🧰️ Scene kit: the entity builder, the utilisation bindings from the report, layers, legends and the entity-kind registry of the DIN 4108 scene.

use super::scene::*;
pub(crate) use super::scene::projection_kit::{self, base_id, loc, v3, add, mul, unit, along, member_frame, entity_ref, tone_of, utilisation_words, polyline};
use super::scene::projection::{Fragment, Part};
use super::{model, norm};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const LAYER_ELEMENTS: &str = "elements";
pub(crate) const LAYER_ZONES: &str = "zones";
pub(crate) const LAYER_BRIDGES: &str = "bridges";
pub(crate) const LAYER_ANNOTATIONS: &str = "annotations";

const LAYERS: [(&str, &str, &str); 4] = [
    (LAYER_ELEMENTS, "Envelope elements", "Hüllflächenbauteile"),
    (LAYER_ZONES, "Thermal zones", "Thermische Zonen"),
    (LAYER_BRIDGES, "Thermal bridges", "Wärmebrücken"),
    (LAYER_ANNOTATIONS, "Annotations", "Beschriftungen"),
];

/// 🏷️ One entity kind of the DIN 4108 outliner, interaction domain and insert palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityKindSpec {
    pub id: &'static str,
    pub collection: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
    pub icon: &'static str,
    pub scene_kind: EntityKind,
}

const fn kind(id: &'static str, collection: &'static str, label_en: &'static str, label_de: &'static str, icon: &'static str, scene_kind: EntityKind) -> EntityKindSpec {
    EntityKindSpec { id, collection, label_en, label_de, icon, scene_kind }
}

/// 🏷️ The single registry of DIN 4108 entity kinds, in outliner order.
pub const ENTITY_KINDS: &[EntityKindSpec] = &[
    kind("element", "elements", "Envelope element", "Hüllflächenbauteil", "layers", EntityKind::Solid),
    kind("zone", "zones", "Thermal zone", "Thermische Zone", "home", EntityKind::Solid),
    kind("thermalBridge", "thermalBridges", "Thermal bridge", "Wärmebrücke", "minus", EntityKind::Member),
];

fn rows_of(d: &model::Din4108Snapshot) -> [(&'static str, Vec<&str>); 3] {
    [
        ("elements", d.elements.iter().map(|e| e.id.as_str()).collect()),
        ("zones", d.zones.iter().map(|e| e.id.as_str()).collect()),
        ("thermalBridges", d.thermal_bridges.iter().map(|e| e.id.as_str()).collect()),
    ]
}

/// 🧭️ The registry row owning an entity id, searching every collection of the document.
pub fn entity_kind_of(document: &model::Din4108Snapshot, id: &str) -> Option<&'static EntityKindSpec> {
    let base = base_id(id);
    rows_of(document).iter().find(|(_, ids)| ids.contains(&base)).and_then(|(collection, _)| ENTITY_KINDS.iter().find(|k| k.collection == *collection))
}

/// 🆔️ Every document entity in outliner order: the canonical order of the scene.
pub fn entities_of(document: &model::Din4108Snapshot) -> Vec<EntityRef> {
    rows_of(document).iter().flat_map(|(collection, ids)| ENTITY_KINDS.iter().find(|k| k.collection == *collection).into_iter().flat_map(move |k| ids.iter().map(move |id| entity_ref(k.scene_kind, id, collection)))).collect()
}

/// 🔗️ The entities a projection of `id` reads besides itself: a zone reads the elements that bound it, an element its zone, and the thermal bridges feed the U' of every element.
pub fn entity_dependencies(document: &model::Din4108Snapshot, id: &str) -> Vec<String> {
    let base = base_id(id);
    let mut out: Vec<String> = Vec::new();
    if let Some(zone) = document.zones.iter().find(|z| z.id == base) {
        out.extend(document.elements.iter().filter(|e| e.zone_id == zone.id).map(|e| e.id.clone()));
    }
    if let Some(element) = document.elements.iter().find(|e| e.id == base) {
        out.push(element.zone_id.clone());
        out.extend(document.thermal_bridges.iter().map(|b| b.id.clone()));
    }
    if document.thermal_bridges.iter().any(|b| b.id == base) {
        out.extend(document.elements.iter().map(|e| e.id.clone()));
    }
    out.retain(|other| other != base && rows_of(document).iter().any(|(_, ids)| ids.contains(&other.as_str())));
    out.sort();
    out.dedup();
    out
}

/// 🧭️ The check families that belong to the building as a whole (airtightness, bridge equivalence, reference integrity, missing envelope rows).
pub const DOCUMENT_CHECKS: &[&str] = &["din4108-7.", "din4108-bb2.", "din4108.integrity.", "din4108-2.summer.none", "din4108-2.table3.none"];

/// 🧭️ Where a check leads: to one drawn document row, to a design case, which has no body in the scene and opens in the properties, or to the global badge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckRoute {
    Entity(String),
    Case(String),
    Document,
}

/// 🧭️ The document row that owns `check`: the row its subject names; `None` for a document-level check.
pub fn owner_entity(document: &model::Din4108Snapshot, check: &norm::CheckResult) -> Option<String> {
    let subject = base_id(&check.subject.entity_id);
    (!subject.is_empty() && entity_kind_of(document, subject).is_some()).then(|| subject.to_owned())
}

/// 🧭️ The route of `check`: its owner row, else its design case, else the document when it sits in a document-level family; `None` is a check that leads nowhere, which the routing law forbids.
pub fn route_of(document: &model::Din4108Snapshot, check: &norm::CheckResult) -> Option<CheckRoute> {
    let case = || document.cases.iter().find(|case| case.id == base_id(&check.subject.entity_id)).map(|case| CheckRoute::Case(case.id.clone()));
    owner_entity(document, check).map(CheckRoute::Entity).or_else(case).or_else(|| DOCUMENT_CHECKS.iter().any(|p| check.id.starts_with(p)).then_some(CheckRoute::Document))
}

/// 🎯️ The row to select and frame for the check `check_id` of `report`, resolved through [`owner_entity`].
pub fn focus_of_outcome(document: &model::Din4108Snapshot, report: &norm::CheckReport, check_id: &str) -> Option<String> {
    projection_kit::check_with(report, check_id).and_then(|check| owner_entity(document, check))
}

/// 📶️ The governing binding among the checks owned by any of the rows `ids`.
pub fn binding(document: &model::Din4108Snapshot, report: &norm::CheckReport, ids: &[&str]) -> Option<UtilisationBinding> {
    projection_kit::governing_where(report, |check| {
        ids.contains(&base_id(&check.subject.entity_id)) && owner_entity(document, check).is_some()
    })
        .map(projection_kit::binding_of_check)
}

/// 📇️ The governing check per document row and the first check for each clause lookup.
pub(crate) struct CheckBindings<'a> {
    governing: BTreeMap<&'a str, &'a norm::CheckResult>,
    by_id: BTreeMap<&'a str, &'a norm::CheckResult>,
}

impl<'a> CheckBindings<'a> {
    pub(crate) fn new(document: &model::Din4108Snapshot, report: &'a norm::CheckReport) -> Self {
        let owners: BTreeSet<_> = rows_of(document).into_iter().flat_map(|(_, ids)| ids).collect();
        let governing = projection_kit::worst_by_owner_with(report, |subject| {
            let owner = base_id(subject);
            owners.contains(owner).then_some(owner)
        });
        let mut by_id = BTreeMap::new();
        for check in &report.checks {
            by_id.entry(check.id.as_str()).or_insert(check);
        }
        Self { governing, by_id }
    }

    pub(crate) fn binding(&self, id: &str) -> Option<UtilisationBinding> {
        self.governing.get(id).map(|check| projection_kit::binding_of_check(check))
    }

    pub(crate) fn clause(&self, check_id: &str) -> Option<ClauseId> {
        self.by_id.get(check_id).map(|check| ClauseId {
            family: check.clause.family.clone(),
            part: check.clause.part.clone(),
            section: check.clause.section.clone(),
        })
    }
}

/// 🧱️ Everything one scene entity needs before sealing.
pub(crate) struct Spec {
    pub kind: EntityKind,
    pub id: String,
    pub collection: &'static str,
    pub geometry: Geometry,
    pub role: MaterialRole,
    pub binding: Option<UtilisationBinding>,
    pub name: LocalizedCopy,
    pub detail: LocalizedCopy,
    pub layer: &'static str,
    pub handles: Vec<String>,
}

impl Spec {
    pub(crate) fn build(self) -> SceneEntity {
        let (more_en, more_de) = utilisation_words(&self.binding);
        let failing = self.binding.as_ref().is_some_and(|b| b.status == scene::CheckStatus::Fail);
        SceneEntity {
            entity: entity_ref(self.kind, &self.id, self.collection),
            geometry: self.geometry,
            appearance: Appearance {
                role: self.role,
                channel: if self.binding.is_some() { ColourChannel::Utilisation } else { ColourChannel::Role },
                style: if failing { StyleState::Error } else { StyleState::Normal },
                opacity: 1.0,
                hatch: failing.then_some(Hatch::Diagonal),
                deformation: None,
            },
            utilisation: self.binding,
            label: Some(self.name.clone()),
            accessible_name: self.name,
            accessible_detail: LocalizedCopy::new(format!("{}{more_en}", self.detail.en), format!("{}{more_de}", self.detail.de)),
            layer: self.layer.to_string(),
            pick: PickPolicy::Whole,
            handles: self.handles,
            content_hash: String::new(),
        }
        .sealed()
    }
}

#[derive(Clone, Default)]
enum Scope {
    #[default]
    All,
    Entity(String),
    Global,
}

/// 📥️ Append-only scene accumulator of one projection part: entities in document order, owned annotations and the points that bound the part.
#[derive(Default)]
pub(crate) struct Out {
    pub entities: Vec<SceneEntity>,
    pub annotations: Vec<Annotation>,
    owners: Vec<Ownership>,
    points: Vec<Vec3>,
    scope: Scope,
    owner: Option<EntityRef>,
}

impl Out {
    /// 🎯️ An accumulator that keeps only what belongs to `part`.
    pub(crate) fn scoped(part: Part<'_>) -> Self {
        let scope = match part {
            Part::All => Scope::All,
            Part::Entity(id) => Scope::Entity(id.to_owned()),
            Part::Global => Scope::Global,
        };
        Self { scope, ..Self::default() }
    }

    fn part(&self) -> Part<'_> {
        match &self.scope {
            Scope::All => Part::All,
            Scope::Entity(id) => Part::Entity(id),
            Scope::Global => Part::Global,
        }
    }

    pub(crate) fn wants(&self, id: &str) -> bool {
        self.part().wants(id)
    }

    pub(crate) fn push(&mut self, spec: Spec, points: &[Vec3]) {
        self.owner = Some(entity_ref(spec.kind, base_id(&spec.id), spec.collection));
        if !self.wants(&spec.id) {
            return;
        }
        self.points.extend_from_slice(points);
        self.entities.push(spec.build());
    }

    pub(crate) fn annotate(&mut self, annotation: Annotation, anchor: &Vec3) {
        if !self.part().keeps(self.owner.as_ref().map(|o| o.id.as_str())) {
            return;
        }
        if let Some(owner) = &self.owner {
            self.owners.push(Ownership { kind: OwnedKind::Annotation, id: annotation.id().to_owned(), owner: owner.clone() });
        }
        self.points.push(anchor.clone());
        self.annotations.push(annotation);
    }

    pub(crate) fn into_fragment(self) -> Fragment {
        let bounds = Aabb::of_points(&self.points);
        Fragment { entities: self.entities, annotations: self.annotations, legends: Vec::new(), layers: Vec::new(), tracks: Vec::new(), owners: self.owners, bounds }
    }
}

/// 🏁️ The global parts of the merged scene: used layers, the utilisation and role legends and the description.
pub(crate) fn finish(scene: &mut StructuralScene, description: LocalizedCopy) {
    let used = projection_kit::legends::used_layers(&scene.entities, &scene.annotations, LAYER_ANNOTATIONS);
    let roles = role_legend(&scene.entities);
    scene.layers = projection_kit::legends::layers(&LAYERS, &used, &[]);
    scene.legends = vec![
        projection_kit::legends::utilisation_legend(loc("Utilisation", "Ausnutzung")),
        Legend { id: "roles".into(), title: loc("Building materials", "Baustoffe"), scale: LegendScale::Roles { entries: roles } },
    ];
    scene.description = description;
}

fn role_legend(entities: &[SceneEntity]) -> Vec<LegendRole> {
    projection_kit::legends::role_legend(entities, |role| {
        let label = match role {
            MaterialRole::Neutral => ("Insulation and others", "Dämmung und Sonstiges"),
            MaterialRole::Concrete => ("Concrete and screed", "Beton und Estrich"),
            MaterialRole::Masonry => ("Masonry, plaster and render", "Mauerwerk, Putz und Verputz"),
            MaterialRole::Timber => ("Timber", "Holz"),
            MaterialRole::Glass => ("Glass", "Glas"),
            MaterialRole::Steel => ("Metal", "Metall"),
            _ => return None,
        };
        Some((label, role.clone()))
    })
}
