//! 🌬️ Ventilation diagrams: the outdoor-air rate of a room per category by the selected design method against the supplied rate, and the capacity of the ventilation systems of the building (EN 16798-3).

use super::*;

/// 🧮️ The outdoor-air flow of a room in m³/h that the persons and that the building components require in `category` (method 1: `n · q_p` and `A · q_a`, litres per second times 3.6).
pub fn ventilation_components(zone: &ZoneDocument, category: ComfortCategory) -> (f64, f64) {
    let persons = f64::from(zone.occupants) * part_1::outdoor_air_per_person_l_s(category) * 3.6;
    let building = zone.floor_area_m2 * part_1::outdoor_air_per_area_l_s_m2(category, checks::parse_pollution(&zone.pollution_class)) * 3.6;
    (persons, building)
}

/// 🌬️ The outdoor-air flow a room needs in one comfort category, in m³/h.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RequiredOutdoorAir {
    pub category: ComfortCategory,
    /// 👥️ The flows of the persons and of the building where the design is their sum (method 1 without a recorded ventilation effectiveness).
    pub components: Option<(f64, f64)>,
    /// 🧮️ The flow of the design method the room selects, at the air terminals.
    pub design_m3_h: f64,
    /// 🫁️ The hygienic minimum of the occupants, at the air terminals.
    pub hygienic_m3_h: f64,
}

impl RequiredOutdoorAir {
    /// ⚖️ The flow the ventilation check asks for: the design flow, at least the hygienic minimum.
    pub fn required_m3_h(&self) -> f64 {
        self.design_m3_h.max(self.hygienic_m3_h)
    }

    pub fn hygienic_minimum_governs(&self) -> bool {
        self.hygienic_m3_h > self.design_m3_h
    }
}

/// 🧮️ The outdoor air a room needs in every comfort category its selected design method covers, by the functions of the ventilation check; empty where the design basis is open.
pub fn required_outdoor_air(document: &Din16798Snapshot, zone: &ZoneDocument) -> Vec<RequiredOutdoorAir> {
    let usage = checks::parse_usage(&zone.usage_type);
    let method = checks::VentMethod::parse(&zone.vent_method);
    let mixed_m3_h = part_1::hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage);
    CATEGORIES.into_iter().filter_map(|category| {
        let table = if document.annex == AnnexChoice::De && usage == OccupancyType::Residential {
            (category == ComfortCategory::II).then(|| part_1::required_outdoor_air_for_zone(document.annex, zone).ok())?
        } else {
            part_1::required_outdoor_air_for_room(document.annex, method, zone.occupants, zone.floor_area_m2, category, usage, checks::parse_pollution(&zone.pollution_class), &zone.usage_type).ok()
        }?;
        let recorded = checks::part_3::recorded_project_outdoor_air(document, zone, || Some(table)).ok()?;
        let summed = recorded.is_none() && method == checks::VentMethod::Method1PerceivedAirQuality && usage != OccupancyType::Residential;
        let hygienic_m3_h = recorded.map_or(mixed_m3_h, |(factor, _)| checks::part_3::hygienic_outdoor_air_at_diffusers_m3_h(mixed_m3_h, factor));
        Some(RequiredOutdoorAir { category, components: summed.then(|| ventilation_components(zone, category)), design_m3_h: recorded.map_or(table, |(_, flow)| flow), hygienic_m3_h })
    }).collect()
}

pub(super) fn rates(document: &Din16798Snapshot, report: &CheckReport, zone: &ZoneDocument) -> Diagram2d {
    let check = format!("din16798-1.vent.{}", zone.id);
    let own = category_number(category_of(zone));
    let room = super::super::room_name(zone);
    let needs = required_outdoor_air(document, zone);
    let hygienic_minimum = needs.first().map_or_else(|| part_1::hygienic_outdoor_air_minimum_m3_h(zone.occupants, checks::parse_usage(&zone.usage_type)), |need| need.hygienic_m3_h);
    let mut series = Vec::new();
    let mut categories = Vec::new();
    let mut totals = Vec::new();
    let mut occupant_flows = Vec::new();
    let mut building_flows = Vec::new();
    for need in needs {
        let (x, name, total) = (category_number(need.category), category_name(need.category), need.required_m3_h());
        categories.push(x);
        totals.push(total);
        if let Some((persons, building)) = need.components {
            occupant_flows.push(persons);
            building_flows.push(building);
            series.push(Series::Polygon { id: format!("persons-{name}"), label: loc(&format!("Persons, category {name}: {persons:.0} m³/h"), &format!("Personen, Kategorie {name}: {persons:.0} m³/h")), ring: bar(x, 0.0, persons), fill: fill(Tone::Info, 0.6), hatch: None });
            series.push(Series::Polygon { id: format!("building-{name}"), label: loc(&format!("Building, category {name}: {building:.0} m³/h"), &format!("Gebäude, Kategorie {name}: {building:.0} m³/h")), ring: bar(x, persons, persons + building), fill: fill(Tone::Neutral, 0.6), hatch: None });
        } else {
            series.push(Series::Polygon { id: format!("required-{name}"), label: loc(&format!("Required, category {name}: {total:.0} m³/h"), &format!("Erforderlich, Kategorie {name}: {total:.0} m³/h")), ring: bar(x, 0.0, total), fill: fill(Tone::Info, 0.6), hatch: None });
        }
    }
    if hygienic_minimum > 0.0 {
        series.push(Series::Limit {
            id: "hygienic-minimum".into(),
            label: loc("Hygienic minimum", "Hygienischer Mindestwert"),
            axis: AxisRef::Y,
            value: hygienic_minimum,
            style: solid(Tone::Info),
        });
    }
    if let Some(perceived) = checks::part_3::perceived_air_beside_dilution_m3_h(document, zone).filter(|_| !categories.is_empty()) {
        series.push(Series::Limit { id: "method-1-comparison".into(), label: loc(&format!("Method 1 for comparison, with the building: {perceived:.0} m³/h"), &format!("Verfahren 1 zum Vergleich, mit dem Gebäude: {perceived:.0} m³/h")), axis: AxisRef::Y, value: perceived, style: dashed(Tone::Warning) });
    }
    series.push(Series::Limit { id: "supplied-limit".into(), label: loc("Supplied outdoor air", "Zugeführte Außenluft"), axis: AxisRef::Y, value: zone.outdoor_air_supplied_m3_h, style: dashed(check_tone(report, &check)) });
    let description = if categories.is_empty() {
        loc("See the report for the design basis required for this zone.", "Die erforderliche Auslegungsgrundlage für diese Zone steht im Bericht.")
    } else {
        loc(
            "Compare the supplied outdoor airflow with the selected design method by comfort category. Drag the supplied-air marker to update the design.",
            "Vergleich des zugeführten Außenluftvolumenstroms mit dem gewählten Auslegungsverfahren nach Komfortkategorie. Durch Ziehen der Zuluftmarke lässt sich die Auslegung ändern.",
        )
    };
    let mut columns = if categories.is_empty() {
        vec![col("Supplied outdoor air", "Zugeführte Außenluft", "m³/h", vec![zone.outdoor_air_supplied_m3_h])]
    } else {
        vec![
            col("Comfort category", "Komfortkategorie", "1", categories),
            col("Required outdoor air", "Erforderliche Außenluft", "m³/h", totals),
        ]
    };
    if !occupant_flows.is_empty() {
        columns.push(col("Persons component", "Personenanteil", "m³/h", occupant_flows));
        columns.push(col("Building component", "Gebäudeanteil", "m³/h", building_flows));
    }
    Diagram2d {
        id: format!("ventilation:{}", zone.id),
        title: loc(&format!("Ventilation rate of {}", room.en), &format!("Lüftungsrate von {}", room.de)),
        description,
        axes: vec![category_axis(), axis("Outdoor air flow", "Außenluftvolumenstrom", QuantityKind::VentilationRate, "m³/h", None)],
        series,
        markers: vec![marker("supplied", p(own, zone.outdoor_air_supplied_m3_h), MarkerShape::Diamond, report, &check, loc(&format!("Supplied outdoor air {:.0} m³/h of {}", zone.outdoor_air_supplied_m3_h, room.en), &format!("Zugeführte Außenluft {:.0} m³/h von {}", zone.outdoor_air_supplied_m3_h, room.de)), Some(bound(format!("zones[id={}].outdoorAirSuppliedM3H", zone.id), "m³/h", 1.0)))],
        annotations: Vec::new(),
        focus: Some(zone_focus(zone)),
        legend: true,
        table_twin: table(columns),
    }
}

/// ✂️ The most ventilation systems the capacity diagram draws.
pub const DRAWN_SYSTEMS: usize = 64;

/// ✂️ The systems the capacity diagram draws, each with its number in the document: all of them, or the [`DRAWN_SYSTEMS`] with the highest utilisation in document order.
fn drawn_systems<'a>(document: &'a Din16798Snapshot, report: &CheckReport) -> Vec<(usize, &'a super::super::model::VentSystemDocument)> {
    let mut shown: Vec<_> = document.vent_systems.iter().enumerate().map(|(index, vent)| (index + 1, vent)).collect();
    if shown.len() > DRAWN_SYSTEMS {
        shown.sort_by_cached_key(|(_, vent)| {
            let needed = find(report, &format!("din16798-3.capacity.{}", vent.id)).map_or(0.0, |check| check.computed.value);
            std::cmp::Reverse((needed / vent.design_airflow_m3_h.max(1e-9) * 1e6) as u64)
        });
        shown.truncate(DRAWN_SYSTEMS);
        shown.sort_by_key(|(number, _)| *number);
    }
    shown
}

pub(super) fn capacity(document: &Din16798Snapshot, report: &CheckReport) -> Option<Diagram2d> {
    if document.vent_systems.is_empty() {
        return None;
    }
    let shown = drawn_systems(document, report);
    let required: Vec<f64> = shown.iter().map(|(_, v)| find(report, &format!("din16798-3.capacity.{}", v.id)).map_or(0.0, |check| check.computed.value)).collect();
    let mut series = Vec::new();
    let mut markers = Vec::new();
    for ((number, vent), required) in shown.iter().zip(&required) {
        let check = format!("din16798-3.capacity.{}", vent.id);
        let x = *number as f64;
        series.push(Series::Polygon { id: format!("design-{}", vent.id), label: loc(&format!("Design capacity of {}: {:.0} m³/h", vent.name, vent.design_airflow_m3_h), &format!("Auslegungskapazität von {}: {:.0} m³/h", vent.name, vent.design_airflow_m3_h)), ring: bar_of(x - 0.2, 0.18, 0.0, vent.design_airflow_m3_h), fill: fill(check_tone(report, &check), 0.45), hatch: None });
        if *required > 0.0 {
            series.push(Series::Polygon { id: format!("served-{}", vent.id), label: loc(&format!("Capacity needed at {}: {required:.0} m³/h", vent.name), &format!("Erforderliche Kapazität bei {}: {required:.0} m³/h", vent.name)), ring: bar_of(x + 0.2, 0.18, 0.0, *required), fill: fill(Tone::Neutral, 0.6), hatch: None });
        }
        markers.push(marker(&format!("design:{}", vent.id), p(x - 0.2, vent.design_airflow_m3_h), MarkerShape::Diamond, report, &check, loc(&format!("Design airflow {:.0} m³/h of {}", vent.design_airflow_m3_h, vent.name), &format!("Auslegungsvolumenstrom {:.0} m³/h von {}", vent.design_airflow_m3_h, vent.name)), Some(bound(format!("ventSystems[id={}].designAirflowM3H", vent.id), "m³/h", 10.0))));
    }
    let determined: Vec<usize> = (0..shown.len()).filter(|index| required[*index] > 0.0).collect();
    let listed: Vec<usize> = if determined.is_empty() { (0..shown.len()).collect() } else { determined.clone() };
    let left_out = shown.len() - listed.len();
    let mut columns = vec![
        col("System index", "Anlagennummer", "1", listed.iter().map(|index| shown[*index].0 as f64).collect()),
        col("Design airflow", "Auslegungsvolumenstrom", "m³/h", listed.iter().map(|index| shown[*index].1.design_airflow_m3_h).collect()),
    ];
    if !determined.is_empty() {
        columns.push(col("Required capacity", "Erforderliche Kapazität", "m³/h", determined.iter().map(|index| required[*index]).collect()));
    }
    let (table_en, table_de) = match left_out {
        0 => Default::default(),
        1 => (" 1 system without a determined demand is drawn but not listed in the table.".to_owned(), " 1 Anlage ohne bestimmten Bedarf ist gezeichnet, aber nicht in der Tabelle aufgeführt.".to_owned()),
        more => (format!(" {more} systems without a determined demand are drawn but not listed in the table."), format!(" {more} Anlagen ohne bestimmten Bedarf sind gezeichnet, aber nicht in der Tabelle aufgeführt.")),
    };
    let (count, total) = (shown.len(), document.vent_systems.len());
    let (note_en, note_de) = if count < total { (format!(" ({count} of {total} systems shown)"), format!(" ({count} von {total} Anlagen gezeigt)")) } else { Default::default() };
    Some(Diagram2d {
        id: "capacity:building".into(),
        title: loc(&format!("Capacity of the ventilation systems{note_en}"), &format!("Kapazität der Lüftungsanlagen{note_de}")),
        description: loc(
            &format!("Compare each system's design airflow and required capacity, which accounts for the hygienic minimum in each served room. Drag a marker to change the design airflow.{table_en}"),
            &format!("Vergleich von Auslegungsvolumenstrom und erforderlicher Kapazität je Anlage unter Berücksichtigung des hygienischen Mindestwerts jedes versorgten Raums. Durch Ziehen einer Marke lässt sich der Auslegungsvolumenstrom ändern.{table_de}"),
        ),
        axes: vec![axis("Ventilation system", "Lüftungsanlage", QuantityKind::Dimensionless, "1", None), axis("Outdoor air flow", "Außenluftvolumenstrom", QuantityKind::VentilationRate, "m³/h", None)],
        series,
        markers,
        annotations: Vec::new(),
        focus: None,
        legend: false,
        table_twin: table(columns),
    })
}
