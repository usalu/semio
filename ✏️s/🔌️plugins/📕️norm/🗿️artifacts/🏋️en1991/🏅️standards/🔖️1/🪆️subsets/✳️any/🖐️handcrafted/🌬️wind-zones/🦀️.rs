//! 🌬️ EN 1991-1-4 wind window: the wind zone, terrain category and orography of the site, the faces of the building with their pressure zone A–J, the pressure coefficients c_pe,10 and c_pe,1 interpolated over the loaded area, the peak velocity pressure q_p(z) and the external pressure w_e = q_p·c_pe, the q_p profile and c_pe drawings with their table twins.

use super::{choice_row, diagram_set, insert_row, list_entry, listed_words, listing, number_row, present, remove_row, row_value, step_rows, table_row, Cx, EntryRow, BODY_WIND};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1991_checks::part_1_4::{design_vb, face_reference_height, flat_parapet_m, peak_velocity_pressure_pa};
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, WindFace};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, SignatureSection, UnitDisplay};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};

const ZONES: [&str; 10] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
const TERRAINS: [(u8, &str, &str); 5] = [(0, "0 sea", "0 See"), (1, "I lakes, flat open", "I Seen, flaches Gelände"), (2, "II farmland", "II Landwirtschaft"), (3, "III suburbs, forest", "III Vorort, Wald"), (4, "IV urban", "IV Stadtgebiet")];

/// 🔢️ The pressure coefficient of a face over its loaded area (EN 1991-1-4 7.1.2): c_pe,1 up to 1 m², c_pe,10 from 10 m², log-linear between.
pub fn cpe_over_area(cpe1: f64, cpe10: f64, area_m2: f64) -> f64 {
    match area_m2 {
        area if area <= 1.0 => cpe1,
        area if area >= 10.0 => cpe10,
        area => cpe1 + (cpe10 - cpe1) * area.log10(),
    }
}

/// 💨️ The peak velocity pressure q_p(z) in Pa of the site at the height `z`, `None` outside the tables.
pub fn peak_pressure(document: &En1991Snapshot, z: f64) -> Option<f64> {
    peak_velocity_pressure_pa(document.annex, document.wind_zone, document.terrain_category, z, design_vb(document.annex, document.wind_zone, document.en_vb)?, document.air_density, document.orography_factor, document.mixed_terrain_upwind, document.mixed_terrain_distance, document.coast_or_island, document.altitude, document.height)
}

fn zone_neighbours(zone: &str) -> (Option<String>, Option<String>) {
    let Some(at) = ZONES.iter().position(|candidate| candidate.eq_ignore_ascii_case(zone)) else { return (Some(ZONES[0].to_owned()), None) };
    (at.checked_sub(1).map(|before| ZONES[before].to_owned()), ZONES.get(at + 1).map(|after| (*after).to_owned()))
}

fn fresh_id(document: &En1991Snapshot) -> String {
    (1..).map(|n| format!("face-{n}")).find(|id| !document.wind_faces.iter().any(|face| &face.id == id)).unwrap_or_else(|| "face".to_owned())
}

fn site_rows(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let mut rows = Vec::new();
    if document.annex == AnnexChoice::De {
        for zone in 1..=4u8 {
            rows.push(choice_row(cx, &format!("wind.zone.{zone}"), &format!("{} {zone}", cx.say("Wind zone", "Windzone")), &cx.say("wind zone of DIN EN 1991-1-4/NA", "Windzone nach DIN EN 1991-1-4/NA"), "windZone", UiValue::Number(f64::from(zone)), document.wind_zone == zone)?);
        }
    } else {
        rows.push(number_row(cx, "wind.vb", "v_b [m/s]", "enVb", document.en_vb, &plain, 1, Some((10.0, 60.0)))?);
    }
    for (category, en, de) in TERRAINS {
        rows.push(choice_row(cx, &format!("wind.terrain.{category}"), &cx.say(en, de), &cx.say("terrain category", "Geländekategorie"), "terrainCategory", UiValue::Number(f64::from(category)), document.terrain_category == category)?);
    }
    rows.push(number_row(cx, "wind.orography", "c_o", "orographyFactor", document.orography_factor, &plain, 2, Some((1.0, 3.0)))?);
    rows.push(number_row(cx, "wind.height", &cx.say("Building height h [m]", "Gebäudehöhe h [m]"), "height", document.height, &UnitDisplay::plain(), 1, Some((0.0, 500.0)))?);
    let qp = peak_pressure(document, document.height).map_or_else(|| "–".to_owned(), |pa| format!("{} kN/m²", cx.number(pa / 1e3, 3)));
    rows.push(info_row("wind.qp", "q_p(h)", Some(qp))?);
    Ok(rows)
}

fn face_rows<'r>(cx: &'r Cx, document: &'r En1991Snapshot, index: usize, face: &'r WindFace) -> Vec<EntryRow<'r>> {
    let id = move |part: &str| format!("wind.face.{}.{part}", face.id);
    let path = move |field: &str| format!("windFaces[id={}].{field}", face.id);
    let mut rows: Vec<EntryRow<'r>> = vec![Box::new(move || table_row(id("zone"), &format!("{} — {} {}", face.id, cx.say("zone", "Zone"), face.zone), &[format!("c_pe,10 = {}", cx.number(face.c_pe10, 2)), format!("c_pe,1 = {}", cx.number(face.c_pe1, 2))]))];
    rows.extend(step_rows(cx, format!("wind.face.{}", face.id), path("zone"), zone_neighbours(&face.zone)));
    rows.push(Box::new(move || number_row(cx, &id("z"), &format!("z [m] — {}", face.id), &path("z"), face.z, &UnitDisplay::plain(), 1, Some((0.0, 500.0)))));
    rows.push(Box::new(move || number_row(cx, &id("cpe10"), "c_pe,10", &path("cPe10"), face.c_pe10, &UnitDisplay::plain(), 2, Some((-5.0, 5.0)))));
    rows.push(Box::new(move || number_row(cx, &id("cpe1"), "c_pe,1", &path("cPe1"), face.c_pe1, &UnitDisplay::plain(), 2, Some((-5.0, 5.0)))));
    rows.push(Box::new(move || number_row(cx, &id("area"), &cx.say("Loaded area A [m²]", "Belastete Fläche A [m²]"), &path("loadedArea"), face.loaded_area, &UnitDisplay::plain(), 1, Some((0.0, 10000.0)))));
    rows.push(Box::new(move || {
        let cpe = cpe_over_area(face.c_pe1, face.c_pe10, face.loaded_area);
        let roof = document.roofs.iter().find(|roof| face.id.starts_with(&roof.id)).or(document.roofs.first());
        let we = peak_pressure(document, face_reference_height(&face.zone, face.z, document.height, document.width, flat_parapet_m(roof))).map_or_else(|| "–".to_owned(), |qp| format!("{} kN/m²", cx.number(qp * cpe / 1e3, 3)));
        table_row(id("we"), "c_pe(A), w_e = q_p·c_pe", &[cx.number(cpe, 2), we])
    }));
    if cx.controller.is_some() {
        rows.push(Box::new(move || present(remove_row(cx, &id("remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), face.id), "windFaces", index)?)));
    }
    rows
}

fn add_face(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Option<BuiltNode>> {
    let new = row_value(vec![("id", ui_value_text(&fresh_id(document))?), ("zone", ui_value_text("A")?), ("z", UiValue::Number(document.height)), ("cPe10", UiValue::Number(0.0)), ("cPe1", UiValue::Number(0.0)), ("cPi", UiValue::Number(0.2)), ("cS", UiValue::Number(1.0)), ("cD", UiValue::Number(1.0)), ("loadedArea", UiValue::Number(10.0)), ("assumedWp", UiValue::Number(0.0))])?;
    insert_row(cx, "wind.face.add", &cx.say("Add face", "Fläche hinzufügen"), "windFaces", document.wind_faces.len(), Some(new))
}

/// 🧱️ The sections of the window: site and terrain, then the list of all faces.
pub fn sections<'r>(cx: &'r Cx, document: &'r En1991Snapshot, windows: &'r TreeWindows<'_>) -> UiAssemblyResult<Vec<SignatureSection<'r>>> {
    let site = SignatureGroup { key: "wind.site".into(), title: cx.say("Site and terrain (4.2, 4.3)", "Standort und Gelände (4.2, 4.3)"), rows: site_rows(cx, document)? };
    let faces = listing(
        cx,
        "wind.faces",
        cx.say("Faces (7)", "Flächen (7)"),
        document.wind_faces.len(),
        move |index| {
            let face = &document.wind_faces[index];
            list_entry(windows, &format!("wind.face.{}", face.id), format!("{} {}", cx.say("Face", "Fläche"), face.id), index, &face_rows(cx, document, index, face))
        },
        move || add_face(cx, document),
    );
    Ok(vec![site.into(), faces])
}

/// 🪟️ The wind window body.
pub fn render(cx: &Cx, document: &En1991Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let listing = listed_words(cx, document.wind_faces.len(), |index| {
        let face = &document.wind_faces[index];
        format!("{} {} {}: c_pe,10 = {}, c_pe,1 = {}", face.id, cx.say("zone", "Zone"), face.zone, cx.number(face.c_pe10, 2), cx.number(face.c_pe1, 2))
    });
    let alternative = cx.say(&format!("Wind zone {} and terrain category {}; faces: {listing}.", document.wind_zone, document.terrain_category), &format!("Windzone {} und Geländekategorie {}; Flächen: {listing}.", document.wind_zone, document.terrain_category));
    let drawings = pick_diagrams(&diagram_set(document, report), &["profile:qp", "cpe:"]);
    render_signature_window(BODY_WIND, &cx.say("Wind: pressure zones A–J and c_pe", "Wind: Druckzonen A–J und c_pe"), &alternative, sections(cx, document, windows)?, &drawings, cx.controller, windows, cx.locale)
}
