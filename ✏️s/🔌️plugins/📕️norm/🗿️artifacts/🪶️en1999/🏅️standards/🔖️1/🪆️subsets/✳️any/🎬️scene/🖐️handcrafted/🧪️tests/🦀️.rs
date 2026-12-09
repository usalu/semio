//! 🧪️ Unit tests of the EN 1999 handcrafted drawing; the oracles are the figures worked by hand in the comments.

use super::*;
use crate::model::PlateElement;

fn column_of<'a>(diagram: &'a Diagram2d, en: &str) -> &'a [f64] {
    &diagram.table_twin.columns.iter().find(|column| column.header.en == en).unwrap_or_else(|| panic!("column {en}")).values
}

fn i_section() -> AluminiumSection {
    let mut document = En1999Snapshot::full_showcase();
    let mut section = document.sections.remove(0);
    (section.kind, section.height, section.width, section.flange_thickness, section.web_thickness) = (SectionKind::ExtrudedI, 0.2, 0.1, 0.01, 0.006);
    section
}

fn element(outstand: bool, welded: bool, position: f64, thickness: f64) -> PlateElement {
    let mut element = En1999Snapshot::full_showcase().sections.remove(0).elements.remove(0);
    (element.id, element.outstand, element.welded, element.weld_position, element.thickness, element.width) = (format!("e-{outstand}"), outstand, welded, position, thickness, 0.05);
    element
}

#[test]
fn an_i_section_has_four_outstand_flanges_and_one_web_at_their_real_places() {
    let plates = section_plates(&i_section());
    assert_eq!(plates.iter().filter(|plate| plate.outstand).count(), 4);
    assert_eq!(plates.iter().filter(|plate| !plate.outstand).count(), 1);
    let web = plates.iter().find(|plate| !plate.outstand).expect("web");
    assert_eq!((web.from, web.to), ((0.05, 0.01), (0.05, 0.19)));
    assert!((web.length() - 0.18).abs() < 1e-12);
    let flange = plates[0];
    assert_eq!((flange.from, flange.to), ((0.05 - 0.003, 0.195), (0.0, 0.195)));
}

#[test]
fn the_zone_is_b_haz_to_both_sides_of_the_weld_from_the_junction_clipped_to_the_plate() {
    let reach = facts::haz_extent(0.01);
    let welded = element(true, true, 0.02, 0.01);
    let (from, to) = haz_interval(&welded, 0.047).expect("zone");
    assert!((from - (0.02 - reach).max(0.0)).abs() < 1e-12);
    assert!((to - (0.02 + reach).min(0.047)).abs() < 1e-12);
    assert_eq!(haz_interval(&element(true, false, 0.02, 0.01), 0.047), None);
}

#[test]
fn one_flange_element_stands_for_all_four_flanges_and_one_web_element_for_the_web() {
    let mut section = i_section();
    section.elements = vec![element(true, true, 0.0, 0.01), element(false, true, 0.0, 0.006)];
    let plates = section_plates(&section);
    assert_eq!(plates_of(&section, &plates, 0).len(), 4);
    assert_eq!(plates_of(&section, &plates, 1).len(), 1);
}

#[test]
fn the_strip_of_a_plate_is_as_wide_as_the_plate_is_thick_at_its_real_position() {
    let flange = plate((0.05, 0.195), (0.0, 0.195), 0.01, true);
    let strip = flange.strip(0.0, 0.02);
    assert_eq!(strip.map(|(y, z)| ((y * 1e6).round() / 1e6, (z * 1e6).round() / 1e6)), [(0.05, 0.2), (0.03, 0.2), (0.03, 0.19), (0.05, 0.19)]);
}

#[test]
fn the_drawing_shades_a_zone_on_every_flange_and_lists_them_in_the_table_twin() {
    let mut document = En1999Snapshot::full_showcase();
    let member = document.members[0].clone();
    let at = document.sections.iter().position(|section| section.id == member.section_id).expect("section");
    {
        let section = &mut document.sections[at];
        (section.kind, section.height, section.width, section.flange_thickness, section.web_thickness) = (SectionKind::ExtrudedI, 0.2, 0.1, 0.01, 0.006);
        section.elements = vec![element(true, true, 0.0, 0.01), element(false, false, 0.0, 0.006)];
    }
    document.outline_vertices.retain(|vertex| vertex.section_id != member.section_id);
    let diagram = haz_section(&document, &member).expect("drawing");
    assert_eq!(diagram.series.iter().filter(|series| series.id().starts_with("haz-")).count(), 4);
    assert_eq!(column_of(&diagram, "Thickness"), [10.0; 4]);
    assert_eq!(column_of(&diagram, "Weld position"), [0.0; 4]);
    assert_eq!(diagram.id, haz_section_id(&member.id));
    assert!(diagram.description.en.contains("welded plates") && diagram.description.de.contains("geschweißte Bleche"));
}
