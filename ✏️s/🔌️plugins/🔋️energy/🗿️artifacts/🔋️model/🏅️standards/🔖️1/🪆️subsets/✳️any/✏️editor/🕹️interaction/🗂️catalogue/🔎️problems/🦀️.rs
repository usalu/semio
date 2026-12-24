//! 🔎️ Live model problems: the rules of `Model::validate` plus the reference and bound rules the mutation schemas
//! declare, each naming the row it concerns in both authored languages.

use super::*;
use std::collections::{BTreeSet, HashMap};

/// 🚨️ One problem of the model and the target id of the row that carries it (empty: the model itself).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub target: String,
    pub en: String,
    pub de: String,
}

struct Scan<'v, 'a> {
    view: &'v EnergyModelView<'a>,
    known: HashMap<String, BTreeSet<u32>>,
    found: Vec<Problem>,
}

impl Scan<'_, '_> {
    fn known(&mut self, kind: &str) -> Option<&BTreeSet<u32>> {
        if !families().iter().any(|family| accepts(kind, family)) {
            return None;
        }
        let view = self.view;
        Some(self.known.entry(kind.to_string()).or_insert_with(|| families().iter().filter(|family| accepts(kind, family)).flat_map(|family| ids(view, &family.family)).collect()))
    }

    fn missing(&mut self, kinds: &[String], value: &DslValue) -> Option<u32> {
        let id = value.as_u64()? as u32;
        let mut checked = false;
        for kind in kinds {
            if let Some(known) = self.known(kind) {
                checked = true;
                if known.contains(&id) {
                    return None;
                }
            }
        }
        checked.then_some(id)
    }

    fn add(&mut self, target: &str, en: String, de: String) {
        self.found.push(Problem { target: target.to_string(), en, de });
    }
}

fn number(row: &[(String, DslValue)], field: &str) -> f64 {
    value_of(row, field).and_then(DslValue::as_f64).unwrap_or(0.0)
}

fn list<'a>(row: &'a [(String, DslValue)], field: &str) -> &'a [DslValue] {
    value_of(row, field).and_then(DslValue::as_array).unwrap_or(&[])
}

fn points(row: &[(String, DslValue)]) -> Vec<[f64; 3]> {
    list(row, "vertices_m").iter().filter_map(|point| {
        let point = point.as_array()?;
        Some([point.first()?.as_f64()?, point.get(1)?.as_f64()?, point.get(2)?.as_f64()?])
    }).collect()
}

fn title_both(view: &EnergyModelView<'_>, family: &Family, row: &[(String, DslValue)], index: usize) -> (String, String) {
    (title(view, family, row, index, Locale::En), title(view, family, row, index, Locale::De))
}

fn bounds(scan: &mut Scan<'_, '_>, family: &Family, row: &[(String, DslValue)], target: &str, names: &(String, String)) {
    let Some(leaf) = create_leaf(&family.family) else { return };
    for (field, value) in row {
        let Some(input) = leaf.input(&camel(field)) else { continue };
        let Some(value) = value.as_f64().filter(|_| input.references.is_empty() && matches!(input.ty, InputType::Number | InputType::Integer)) else { continue };
        if value == 0.0 && family.zero_allowed.as_ref().is_some_and(|fields| fields.contains(field)) {
            continue;
        }
        let below = input.minimum.is_some_and(|(bound, exclusive)| value < bound || (exclusive && value == bound));
        let above = input.maximum.is_some_and(|(bound, exclusive)| value > bound || (exclusive && value == bound));
        if !below && !above {
            continue;
        }
        let (bound, exclusive) = if below { input.minimum.unwrap_or_default() } else { input.maximum.unwrap_or_default() };
        let (en, de) = match (below, exclusive) {
            (true, true) => ("greater than", "größer als"),
            (true, false) => ("at least", "mindestens"),
            (false, true) => ("less than", "kleiner als"),
            (false, false) => ("at most", "höchstens"),
        };
        let shown = bound * input.factor;
        scan.add(target, format!("{}: {} must be {en} {shown}.", names.0, input.label.en), format!("{}: {} muss {de} {shown} sein.", names.1, input.label.de));
    }
}

fn references(scan: &mut Scan<'_, '_>, family: &Family, row: &[(String, DslValue)], target: &str, names: &(String, String)) {
    for (field, value) in row {
        if field == "id" {
            continue;
        }
        let kinds = reference_kinds(&family.family, field);
        if kinds.is_empty() {
            continue;
        }
        let dangling: Vec<u32> = match value {
            DslValue::Array(values) => values.iter().filter_map(|value| scan.missing(&kinds, value.get("daily_schedule_id").unwrap_or(value))).collect(),
            value => scan.missing(&kinds, value).into_iter().collect(),
        };
        let label = create_leaf(&family.family).and_then(|leaf| leaf.input(&camel(field))).map(|input| input.label.clone()).unwrap_or_else(|| Text { en: field.clone(), de: field.clone() });
        for id in dangling {
            scan.add(target, format!("{}: {} names {id}, which does not exist.", names.0, label.en), format!("{}: {} verweist auf {id}, was es nicht gibt.", names.1, label.de));
        }
    }
}

fn rules(scan: &mut Scan<'_, '_>, family: &Family, row: &[(String, DslValue)], target: &str, names: &(String, String)) {
    let view = scan.view;
    match family.family.as_str() {
        "surfaces" if list(row, "vertices_m").len() < 3 => scan.add(target, format!("{}: a surface needs at least three corners.", names.0), format!("{}: eine Fläche braucht mindestens drei Eckpunkte.", names.1)),
        "fenestrations" => {
            let corners = points(row);
            if corners.is_empty() {
                return;
            }
            if corners.len() < 3 {
                scan.add(target, format!("{}: a window outline needs at least three corners.", names.0), format!("{}: ein Fensterumriss braucht mindestens drei Eckpunkte.", names.1));
                return;
            }
            let host = number(row, "surface_id") as u32;
            let host = view.surfaces.iter().position(|surface| surface.id.0 == host).and_then(|index| super::row(view, "surfaces", index));
            if host.is_some_and(|host| !geometry::polygon_lies_on_plane(&corners, &points(&host), crate::model::FENESTRATION_PLANE_TOLERANCE_M)) {
                scan.add(target, format!("{}: the window outline is not in the plane of its surface.", names.0), format!("{}: der Fensterumriss liegt nicht in der Ebene seiner Fläche.", names.1));
            }
        }
        "constructions" => {
            let layers: Vec<u32> = list(row, "layer_material_ids").iter().filter_map(DslValue::as_u64).map(|id| id as u32).collect();
            if layers.is_empty() {
                scan.add(target, format!("{}: the construction has no layers.", names.0), format!("{}: die Konstruktion hat keine Schichten.", names.1));
                return;
            }
            let panes: BTreeSet<u32> = ids(view, "glazing_materials").collect();
            let gaps: BTreeSet<u32> = ids(view, "gas_materials").collect();
            let id = number(row, "id") as u32;
            let glazed = view.fenestrations.iter().any(|window| window.glazing_construction_id.get().is_some_and(|other| other.0 == id)) || layers.iter().all(|layer| panes.contains(layer) || gaps.contains(layer));
            if glazed {
                let alternates = layers.iter().enumerate().all(|(at, layer)| if at % 2 == 0 { panes.contains(layer) } else { gaps.contains(layer) });
                if !alternates || layers.len() % 2 == 0 || layers.len() > 2 * crate::model::MAX_PANES - 1 {
                    let most = crate::model::MAX_PANES;
                    scan.add(target, format!("{}: glazing alternates one to {most} panes with gas gaps.", names.0), format!("{}: eine Verglasung wechselt zwischen einer bis {most} Scheiben und Gasfüllungen.", names.1));
                }
            } else {
                let opaque: BTreeSet<u32> = ids(view, "materials").collect();
                if layers.iter().any(|layer| !opaque.contains(layer) && (panes.contains(layer) || gaps.contains(layer))) {
                    scan.add(target, format!("{}: an opaque construction cannot mix in glazing layers.", names.0), format!("{}: eine opake Konstruktion darf keine Verglasungsschichten enthalten.", names.1));
                }
            }
        }
        "glazing_materials" => {
            let transmitted = number(row, "solar_transmittance");
            if transmitted + number(row, "solar_reflectance_front") > 1.0 || transmitted + number(row, "solar_reflectance_back") > 1.0 {
                scan.add(target, format!("{}: solar transmittance plus reflectance exceeds 1.", names.0), format!("{}: solarer Transmissionsgrad plus Reflexionsgrad übersteigt 1.", names.1));
            }
        }
        _ => {}
    }
}

/// 🩺️ Every problem of the model, in the order of the family table.
pub fn problems(view: &EnergyModelView<'_>) -> Vec<Problem> {
    let mut scan = Scan { view, known: HashMap::new(), found: Vec::new() };
    if view.zones.len() == 0 {
        scan.add("", "The model has no zone.".into(), "Das Modell hat keine Zone.".into());
    }
    let mut zone_names = BTreeSet::new();
    for family in families() {
        for index in 0..count(view, &family.family) {
            let Some(row) = row(view, &family.family, index) else { continue };
            let target = target_id(family, &row, index);
            let names = title_both(view, family, &row, index);
            if family.family == "zones" && !zone_names.insert(names.0.clone()) {
                scan.add(&target, format!("{}: another zone has the same name.", names.0), format!("{}: eine andere Zone hat denselben Namen.", names.1));
            }
            bounds(&mut scan, family, &row, &target, &names);
            references(&mut scan, family, &row, &target, &names);
            rules(&mut scan, family, &row, &target, &names);
        }
    }
    if let Some(network) = view.airflow_network {
        let zones: BTreeSet<u32> = ids(view, "zones").collect();
        for (zone, _) in network.zone_node_ids.get().iter() {
            if !zones.contains(&zone.0) {
                scan.add("", format!("The airflow network names zone {}, which does not exist.", zone.0), format!("Das Luftströmungsnetz verweist auf Zone {}, die es nicht gibt.", zone.0));
            }
        }
    }
    scan.found
}
