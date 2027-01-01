//! 🧱️ gbXML `Material`, `Layer`, `Construction` and `WindowType` as model materials, constructions and window optics.

use super::*;

#[path = "🚪️door/🦀️.rs"]
mod door;

/// 🧱️ Conductivity assumed for a layer that states only a resistance.
const NO_MASS_CONDUCTIVITY_W_M_K: f64 = 0.04;
/// 🌬️ Inside plus outside film resistance a gbXML construction U-value includes, m2K/W.
const FILM_RESISTANCE_M2K_W: f64 = 0.17;

/// 🪟️ Optics of one window type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glazing {
    pub u_value_w_m2k: f64,
    pub shgc: f64,
    pub vlt: f64,
}

/// 📚️ The constructions of the document and the ones made up for surfaces without a usable one.
#[derive(Default)]
pub struct Assemblies {
    by_id: BTreeMap<String, EntityId>,
    reversed: BTreeMap<EntityId, EntityId>,
    fallbacks: BTreeMap<&'static str, EntityId>,
    pub window_types: BTreeMap<String, Glazing>,
    pub construction_u: BTreeMap<String, f64>,
}

fn next_material(model: &Model) -> EntityId {
    EntityId(MATERIAL_BASE + model.materials.len() as u32)
}

fn next_construction(model: &Model) -> EntityId {
    EntityId(CONSTRUCTION_BASE + model.constructions.len() as u32)
}

fn add_material(model: &mut Model, name: String, thickness_m: f64, conductivity_w_m_k: f64, density_kg_m3: f64, specific_heat_j_kg_k: f64) -> EntityId {
    let id = next_material(model);
    model.materials.push(Material { id, name, roughness: SurfaceRoughness::MediumRough, thickness_m, conductivity_w_m_k, density_kg_m3, specific_heat_j_kg_k, thermal_absorptance: 0.9, solar_absorptance: 0.7, visible_absorptance: 0.7 });
    id
}

fn add_construction(model: &mut Model, names: &mut Names, name: &str, layer_material_ids: Vec<EntityId>) -> EntityId {
    let id = next_construction(model);
    let name = names.unique("Construction", name);
    model.constructions.push(Construction { id, name, layer_material_ids });
    id
}

impl Assemblies {
    pub fn read(root: &Element, context: &mut Context, model: &mut Model) -> Self {
        let mut assemblies = Assemblies::default();
        let mut materials: BTreeMap<String, EntityId> = BTreeMap::new();
        for element in root.children_named("Material") {
            let (id, name) = element.identity();
            context.audit(element, "Material", &name, &["Name", "Description", "R-value", "Thickness", "Conductivity", "Density", "SpecificHeat", "CADMaterialId"]);
            let thickness = context.quantity(element, "Thickness", Quantity::Length, context.length_unit, "Material", &name);
            let conductivity = context.quantity(element, "Conductivity", Quantity::Conductivity, "WPerMeterK", "Material", &name);
            let resistance = context.quantity(element, "R-value", Quantity::Resistance, "SquareMeterKPerW", "Material", &name);
            let density = context.quantity(element, "Density", Quantity::Density, "KgPerCubicM", "Material", &name);
            let specific_heat = context.quantity(element, "SpecificHeat", Quantity::SpecificHeat, "JPerKgK", "Material", &name);
            let material = match (thickness, conductivity) {
                (Some(thickness), Some(conductivity)) if thickness > 0.0 && conductivity > 0.0 => {
                    if density.is_none() || specific_heat.is_none() {
                        context.notice("gbxml.material.mass-missing", "Material", &name, "states no density or specific heat; it stores no heat", "nennt keine Dichte oder Wärmekapazität; es speichert keine Wärme");
                    }
                    Some((thickness, conductivity, density.unwrap_or(0.0), specific_heat.unwrap_or(0.0)))
                }
                _ => resistance.filter(|resistance| *resistance > 0.0).map(|resistance| (resistance * NO_MASS_CONDUCTIVITY_W_M_K, NO_MASS_CONDUCTIVITY_W_M_K, 0.0, 0.0)),
            };
            let Some((thickness, conductivity, density, specific_heat)) = material else {
                context.notice("gbxml.material.incomplete", "Material", &name, "skipped, it states neither thickness and conductivity nor a resistance", "übersprungen, es nennt weder Dicke und Leitfähigkeit noch einen Widerstand");
                continue;
            };
            let unique = context.names.unique("Material", &name);
            materials.insert(id, add_material(model, unique, thickness, conductivity, density, specific_heat));
        }

        let layers: BTreeMap<String, Vec<String>> = root
            .children_named("Layer")
            .map(|layer| (layer.attr("id").unwrap_or_default().to_string(), layer.children_named("MaterialId").filter_map(|material| material.attr("materialIdRef").map(str::to_string)).collect()))
            .collect();

        for element in root.children_named("Construction") {
            let (id, name) = element.identity();
            context.audit(element, "Construction", &name, &["Name", "Description", "U-value", "LayerId", "Absorptance", "Roughness"]);
            let u_value = context.quantity(element, "U-value", Quantity::Transmittance, "WPerSquareMeterK", "Construction", &name);
            if let Some(u_value) = u_value {
                assemblies.construction_u.insert(id.clone(), u_value);
            }
            let mut ids = Vec::new();
            for layer in element.children_named("LayerId").filter_map(|layer| layer.attr("layerIdRef")) {
                for material in layers.get(layer).into_iter().flatten() {
                    match materials.get(material) {
                        Some(material) => ids.push(*material),
                        None => context.notice("gbxml.construction.unknown-layer", "Construction", &name, format!("the layer material \"{material}\" is not imported and is left out"), format!("das Schichtmaterial \"{material}\" wurde nicht übernommen und fehlt")),
                    }
                }
            }
            if ids.is_empty() {
                let Some(u_value) = u_value.filter(|u_value| *u_value > 0.0) else { continue };
                let resistance = (1.0 / u_value - FILM_RESISTANCE_M2K_W).max(0.001);
                context.notice("gbxml.construction.from-u-value", "Construction", &name, format!("has no layers; one massless layer of {resistance:.3} m2K/W stands in for U = {u_value:.3} W/m2K"), format!("hat keine Schichten; eine masselose Schicht mit {resistance:.3} m2K/W ersetzt U = {u_value:.3} W/m2K"));
                let layer = context.names.unique("Material", &format!("{name} layer"));
                ids.push(add_material(model, layer, resistance * NO_MASS_CONDUCTIVITY_W_M_K, NO_MASS_CONDUCTIVITY_W_M_K, 0.0, 0.0));
            }
            apply_surface_properties(element, context, model, &name, &ids);
            assemblies.by_id.insert(id, add_construction(model, &mut context.names, &name, ids));
        }

        for element in root.children_named("WindowType") {
            let (id, name) = element.identity();
            context.audit(element, "WindowType", &name, &["Name", "Description", "U-value", "SolarHeatGainCoeff", "Transmittance"]);
            let glazing = context.glazing(element, "WindowType", &name);
            assemblies.window_types.insert(id, glazing);
        }
        assemblies
    }

    /// 🔎️ The construction `id_ref` names, else the made-up one of the surface kind.
    pub fn construction(&mut self, context: &mut Context, model: &mut Model, id_ref: Option<&str>, kind: &'static str, surface: &str) -> EntityId {
        if let Some(found) = id_ref.and_then(|id| self.by_id.get(id)) {
            return *found;
        }
        context.notice("gbxml.surface.construction-assumed", "Surface", surface, format!("has no usable construction; a generic {kind} of 200 mm concrete is assumed"), format!("hat keinen verwendbaren Aufbau; ein allgemeiner Aufbau aus 200 mm Beton wird angenommen"));
        if let Some(found) = self.fallbacks.get(kind) {
            return *found;
        }
        let name = context.names.unique("Material", &format!("Assumed {kind} concrete 200 mm"));
        let material = add_material(model, name, 0.2, 1.4, 2_300.0, 880.0);
        let construction = add_construction(model, &mut context.names, &format!("Assumed {kind}"), vec![material]);
        self.fallbacks.insert(kind, construction);
        construction
    }

    /// 🌬️ The made-up construction of an air boundary between two spaces.
    pub fn air_boundary(&mut self, context: &mut Context, model: &mut Model) -> EntityId {
        if let Some(found) = self.fallbacks.get("air") {
            return *found;
        }
        let name = context.names.unique("Material", "Air boundary");
        let material = add_material(model, name, 0.001 * NO_MASS_CONDUCTIVITY_W_M_K, NO_MASS_CONDUCTIVITY_W_M_K, 0.0, 0.0);
        let construction = add_construction(model, &mut context.names, "Air boundary", vec![material]);
        self.fallbacks.insert("air", construction);
        construction
    }

    /// 🔁️ The same layers seen from the other side of an interior surface.
    pub fn mirrored(&mut self, context: &mut Context, model: &mut Model, construction: EntityId) -> EntityId {
        if let Some(found) = self.reversed.get(&construction) {
            return *found;
        }
        let Some(original) = model.constructions.iter().find(|candidate| candidate.id == construction).cloned() else { return construction };
        let layers: Vec<EntityId> = original.layer_material_ids.iter().rev().copied().collect();
        let mirrored = if layers == original.layer_material_ids { construction } else { add_construction(model, &mut context.names, &format!("{} (reversed)", original.name), layers) };
        self.reversed.insert(construction, mirrored);
        self.reversed.insert(mirrored, construction);
        mirrored
    }
}

fn apply_surface_properties(element: &Element, context: &mut Context, model: &mut Model, name: &str, layers: &[EntityId]) {
    let (Some(outside), Some(inside)) = (layers.first().copied(), layers.last().copied()) else { return };
    for absorptance in element.children_named("Absorptance") {
        let Some(value) = absorptance.fraction() else { continue };
        let kind = absorptance.attr("type").unwrap_or_default();
        if kind.ends_with("Total") {
            context.notice("gbxml.construction.absorptance-total", "Construction", name, format!("the {kind} absorptance has no counterpart and is not applied"), format!("für den Absorptionsgrad {kind} gibt es keine Entsprechung; er wird nicht übernommen"));
            continue;
        }
        let target = if kind.starts_with("Int") { inside } else { outside };
        let Some(material) = model.materials.iter_mut().find(|material| material.id == target) else { continue };
        if kind.ends_with("Solar") {
            material.solar_absorptance = value;
        } else if kind.ends_with("Visible") {
            material.visible_absorptance = value;
        } else {
            material.thermal_absorptance = value;
        }
    }
    if let Some(value) = element.child("Roughness").and_then(|roughness| roughness.attr("value")) {
        let roughness = match value {
            "VeryRough" => SurfaceRoughness::VeryRough,
            "Rough" => SurfaceRoughness::Rough,
            "MediumRough" => SurfaceRoughness::MediumRough,
            "MediumSmooth" => SurfaceRoughness::MediumSmooth,
            "Smooth" => SurfaceRoughness::Smooth,
            "VerySmooth" => SurfaceRoughness::VerySmooth,
            other => {
                context.notice("gbxml.construction.roughness-unknown", "Construction", name, format!("roughness \"{other}\" is not known"), format!("die Rauigkeit \"{other}\" ist unbekannt"));
                return;
            }
        };
        if let Some(material) = model.materials.iter_mut().find(|material| material.id == outside) {
            material.roughness = roughness;
        }
    }
}
