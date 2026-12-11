//! 📐️ Publication-checked symbolic geometry import for ISO 16757-5:2025 §5.3.

use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, render_text, ui_value_text};
use semio_ui_locale::Locale;

pub(crate) fn resolve_path(doc: &Iso16757Snapshot, path: &str) -> Option<String> {
    let id = path.strip_prefix("geometry.objects.")?.strip_suffix(".symbolicDraft")?;
    if !crate::handcrafted::projection::selector_safe(id) || !doc.geometry.objects.contains_key(id) { return None; }
    Some(format!("geometry.objects.{id}.symbolic"))
}

pub(crate) fn render(tree: BuiltNode, doc: &Iso16757Snapshot, picked: &[String], locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let focus = crate::handcrafted::projection::focus_from_picks(doc, picked);
    let Some(id) = focus.product.as_deref().and_then(|product| crate::handcrafted::projection::geometry_of(doc, product)) else { return Ok(tree) };
    if !crate::handcrafted::projection::selector_safe(&id) { return Ok(tree); }
    let Some(object) = doc.geometry.objects.get(&id) else { return Ok(tree) };
    let args = action_args_map(vec![("path", ui_value_text(&format!("geometry.objects.{id}.symbolicDraft"))?)])?;
    let localized = |en, de| chrome(en, de, locale).into();
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: format!("iso16757-symbolic.{id}"),
        text: semio_framework_pack_json::to_json_string(&object.symbolic), language: Some("json".into()),
        action_id: "setField".into(), argument: "valueJson".into(), arguments: Some(args), publication_revision: revision,
        apply_label: localized("Save symbolic geometry", "Symbolgeometrie speichern"),
        discard_label: localized("Discard", "Verwerfen"),
        conflict_label: localized("The document changed. Copy or discard the draft before saving.", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen."),
        applying_label: localized("Saving…", "Speichern läuft …"), cancel_label: localized("Cancel", "Abbrechen"),
        failed_label: localized("Saving failed. The draft is retained.", "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten."),
        syntax_error_label: localized("Enter valid JSON geometry.", "Gültige JSON-Geometrie eingeben."),
        validation_error_label: localized("Check the geometry node and its fields.", "Geometrieknoten und seine Felder prüfen."),
        path_label: localized("Path", "Pfad"), line_label: localized("Line", "Zeile"), column_label: localized("Column", "Spalte"),
    }, locale, "Symbolic geometry", "Symbolgeometrie")?;
    let guidance = render_text(chrome(
        "Import or edit a geometry node as JSON. For a one-metre rectangle on the XY plane use {\"node\":\"primitive\",\"kind\":\"box\",\"parameters\":{\"width\":1,\"height\":1,\"depth\":0}}. Enter null to remove it. The geometry check assesses supported static symbols separately.",
        "Einen Geometrieknoten als JSON importieren oder bearbeiten. Für ein ein Meter großes Rechteck in der XY-Ebene {\"node\":\"primitive\",\"kind\":\"box\",\"parameters\":{\"width\":1,\"height\":1,\"depth\":0}} verwenden. Zum Entfernen null eingeben. Die Geometrieprüfung beurteilt unterstützte statische Sinnbilder gesondert.", locale,
    ))?;
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(vec![tree, guidance, editor])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_current_safe_geometry_id_can_own_the_draft() {
        let doc = Iso16757Snapshot::reference_fixture();
        assert_eq!(resolve_path(&doc, "geometry.objects.geom-valve-50.symbolicDraft").as_deref(), Some("geometry.objects.geom-valve-50.symbolic"));
        assert!(resolve_path(&doc, "geometry.objects.missing.symbolicDraft").is_none());
        assert!(resolve_path(&doc, "geometry.objects.bad.id.symbolicDraft").is_none());
        assert!(resolve_path(&doc, "geometry.objects.geom-valve-50.shapeDraft").is_none());
    }
}
