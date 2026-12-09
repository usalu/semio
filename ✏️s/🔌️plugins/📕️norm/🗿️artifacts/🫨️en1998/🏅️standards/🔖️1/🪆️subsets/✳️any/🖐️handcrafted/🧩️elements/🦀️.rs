//! 🧩️ EN 1998 elements sheet: the members of each building (beams, columns, walls, braces) with their material, role and detailing, the status of their checks as glyph and word, and the editable section, reinforcement and stiffness rows with insert and remove rows of members.

use super::*;
use semio_s_artifact_norm_en1998_model::{En1998Building, En1998Member};
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row, token};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_remove_row, signature_status_row, signature_table_row, SignatureGroup};

/// 🔢️ The buildings and members listed.
pub const BUILDING_ROWS: usize = 3;
pub const MEMBER_ROWS: usize = 24;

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

fn member_group(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, member: &En1998Member, index: usize) -> UiAssemblyResult<BuiltNode> {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let id = format!("{}.{}", building.id, member.id);
    let mut rows = vec![signature_table_row(format!("{base}.facts.{id}"), &cx.say("Member", "Bauteil"), &[role_word(cx, &token(&member.role)), material_word(cx, &token(&member.material)), format!("{} m", number(member.min_dimension_m, 2)), cx.say(if member.detailing_compatible_with_q { "detailing compatible with q" } else { "detailing not compatible with q" }, if member.detailing_compatible_with_q { "Konstruktion verträglich mit q" } else { "Konstruktion nicht verträglich mit q" })])?];
    for (position, check) in cx.report.checks.iter().filter(|check| check.subject.entity_id == member.id).take(6).enumerate() {
        rows.push(signature_status_row(format!("{base}.check.{id}.{position}"), check.title.resolve(&cx.locale), check.status, Some(check.utilization), cx.locale)?);
    }
    let paths: Vec<String> = ["detailingCompatibleWithQ", "minDimensionM", "rho", "rhoPrime", "omegaWd", "effectiveStiffnessRatio"].iter().map(|field| member_path(&building.id, &member.id, field)).collect();
    rows.extend(signature_field_rows(&format!("{base}.{id}"), sig, &paths)?);
    rows.extend(signature_remove_row(&format!("{base}.{id}"), sig, &format!("buildings[id={}].members", building.id), index, "Remove member", "Bauteil entfernen")?);
    group_row(format!("{base}.member.{id}"), format!("{} {}", cx.say("Member", "Bauteil"), member.id), false, rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let parts: Vec<String> = cx.document.buildings.iter().take(BUILDING_ROWS).map(|building| format!("{}: {}", building.id, building.members.len())).collect();
    cx.say(&format!("Members per building: {}.", parts.join(", ")), &format!("Bauteile je Gebäude: {}.", parts.join(", ")))
}

/// 🪟️ The elements window: one group per building listing its members with status and editable rows, and the row that adds a member.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut groups = Vec::new();
    for building in cx.document.buildings.iter().take(BUILDING_ROWS) {
        let mut rows = Vec::new();
        for (index, member) in building.members.iter().enumerate().take(MEMBER_ROWS) {
            rows.push(member_group(cx, &sig, body_key, building, member, index)?);
        }
        rows.extend(add_row(cx.controller, cx.locale, body_key, &format!("buildings[id={}].members", building.id), building.members.len(), "Add member", "Bauteil hinzufügen")?);
        groups.push(SignatureGroup { key: format!("{body_key}.members.{}", building.id), title: format!("{} {} ({})", cx.say("Members of building", "Bauteile des Gebäudes"), building.id, building.members.len()), rows });
    }
    render_signature_window(body_key, &cx.say("Elements", "Bauteile"), &alternative(cx), groups, &[], cx.controller, windows, cx.locale)
}
