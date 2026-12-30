//! 🔍️ Publication-checked product and variant Type 5 evidence entry on the property sheet.

use crate::drafts::{DraftCause, DraftFault, entries};
use semio_framework_pack_json::to_json_string;
use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_iso16757_model::{
    Iso16757Snapshot,
    part_1::{RecognitionAssessment, RecognitionResult, Type5Evidence, valid_type5_assessed_at},
    part_2::shape_fingerprint,
};
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, render_text, ui_value_text};
use semio_ui_locale::Locale;

const LABELS_EN: [&str; 4] = ["Geometry ID", "Recognition", "Assessor", "Assessed at (UTC)"];
const LABELS_DE: [&str; 4] = ["Geometrie-ID", "Erkennung", "Prüfperson", "Beurteilt am (UTC)"];

pub fn render(tree: BuiltNode, doc: &Iso16757Snapshot, picked: &[String], locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let focus = crate::handcrafted::projection::focus_from_picks(doc, picked);
    let Some(product) = doc.catalogue.products.iter().find(|product| Some(product.id.as_str()) == focus.product.as_deref()) else { return Ok(tree) };
    let variant = crate::handcrafted::projection::picked_type5_variant(doc, picked).map(|(_, variant)| variant);
    if !editable_target(&product.id) || variant.is_some_and(|variant| !editable_target(&variant.id)) {
        return Ok(tree);
    }
    let mut path = format!("catalogue.products[id={}]", product.id);
    if let Some(variant) = variant {
        path.push_str(&format!(".variants[id={}]", variant.id));
    }
    path.push_str(".type5Draft");
    let args = action_args_map(vec![("path", ui_value_text(&path)?)])?;
    let localized = |en, de| chrome(en, de, locale).into();
    let evidence = match variant {
        Some(variant) => variant.type5.as_ref(),
        None => product.type5.as_ref(),
    };
    let target = variant.map_or(product.id.as_str(), |variant| variant.id.as_str());
    let title_en = format!("Type 5 evidence for {target}");
    let title_de = format!("Typ-5-Nachweis für {target}");
    let refusal = || semio_plugin::PluginAssemblyError::new("ui.iso16757-type5", "Type 5 evidence layout failed / Darstellung des Typ-5-Nachweises fehlgeschlagen");
    let scope = match variant {
        Some(variant) => {
            let identity = semio_os_kernel::wire::encode_scoped_identity(&[&product.id, &variant.id]).map_err(|_| refusal())?;
            format!("variant-{identity}")
        }
        None => format!("product-{}", product.id),
    };
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: format!("iso16757-type5.{scope}"),
        text: draft_text(evidence, locale),
        language: None,
        action_id: "setField".into(),
        argument: "valueJson".into(),
        arguments: Some(args),
        publication_revision: revision,
        apply_label: localized("Save Type 5 evidence", "Typ-5-Nachweis speichern"),
        discard_label: localized("Discard", "Verwerfen"),
        conflict_label: localized("The document changed. Copy or discard the draft before saving.", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen."),
        applying_label: localized("Saving…", "Speichern läuft …"),
        cancel_label: localized("Cancel", "Abbrechen"),
        failed_label: localized("Saving failed. The draft is retained.", "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten."),
        syntax_error_label: localized("Use the labels in the draft.", "Die Feldbezeichnungen im Entwurf verwenden."),
        validation_error_label: localized("Check the geometry, variant and recognition evidence.", "Geometrie, Variante und Nachweis der Erkennung prüfen."),
        path_label: localized("Path", "Pfad"),
        line_label: localized("Line", "Zeile"),
        column_label: localized("Column", "Spalte"),
    }, locale, &title_en, &title_de)?;
    let guidance = render_text(&chrome(
        "Use the geometry ID from the geometry window. Enter recognized or not recognized with an assessor and UTC time, such as 2026-12-10T12:00:00Z. Clear all fields to remove the association.",
        "Die Geometrie-ID aus dem Geometriefenster verwenden. Erkannt oder nicht erkannt mit Prüfperson und UTC-Zeit angeben, z. B. 2026-12-10T12:00:00Z. Zum Entfernen der Zuordnung alle Felder leeren.",
        locale,
    ))?;
    let attestation = render_text(chrome(
        "Saving a recognition result records a new assessment of the current shape.",
        "Beim Speichern eines Erkennungsergebnisses wird die aktuelle Form neu als beurteilt dokumentiert.",
        locale,
    ))?;
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(vec![tree, crate::keyed("iso16757-type5.guidance", guidance)?, crate::keyed("iso16757-type5.attestation", attestation)?, editor])
}

fn draft_text(evidence: Option<&Type5Evidence>, locale: Locale) -> String {
    let assessment = evidence.and_then(|entry| entry.recognition.as_ref());
    let recognition = assessment.map_or("", |entry| match (entry.result, locale) {
        (RecognitionResult::Recognized, Locale::En) => "recognized",
        (RecognitionResult::NotRecognized, Locale::En) => "not recognized",
        (RecognitionResult::Recognized, Locale::De) => "erkannt",
        (RecognitionResult::NotRecognized, Locale::De) => "nicht erkannt",
    });
    let values = [evidence.map_or("", |entry| &entry.geometry_id), recognition, assessment.map_or("", |entry| &entry.assessor), assessment.map_or("", |entry| &entry.assessed_at)];
    let labels = if locale == Locale::De { LABELS_DE } else { LABELS_EN };
    labels.into_iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

/// 🎯️ The product a draft path belongs to and the path of its evidence; `None` when the product or variant is gone.
fn target_of<'a>(doc: &Iso16757Snapshot, path: &'a str) -> Option<(&'a str, String)> {
    let (product_id, target) = path.strip_prefix("catalogue.products[id=")?.strip_suffix(".type5Draft")?.split_once(']')?;
    if !editable_target(product_id) {
        return None;
    }
    let product = doc.catalogue.products.iter().find(|product| product.id == product_id)?;
    if !target.is_empty() {
        let variant = target.strip_prefix(".variants[id=")?.strip_suffix(']')?;
        if !editable_target(variant) || !product.variants.iter().any(|entry| entry.id == variant) {
            return None;
        }
    }
    Some((product_id, path.strip_suffix("Draft")?.to_owned()))
}

/// 🎯️ The field a draft writes and its evidence as JSON, or the first cause that refuses it.
pub fn resolve_draft(doc: &Iso16757Snapshot, path: &str, text: &str) -> Result<(String, String), DraftFault> {
    let (product_id, path) = target_of(doc, path).ok_or_else(|| DraftFault::whole(DraftCause::TargetMissing, path))?;
    let [geometry, recognition, assessor, time] = entries(text, &LABELS_EN, &LABELS_DE)?;
    if geometry.is_empty() {
        return if recognition.is_empty() && assessor.is_empty() && time.is_empty() { Ok((path, "null".into())) } else { Err(DraftFault::at(DraftCause::GeometryId, 1, geometry)) };
    }
    let result = match recognition.to_lowercase().as_str() {
        "" => None,
        "recognized" | "erkannt" => Some(RecognitionResult::Recognized),
        "not recognized" | "nicht erkannt" => Some(RecognitionResult::NotRecognized),
        _ => return Err(DraftFault::at(DraftCause::Recognition, 2, recognition)),
    };
    let recognition = if let Some(result) = result {
        if assessor.is_empty() {
            return Err(DraftFault::at(DraftCause::Assessor, 3, assessor));
        }
        if !valid_type5_assessed_at(time) {
            return Err(DraftFault::at(DraftCause::AssessedAt, 4, time));
        }
        Some(RecognitionAssessment {
            result,
            assessed_class_id: crate::handcrafted::projection::class_of(doc, product_id).ok_or_else(|| DraftFault::whole(DraftCause::ClassMissing, product_id))?,
            assessed_geometry_fingerprint: shape_fingerprint(&doc.geometry, geometry, 10_000, |_| true).map_err(|error| DraftFault::shape(&error, geometry, 1))?,
            assessor: assessor.into(),
            assessed_at: time.into(),
        })
    } else {
        if !assessor.is_empty() || !time.is_empty() {
            return Err(DraftFault::at(DraftCause::ResultMissing, 2, recognition));
        }
        None
    };
    let evidence = Type5Evidence { geometry_id: geometry.into(), recognition };
    Ok((path, to_json_string(&evidence)))
}

fn editable_target(id: &str) -> bool {
    !id.is_empty() && id.trim() == id && !id.contains(['[', ']', '=']) && !id.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_variant_loads_only_its_own_type5_evidence() {
        let mut document = Iso16757Snapshot::default();
        let product = &mut document.catalogue.products[0];
        product.type5 = Some(Type5Evidence { geometry_id: "product-geometry".into(), recognition: None });
        product.variants[0].type5 = Some(Type5Evidence { geometry_id: "variant-geometry".into(), recognition: None });
        let collection = crate::handcrafted::projection::type5_variant_collection(&product.id);
        let target = semio_os_kernel::wire::encode_scoped_identity(&[&collection, &product.variants[0].id]).unwrap();
        let picked = [target];
        let (product, variant) = crate::handcrafted::projection::picked_type5_variant(&document, &picked).unwrap();
        assert!(draft_text(variant.type5.as_ref(), Locale::En).contains("variant-geometry"));
        assert!(!draft_text(variant.type5.as_ref(), Locale::En).contains("product-geometry"));
        assert_eq!(crate::handcrafted::projection::focus_from_picks(&document, &picked).product.as_deref(), Some(product.id.as_str()));
    }

    #[test]
    fn localized_variant_draft_binds_the_current_class_and_shape() {
        let mut document = Iso16757Snapshot::default();
        let geometry = document.geometry.objects.keys().next().unwrap().clone();
        document.geometry.objects.get_mut(&geometry).unwrap().parameter_bindings = Default::default();
        let product = &document.catalogue.products[0];
        let variant = &product.variants[0].id;
        let path = format!("catalogue.products[id={}].variants[id={variant}].type5Draft", product.id);
        let draft = format!("Geometrie-ID = {geometry}\nErkennung = erkannt\nPrüfperson = Planung\nBeurteilt am (UTC) = 2026-12-10T12:00:00Z");
        let (target, json) = resolve_draft(&document, &path, &draft).unwrap();
        assert_eq!(target, format!("catalogue.products[id={}].variants[id={variant}].type5", product.id));
        let evidence = semio_framework_pack_json::from_json_str::<Type5Evidence>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let recorded = evidence.recognition.unwrap();
        assert_eq!(recorded.assessed_class_id, crate::handcrafted::projection::class_of(&document, &product.id).unwrap());
        assert_eq!(recorded.assessed_geometry_fingerprint, shape_fingerprint(&document.geometry, &geometry, 64, |_| true).unwrap());
        assert!(resolve_draft(&document, &path, &draft.replace("2026-12-10", "2026-02-29")).is_err());
        let clear = draft_text(None, Locale::En);
        assert_eq!(resolve_draft(&document, &path, &clear), Ok((target, "null".into())));
    }
}
