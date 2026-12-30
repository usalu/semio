import fs from "node:fs";
import path from "node:path";

const editor = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const root = path.join(editor, "🎭️modes/✏️edit/🪟️windows/🔎️details");
const old = path.join(root, "🦀️.rs");
const next = path.join(root, "🎛️fields/🦀️.rs");
const original = fs.readFileSync(old, "utf8");

function section(start, end) {
    const first = original.indexOf(start);
    const last = original.indexOf(end, first);
    if (first < 0 || last < 0) throw new Error(`Missing source anchors ${start}, ${end}`);
    return original.slice(first, last);
}

const drop = section("/// 🛬️ The window root", "fn column(");
const button = section('fn button(', 'fn stack(');
const common = section("//#region 🔖️Building", "//#region 🔖️Attachments").replace(drop, "").replace(button, "");
const publicHelpers = ["refused", "ui_text", "ui_label", "bound", "named", "finish", "grouped_control", "retained_text_control", "line", "oversized_text", "button", "stack", "column", "unshown", "choice_options", "field_step", "range_slider", "number_limits", "control", "field"];
let shared = common.replace(/^struct Companions/m, "pub(super) struct Companions");
for (const name of publicHelpers) shared = shared.replace(new RegExp(`^fn ${name}([<(])`, "m"), "pub(super) fn " + name + "$1");
shared = shared.replace("pub(super) fn control(", "#[cfg(test)]\npub(super) fn control(");
const pageSize = section("/// 📏️ Fields one page lists", "/// 📏️ Representations").replace("pub const", "pub(super) const");
const imports = `//! 🎛️ Paged editor controls for authored stock properties.
use crate::editor::sourcing::editor_vocabulary::{sourcing_action, ui_value_map, ui_value_text};
use crate::editor::sourcing::terminology::SourcingLabels;
use crate::schema::catalog_kind_name;
use crate::ObjectKind;
use semio_framework_typology::FieldKind;
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::InputKind;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, Locale, PluginAssemblyError, Trigger, UiAssemblyResult, UiFixedList, UiText, UiValue};
use semio_s_artifact_sourcing_curation_domain::standards::v1::subsets::any::schema::domain::field_control::{display_factor, display_value, quantity_text, unit_symbol, unknown_text};
use semio_s_artifact_sourcing_curation_scene::domain::details::{object_details, FieldRow, FieldValue, ObjectDetails};
use semio_s_artifact_sourcing_curation_scene::domain::presentation::{elided, fits, hidden_text, listed, value_text, warning_text, MAXIMUM_STORED_TEXT_BYTES};
`;
const render = `const SECTIONS: usize = 32;

/// 📚️ Creates stable section ids from the authored group and page, while localizing the display label.
pub(super) fn pages(details: &ObjectDetails) -> impl Iterator<Item = (&str, usize, String)> {
    details.groups.iter().flat_map(|(group, title)| {
        let count = details.rows.iter().filter(|row| row.group == *group).count().div_ceil(FIELDS_PER_PAGE);
        (0..count).map(move |page| {
            let label = if count > 1 { format!("{title} {}/{count}", page + 1) } else { title.clone() };
            (group.as_str(), page, label)
        })
    })
}

pub(super) fn section_id(group: &str, page: usize) -> String {
    format!("group:{group}:{page}")
}

/// 🪵️ Builds the current section from authored properties and keeps adjacent pages reachable.
pub(super) fn render(kind: &ObjectKind, section: &str, labels: &SourcingLabels, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let german = locale == Locale::De;
    let mut nodes = vec![line("sourcing-details-name", &catalog_kind_name(kind, locale))?];
    if let Some(details) = object_details(kind, locale) {
        let pages: Vec<_> = pages(&details).collect();
        let at = pages.iter().position(|(group, page, _)| section_id(group, *page) == section).unwrap_or(0);
        if let Some((group, page, _)) = pages.get(at) {
            let mut select = ui::select(ui_text(section_id(group, *page))?);
            let (entries, hidden) = listed(pages.iter().enumerate().collect(), SECTIONS, |(place, _)| place.abs_diff(at) <= 1);
            for (_, (group, page, title)) in entries {
                select = select.try_item(ui_text(section_id(group, *page))?, ui_label(title)?).map_err(refused)?;
            }
            nodes.push(finish(bound(select, Trigger::Change, "showDetailsSection", &[])?, "sourcing-details-section", labels.section.as_str())?);
            if hidden > 0 {
                nodes.push(line("sourcing-details-section-hidden", &hidden_text(hidden, german))?);
            }
            for row in details.rows.iter().filter(|row| row.group == *group).skip(page * FIELDS_PER_PAGE).take(FIELDS_PER_PAGE) {
                nodes.push(field(&kind.id, row, labels, german).or_else(|_| unshown(&format!("sourcing-row-{}-unshown", row.name), &row.label, german))?);
            }
        }
        if !details.issues.is_empty() {
            nodes.push(line("sourcing-details-issues", &warning_text(&details.issues.join(" · "), german))?);
        }
    } else {
        nodes.push(line("sourcing-details-undescribed", labels.not_described.as_str())?);
    }
    stack("sourcing-details-properties", nodes)
}
`;
const previousGroups = `        for (group, title) in &details.groups {
            let pages = details.rows.iter().filter(|row| &row.group == group).count().div_ceil(FIELDS_PER_PAGE);
            sections.extend((0..pages).map(|page| (Section::Fields { group: group.clone(), page }, numbered(title, page, pages))));
        }`;
if (!original.includes(previousGroups)) throw new Error("Missing authored Details sections");
let trimmed = original.replace(section("//#region 🔖️Building", "//#region 🔖️Attachments"), button + drop).replace(pageSize.replace("pub(super) const", "pub const"), "").replace(previousGroups, `        sections.extend(fields::pages(details).map(|(group, page, title)| (Section::Fields { group: group.to_string(), page }, title)));`);
trimmed = trimmed.replace("format!(\"group:{group}:{page}\")", "fields::section_id(group, *page)");
trimmed = trimmed.replace("use semio_ui_locale::LocalizedLabel;","use semio_ui_locale::LocalizedLabel;\n\n#[path = \"🎛️fields/🦀️.rs\"]\nmod fields;\nuse fields::{bound, column, Companions, field, finish, grouped_control, line, oversized_text, refused, retained_text_control, stack, ui_label, ui_text, unshown, FIELDS_PER_PAGE};\n#[cfg(test)]\nuse fields::{choice_options, control, field_step, number_limits, range_slider};");
trimmed = trimmed.replace("use crate::editor::sourcing::editor_vocabulary::{sourcing_action, ui_value_map, ui_value_text, MAXIMUM_STORED_TEXT_BYTES};","use crate::editor::sourcing::editor_vocabulary::MAXIMUM_STORED_TEXT_BYTES;");
trimmed = trimmed.replace("use semio_plugin::plugin_app_close_prelude::InputKind;\n","");
trimmed = trimmed.replace("use semio_plugin::UiFixedList;\n","");
trimmed = trimmed.replace("use semio_plugin::UiValue;\n","");
fs.mkdirSync(path.dirname(next), { recursive: true });
fs.writeFileSync(next, imports + "\n" + pageSize + "\n" + shared + render, { flag: "wx" });
fs.writeFileSync(old, trimmed);
