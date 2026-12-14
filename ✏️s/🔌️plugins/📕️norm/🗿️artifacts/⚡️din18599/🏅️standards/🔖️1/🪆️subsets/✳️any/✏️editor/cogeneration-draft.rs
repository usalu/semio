//! ⚡ Localized evidence entry for the annual heat-led motor cogeneration balance.

use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_checks::documented_annual_cogeneration;
use semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence;
use semio_s_plugin_norm_app_surface::{action_args_map, handcrafted_panels::stack, render_text, ui_value_text};
use semio_ui_locale::Locale;

pub(crate) const DRAFT_PATH: &str = "renewables.heatLedCogenerationDraft";
const LABELS: [[&str; 8]; 2] = [
    ["Heat-led motor operation", "Annual delivered heat (kWh)", "Network efficiency", "Cogeneration heat share", "Electricity-to-heat ratio", "Cogeneration total efficiency", "Peak heat efficiency", "Design reference"],
    ["Wärmegeführter Motorbetrieb", "Gelieferte Jahreswärme (kWh)", "Netznutzungsgrad", "KWK-Deckungsanteil", "Stromkennzahl", "KWK-Gesamtnutzungsgrad", "Nutzungsgrad Spitzenlast", "Planungsnachweis"],
];

pub(crate) fn parse(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let mut value = |index: usize| {
        let (key, value) = lines.next()?.split_once('=')?;
        LABELS.iter().any(|labels| labels[index] == key.trim()).then(|| value.trim())
    };
    let heat_led = matches!(value(0)?, "yes" | "ja");
    let mut number = |index| value(index)?.replace(',', ".").parse::<f64>().ok();
    let mut evidence = HeatLedCogenerationEvidence {
        heat_led,
        annual_delivered_heat_kwh: number(1)?,
        network_efficiency: number(2)?,
        cogeneration_heat_share: number(3)?,
        electricity_to_heat_ratio: number(4)?,
        cogeneration_total_efficiency: number(5)?,
        peak_heat_efficiency: number(6)?,
        reference: String::new(),
    };
    let reference = value(7)?;
    evidence.reference = if reference.starts_with('"') {
        semio_framework_pack_json::from_json_str(reference, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?
    } else {
        reference.into()
    };
    if lines.next().is_some() { return None; }
    documented_annual_cogeneration(&evidence)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn draft(evidence: Option<&HeatLedCogenerationEvidence>, locale: Locale) -> String {
    let german = locale == Locale::De;
    let labels = &LABELS[usize::from(german)];
    let decimal = |value: f64| if german { value.to_string().replace('.', ",") } else { value.to_string() };
    let values = evidence.map(|item| [
        match (item.heat_led, german) { (true, false) => "yes", (true, true) => "ja", (false, false) => "no", (false, true) => "nein" }.into(),
        decimal(item.annual_delivered_heat_kwh),
        decimal(item.network_efficiency),
        decimal(item.cogeneration_heat_share),
        decimal(item.electricity_to_heat_ratio),
        decimal(item.cogeneration_total_efficiency),
        decimal(item.peak_heat_efficiency),
        semio_framework_pack_json::to_json_string(&item.reference),
    ]).unwrap_or_default();
    labels.iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

pub(crate) fn render(evidence: Option<&HeatLedCogenerationEvidence>, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let (apply, discard, conflict, applying, cancel, failed, syntax, validation, path, line, column, instructions) = match locale {
        Locale::En => ("Save cogeneration evidence", "Discard", "The document changed. Copy or discard the draft before saving.", "Saving…", "Cancel", "Saving failed. The draft is retained.", "Invalid cogeneration evidence.", "Check the heat-led operation, annual heat, factors and design reference.", "Path", "Line", "Column", "Use annual heat delivered downstream of the plant network, fractions for heat share and efficiencies, and gross calorific values for both generators. Use a project reference and confirm yes for heat-led motor operation. Enter remove to clear."),
        Locale::De => ("KWK-Nachweis speichern", "Verwerfen", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen.", "Speichern läuft …", "Abbrechen", "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten.", "Ungültiger KWK-Nachweis.", "Wärmeführung, Jahreswärme, Faktoren und Planungsnachweis prüfen.", "Pfad", "Zeile", "Spalte", "Gelieferte Jahreswärme hinter dem Anlagennetz, Anteile als Dezimalzahlen und Nutzungsgrade beider Erzeuger auf Brennwertbasis eingeben. Planungsnachweis angeben und wärmegeführten Motorbetrieb mit ja bestätigen. Zum Löschen entfernen eingeben."),
    };
    let arguments = action_args_map(vec![("path", ui_value_text(DRAFT_PATH)?)])?;
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: "din18599-cogeneration-evidence".into(),
        text: draft(evidence, locale),
        language: None,
        action_id: "setField".into(),
        argument: "valueJson".into(),
        arguments: Some(arguments),
        publication_revision: revision,
        apply_label: apply.into(),
        discard_label: discard.into(),
        conflict_label: conflict.into(),
        applying_label: applying.into(),
        cancel_label: cancel.into(),
        failed_label: failed.into(),
        syntax_error_label: syntax.into(),
        validation_error_label: validation.into(),
        path_label: path.into(),
        line_label: line.into(),
        column_label: column.into(),
    }, locale, "Annual cogeneration evidence", "Jährlicher KWK-Nachweis")?;
    stack(vec![render_text(instructions)?, editor])
}
