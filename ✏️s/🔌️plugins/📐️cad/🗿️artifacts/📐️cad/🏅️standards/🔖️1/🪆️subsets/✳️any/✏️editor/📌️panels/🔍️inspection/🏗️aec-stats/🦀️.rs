//! 🏗️ AEC geometry estimates using the authored CAD stat wire keys.

use semio_s_artifact_cad_cad_inferences::{AecMeasure, measure_aec_geometry};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};

pub(super) fn measure_energy_demand<'a>(objects: impl IntoIterator<Item = &'a CadObject>, geometry: Option<&CadGeometry>) -> Option<StatValues> {
    let metrics = measure_aec_geometry(objects, geometry, AecMeasure::Energy)?;
    Some(energy_demand(metrics.volume, metrics.area))
}

pub(super) fn measure_structure_stability<'a>(objects: impl ExactSizeIterator<Item = &'a CadObject>, geometry: Option<&CadGeometry>) -> Option<StatValues> {
    let count = objects.len();
    let metrics = measure_aec_geometry(objects, geometry, AecMeasure::Structure)?;
    Some(structure_stability(count, metrics.volume, metrics.sizes))
}

use std::any::Any;
use std::cell::RefCell;
use std::sync::{Arc, Weak};

use semio_plugin::{PanelTreeBuilder, UiAssemblyResult, UiFixedList};
use semio_s_artifact_cad_cad_inferences::aec_stat_definition::{AecStatLabel, energy_demand_definition, structure_stability_definition};
use semio_s_artifact_cad_cad_kit::{CadPlayView, editor::cad::terminology::CadLabels, entry_text, ui_label};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_ui_locale::{Locale, Terminology};

use super::{ROOT, read_only};

#[path = "🧮️estimate/🦀️.rs"]
mod estimate;
use estimate::{StatValues, energy_demand, structure_stability};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Statistic {
    Energy,
    Structure,
    Shape,
}

struct CachedStat<T> {
    pane: Weak<dyn Any>,
    statistic: Statistic,
    selection: Option<Vec<String>>,
    values: Option<T>,
}

thread_local! {
    static STATS: RefCell<Vec<CachedStat<StatValues>>> = const { RefCell::new(Vec::new()) };
    static SHAPE_STATS: RefCell<Vec<CachedStat<[f64; 6]>>> = const { RefCell::new(Vec::new()) };
}

fn cached_stat<T: Copy + 'static>(store: &'static std::thread::LocalKey<RefCell<Vec<CachedStat<T>>>>, pane: Weak<dyn Any>, statistic: Statistic, selection: Option<Vec<String>>, measure: impl FnOnce() -> Option<T>) -> Option<T> {
    store.with_borrow_mut(|cache| {
        cache.retain(|entry| entry.pane.strong_count() > 0);
        if let Some(entry) = cache.iter().find(|entry| entry.pane.ptr_eq(&pane) && entry.statistic == statistic && entry.selection == selection) {
            return entry.values;
        }
        let values = measure();
        if cache.len() >= 8 {
            cache.remove(0);
        }
        cache.push(CachedStat { pane, statistic, selection, values });
        values
    })
}

/// 📐️ Reads the Shape model metrics under the same weak pane-identity cache policy.
pub(super) fn measure_shape_geometry(envelope: &CadPlayView) -> Option<[f64; 6]> {
    let pane = CadPaneId::Shape;
    let composed = envelope.panes.shared(pane);
    let shared: Arc<dyn Any> = composed.clone();
    cached_stat(&SHAPE_STATS, Arc::downgrade(&shared), Statistic::Shape, None, || {
        let values = semio_s_artifact_cad_cad_inferences::aec_geometry::measure_shape_geometry(&composed.objects, composed.geometry(pane))?;
        let [x, y, z] = values.sizes;
        Some([values.solid_count as f64, values.volume, values.area, x, y, z])
    })
}

fn local_label(label: &AecStatLabel, terminology: Terminology, locale: Locale) -> &str {
    let words = if terminology == Terminology::Native { &label.native } else { &label.reuse };
    if locale == Locale::De { &words.de } else { &words.en }
}

/// 📊️ Renders model or selection sections only for the corresponding accepted extension roster.
pub(super) fn append_sections(mut panel: PanelTreeBuilder, envelope: &CadPlayView, labels: &CadLabels, active: &[(String, String)], selected: Option<&[(CadPaneId, CadObject)]>) -> UiAssemblyResult<PanelTreeBuilder> {
    let terminology = envelope.axes.map(|(terminology, _)| terminology).unwrap_or(Terminology::Native);
    let locale = labels.locale();
    let scope = if selected.is_some() { "selection" } else { "model" };
    let choices = [
        ("aec-building-energy", energy_demand_definition(), CadPaneId::Energy, Statistic::Energy),
        ("aec-building-structure", structure_stability_definition(), CadPaneId::StructureClassic, Statistic::Structure),
    ];
    for (module, definition, pane, statistic) in choices {
        let Some(definition) = definition else { continue };
        if !active.iter().any(|(accepting_module, id)| accepting_module == module && id == &definition.id) || !definition.scopes.iter().any(|name| name == scope) {
            continue;
        }
        if selected.is_some_and(|objects| !objects.iter().any(|(selected_pane, _)| *selected_pane == pane)) {
            continue;
        }
        let composed = envelope.panes.shared(pane);
        let applicable = |object: &&CadObject| definition.sources.typologies.contains(&object.typology);
        let objects: Vec<&CadObject> = match selected {
            Some(selected) => selected.iter().filter(|(selected_pane, _)| *selected_pane == pane).map(|(_, object)| object).filter(applicable).collect(),
            None => composed.objects.iter().filter(applicable).collect(),
        };
        let selection = selected.map(|_| objects.iter().map(|object| object.id.clone()).collect());
        let shared: Arc<dyn Any> = composed.clone();
        let values = cached_stat(&STATS, Arc::downgrade(&shared), statistic, selection, || match statistic {
            Statistic::Energy => measure_energy_demand(objects.iter().copied(), composed.geometry(pane)),
            Statistic::Structure => measure_structure_stability(objects.iter().copied(), composed.geometry(pane)),
            Statistic::Shape => None,
        });
        let title = local_label(&definition.label, terminology, locale);
        let description = local_label(&definition.description, terminology, locale);
        let mut rows = UiFixedList::default();
        read_only(&mut rows, &format!("computer.{}.description", definition.id), description, "")?;
        if let Some(values) = values {
            for output in &definition.outputs {
                let Some((_, value)) = values.iter().find(|(key, _)| *key == output.key.as_str()) else { continue };
                let display = match output.format.as_str() {
                    "integer" => entry_text(*value, 0, output.unit.as_deref().unwrap_or(""), locale),
                    "percent" => entry_text(*value * 100.0, 1, "%", locale),
                    _ => entry_text(*value, 3, output.unit.as_deref().unwrap_or(""), locale),
                };
                read_only(&mut rows, &format!("computer.{}.{}", definition.id, output.key), local_label(&output.label, terminology, locale), display)?;
            }
        } else {
            let unavailable = if locale == Locale::De { "Geometrie nicht verfügbar" } else { "Geometry unavailable" };
            read_only(&mut rows, &format!("computer.{}.unavailable", definition.id), unavailable, "")?;
        }
        panel = panel.section(format!("{ROOT}.computer.{}", definition.id), Some(ui_label(title)?), true, rows)?;
    }
    Ok(panel)
}

