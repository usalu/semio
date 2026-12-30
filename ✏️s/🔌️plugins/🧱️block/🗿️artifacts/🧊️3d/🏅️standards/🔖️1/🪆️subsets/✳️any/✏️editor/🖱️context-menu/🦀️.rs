//! 🖱️ Context menu of the viewport and the document tree: what can be done with what the pointer is on, else with the selection.

use super::*;
use semio_framework_pack_json::json;
use semio_s_artifact_block_3d_editor_terminology::Block3dLabels;

fn row(id: impl Into<String>, label: impl Into<String>, icon: &str, action: &str, args: Option<Value>, destructive: bool) -> semio_plugin::ContextMenuItemSpec {
    semio_plugin::ContextMenuItemSpec {
        id: id.into(),
        label: Some(label.into()),
        icon: Some(icon.into()),
        action: Some(action.into()),
        args: args.map(|value| semio_framework_pack_json::to_dsl_value(&value)),
        destructive: destructive.then_some(true),
        ..Default::default()
    }
}

/// 🎯️ The targets the menu acts on: the pointed row alone when it lies outside the selection, else the whole selection.
pub(super) fn targets(request: &semio_plugin::ContextMenuRequest, selected: &[String]) -> Vec<String> {
    let surface = request.surface.as_ref();
    let mut held: Vec<String> = selected.to_vec();
    if held.is_empty() {
        held = surface.map_or_else(Vec::new, |surface| surface.selection.iter().flat_map(|group| group.ids.iter().map(|id| target(&group.domain, id))).collect());
    }
    match surface.and_then(|surface| surface.hits.first()).map(|hit| target(&hit.domain, &hit.id)) {
        Some(hit) if !held.contains(&hit) => vec![hit],
        _ => held,
    }
}

fn target(domain: &str, id: &str) -> String {
    if id.starts_with("vortex:") || id.starts_with("surface:") {
        id.to_string()
    } else if domain == BLOCK3D_GRANULARITY_VORTEX {
        format!("vortex:{}", id.rsplit(':').next().unwrap_or(id))
    } else {
        format!("surface:{id}")
    }
}

/// 📏️ The rows one menu level shows before the organizer folds the rest into a group it cannot name.
const MENU_ROWS: usize = 9;

/// 📤️ One export entry per format, mesh formats first and the other formats in their own submenu, so that no entry writes a
/// format the person did not choose. The formats and their words are those of the export command's form.
fn export_menu<'a>(menu: semio_plugin::Menu<'a>, labels: &Block3dLabels, view_state: &semio_plugin::ViewModel) -> semio_plugin::Menu<'a> {
    let format = semio_s_plugin_block_exchange::brep_format_arg();
    let semio_framework::ArgSchema::String { options, .. } = &format.schema else { return menu };
    let mesh = |value: &str| semio_s_plugin_block_exchange::mesh_export::MESH_FILE_FORMATS.contains(&value);
    let entry = |menu: semio_plugin::Menu<'a>, option: &semio_framework::ActionArgOption| {
        menu.item(row(format!("export:{}", option.value), option.label.resolve(view_state.terminology, view_state.locale), "download", "exportSnapshot", Some(json!({ "format": option.value.as_str() })), false))
    };
    menu.submenu("export", labels.export_file.as_str(), "download", |submenu| {
        options.iter().filter(|option| mesh(&option.value)).fold(submenu, entry)
            .submenu("export-more", labels.more_formats.as_str(), "download", |more| options.iter().filter(|option| !mesh(&option.value)).fold(more, entry))
    })
}

/// 🎨️ One row per vortex kind; past [`MENU_ROWS`] the list continues in a submenu.
fn kind_rows<'a>(menu: semio_plugin::Menu<'a>, kinds: &[semio_s_artifact_block_3d_model::Block3dVortexKind], ids: &[String], labels: &Block3dLabels) -> semio_plugin::Menu<'a> {
    let direct = if kinds.len() > MENU_ROWS { MENU_ROWS - 1 } else { kinds.len() };
    let menu = kinds[..direct].iter().fold(menu, |menu, kind| menu.item(row(format!("kind:{}", kind.id), kind.label.as_str(), "circle-dot", "patchVortex", Some(json!({ "ids": ids.to_vec(), "field": "vortexKind", "value": kind.id.as_str() })), false)));
    if direct == kinds.len() {
        return menu;
    }
    menu.submenu("more-kinds", labels.more_kinds.as_str(), "circle-dot", |more| kind_rows(more, &kinds[direct..], ids, labels))
}

pub(super) fn items(request: &semio_plugin::ContextMenuRequest, snapshot: &Block3dSnapshot, selected: &[String], labels: &Block3dLabels, view_state: &semio_plugin::ViewModel, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
    let ids = targets(request, selected);
    let vortices = selection::selected_vortices(snapshot, &ids).len();
    let representations = selection::selected_representations(snapshot, &ids).len();
    let count = vortices + representations;
    let mut menu = semio_plugin::Menu::of(registry, view_state);
    if count == 0 {
        menu = menu
            .item(row("add-vortex", labels.add_vortex.as_str(), "circle-dot", "addVortex", None, false))
            .item(row("add-vortex-kind", labels.add_vortex_kind.as_str(), "plus", "addVortexKind", None, false))
            .item(row("add-representation", labels.add_representation.as_str(), "box", "addRepresentation", None, false))
            .item(row("import-mesh", labels.import_mesh.as_str(), "upload", "openImportMesh", None, false))
            .item(row("import", labels.import_file.as_str(), "upload", "openImportSnapshot", None, false));
        return export_menu(menu, labels, view_state).build();
    }
    menu = menu.item(row("duplicate", labels.duplicate.as_str(), "copy", "duplicateSelection", Some(json!({ "ids": ids.clone() })), false));
    if vortices > 0 {
        menu = menu.item(row("focus", labels.focus.as_str(), "crosshair", "focusSelection", Some(json!({ "ids": ids.clone() })), false));
        menu = menu.item(row("flip", labels.flip_direction.as_str(), "undo", "patchVortex", Some(json!({ "ids": ids.clone(), "field": "flip" })), false));
        let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(snapshot);
        if !kinds.is_empty() {
            menu = menu.submenu("kind", labels.kind.as_str(), "circle-dot", |submenu| kind_rows(submenu, &kinds, &ids, labels));
        }
    }
    let (one, many) = if representations == 0 {
        (&labels.delete_vortex, &labels.delete_vortices)
    } else if vortices == 0 {
        (&labels.delete_representation, &labels.delete_representations)
    } else {
        (&labels.delete_entries, &labels.delete_entries)
    };
    let delete = if count == 1 { one.as_str().to_string() } else { format!("{} ({count})", many.as_str()) };
    menu.item(row("delete", delete, "trash", "deleteSelection", Some(json!({ "ids": ids })), true)).build()
}
