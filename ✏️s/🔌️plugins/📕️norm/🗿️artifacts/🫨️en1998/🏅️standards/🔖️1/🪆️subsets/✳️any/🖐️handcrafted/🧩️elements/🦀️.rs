//! 🧩️ EN 1998 elements sheet: the members of each building (beams, columns, walls, braces) with their material, role and detailing, the status of their checks as glyph and word, and the editable section, reinforcement and stiffness rows with insert and remove rows of members.

use super::*;
use semio_s_artifact_norm_en1998_model::{En1998Building, En1998Member};
use semio_s_plugin_norm_app_surface::blocks::token;
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, signature_status_row, signature_table_row, SignatureSection};

/// 📐️ The path of a field of the member `member` of the building `building`.
pub fn member_path(building: &str, member: &str, field: &str) -> String {
    format!("buildings[id={building}].members[id={member}].{field}")
}

fn word(cx: &Cx<'_>, table: &[(&str, &str, &str)], wire: &str) -> String {
    table.iter().find(|(code, _, _)| *code == wire).map_or_else(|| wire.to_owned(), |(_, en, de)| cx.say(en, de))
}

fn role_word(cx: &Cx<'_>, wire: &str) -> String {
    word(cx, &[("beam", "Beam", "Balken"), ("column", "Column", "Stütze"), ("wall", "Wall", "Wand"), ("brace", "Brace", "Aussteifung")], wire)
}

fn material_word(cx: &Cx<'_>, wire: &str) -> String {
    word(cx, &[("rc", "Reinforced concrete", "Stahlbeton"), ("steel", "Steel", "Stahl"), ("composite", "Composite", "Verbund"), ("timber", "Timber", "Holz"), ("masonry", "Masonry", "Mauerwerk")], wire)
}

fn member_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, member: &En1998Member, index: usize) -> UiAssemblyResult<BuiltNode> {
    let number = &|value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let id = &format!("{}.{}", building.id, member.id);
    let mut rows: Vec<LazyRow<'_>> = vec![Box::new(move || signature_table_row(format!("{base}.facts.{id}"), &cx.say("Member", "Bauteil"), &[role_word(cx, &token(&member.role)), material_word(cx, &token(&member.material)), format!("{} m", number(member.min_dimension_m, 2)), cx.say(if member.detailing_compatible_with_q { "detailing compatible with q" } else { "detailing not compatible with q" }, if member.detailing_compatible_with_q { "Konstruktion verträglich mit q" } else { "Konstruktion nicht verträglich mit q" })]))];
    rows.extend(cx.report.checks.iter().filter(|check| check.subject.entity_id == member.id).enumerate().map(|(position, check)| {
        Box::new(move || signature_status_row(format!("{base}.check.{id}.{position}"), check.title.resolve(&cx.locale), check.status, Some(check.utilization), cx.locale)) as LazyRow<'_>
    }));
    rows.extend(lazy_fields(base, sig, ["detailingCompatibleWithQ", "minDimensionM", "rho", "rhoPrime", "omegaWd", "effectiveStiffnessRatio"].iter().map(|field| member_path(&building.id, &member.id, field)).collect()));
    rows.extend(lazy_remove(base, sig, format!("buildings[id={}].members", building.id), index, ("Remove member", "Bauteil entfernen")));
    lazy_entry(sig, &format!("{base}.member.{id}"), format!("{} {}", cx.say("Member", "Bauteil"), member.id), index == 0, &rows)
}

/// 🏢️ One building: its members and, while the window edits, the row that adds a member.
fn building_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, open: bool) -> UiAssemblyResult<BuiltNode> {
    let mut rows: Vec<LazyRow<'_>> = building.members.iter().enumerate().map(|(index, member)| Box::new(move || member_entry(cx, sig, base, building, member, index)) as LazyRow<'_>).collect();
    rows.extend(lazy_add(base, sig, format!("buildings[id={}].members", building.id), building.members.len(), ("Add member", "Bauteil hinzufügen")));
    lazy_entry(sig, &format!("{base}.building.{}", building.id), format!("{} {} ({})", cx.say("Members of building", "Bauteile des Gebäudes"), building.id, building.members.len()), open, &rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let parts = named_entries(cx.document.buildings.len(), ", ", ("in the list below", "in der Liste unten"), cx.locale, |index| format!("{}: {}", cx.document.buildings[index].id, cx.document.buildings[index].members.len()));
    cx.say(&format!("Members per building: {parts}."), &format!("Bauteile je Gebäude: {parts}."))
}

/// 🪟️ The elements window: every building with its members, each with its checks and editable rows, and the row that adds a member.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let buildings = &cx.document.buildings;
    let title = format!("{} ({})", cx.say("Buildings", "Gebäude"), buildings.len());
    let sections = vec![SignatureSection::listed(format!("{body_key}.buildings"), title, buildings.len(), |index| building_entry(cx, &sig, body_key, &buildings[index], index == 0))];
    render_signature_window(body_key, &cx.say("Elements", "Bauteile"), &alternative(cx), sections, &[], cx.controller, windows, cx.locale)
}
