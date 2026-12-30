//! 🏷️ Ids, window layout and labels of the norm app surface. See [`super`].

use semio_plugin::WindowLayoutNode;
use semio_s_plugin_norm_compliance::UnitId;
use super::*;

//#region 🔖️Ids
/// 🆔️ The single mode every norm app's editor declares.
pub const MODE_EDIT: &str = "edit";

/// 🆔️ The single mode every norm app's viewer declares (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET).
pub const MODE_VIEW: &str = "view";

/// 🆔️ The checks tree every norm results window renders, its summary section and its one windowed check section.
pub const NORM_CHECKS_TREE_ID: &str = "norm-checks";

pub const NORM_CHECKS_SUMMARY_ID: &str = "norm-checks.summary";

pub const NORM_CHECKS_SECTION_ID: &str = "norm-checks.list";
//#endregion 🔖️Ids

/// 📎️ Norm applications own no config or presence facets; Results-window config is registered separately.
pub fn app_schema_descriptor() -> semio_framework_schema_registry::AppSchemaDescriptor {
    semio_framework_schema_registry::AppSchemaDescriptor {
        id: "s.norm.norm",
        config: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: "", proto: "" },
        presence: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: "", proto: "" },
    }
}

//#region 🔖️ViewerManifest
/// ✏️ The `view` mode definition — identical for all fifteen viewers, the read-only counterpart of
/// `edit_mode_definition`.
pub fn view_mode_definition() -> ModeDefinition {
    ModeDefinition { id: MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Single full-pane window layout — every norm viewer has exactly one window (the compliance
/// report table), so there is no quadrant/split layout to allocate.
pub fn single_window_layout(window_kind_id: &str, title: &str) -> WindowLayout {
    WindowLayout {
        root: WindowLayoutNode::Stack { size: None,
            active_window_id: None,
            children: vec![WindowLayoutNode::Window { window_kind_id: window_kind_id.into(), title: Some(title.into()), instance_id: None, template_id: None, corner: None }],
        },
    }
}

/// 📊️ `TableWindowKit` column headers for a norm `CheckReport` — the accessible table twin of the checks window.
pub fn report_table_columns(locale: Locale) -> Vec<String> {
    let terminology = Terminology::Native;
    vec![
        LocalizedLabel::native("Part", "Teil").resolve(terminology, locale).into(),
        LocalizedLabel::native("Clause", "Klausel").resolve(terminology, locale).into(),
        LocalizedLabel::native("Subject", "Gegenstand").resolve(terminology, locale).into(),
        LocalizedLabel::native("Status", "Status").resolve(terminology, locale).into(),
        LocalizedLabel::native("Utilization", "Ausnutzung").resolve(terminology, locale).into(),
        LocalizedLabel::native("Title", "Titel").resolve(terminology, locale).into(),
        LocalizedLabel::native("Remedy", "Abhilfe").resolve(terminology, locale).into(),
    ]
}

/// 📊️ `TableWindowKit` rows for a norm `CheckReport` — columns matching [`report_table_columns`]; a check that compared nothing shows a dash as its utilisation.
pub fn report_table_rows(report: &CheckReport, locale: Locale) -> Vec<Vec<String>> {
    let protocol_locale = protocol_locale(locale);
    report
        .checks
        .iter()
        .map(|check| {
            let remedy = check
                .remedies
                .first()
                .map(|remedy| remedy.action.resolve(&protocol_locale).to_string())
                .unwrap_or_default();
            vec![
                check.part.clone(),
                check.clause.text(&locale),
                check.subject.label.resolve(&protocol_locale).to_string(),
                status_label(check.status, locale),
                check.rated_utilisation().map_or_else(|| "—".to_string(), |ratio| format!("{ratio:.2}")),
                check.title.resolve(&protocol_locale).to_string(),
                remedy,
            ]
        })
        .collect()
}
//#endregion 🔖️ViewerManifest

//#region 🔖️LocaleChrome
/// 🗣️ Maps the shell [`Locale`] onto the protocol axis [`LocalizedCopy`] resolves against.
pub fn protocol_locale(locale: Locale) -> Locale {
    match locale {
        Locale::En => Locale::En,
        Locale::De => Locale::De,
    }
}

/// 🏷️ Localized chrome string from a fixed en/de pair.
pub fn chrome(en: &str, de: &str, locale: Locale) -> String {
    LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string()
}

/// ✅️ Localized status chip text.
pub fn status_label(status: CheckStatus, locale: Locale) -> String {
    let (en, de) = status.words();
    chrome(en, de, locale)
}

/// 📐️ Formats a SI [`Quantity`] with a natural display unit for the kind.
pub fn format_quantity(quantity: &Quantity) -> String {
    let registered = |unit: UnitId| format!("{:.3} {}", unit.from_si(quantity.value), unit.symbol());
    match quantity.kind {
        QuantityKind::Force => format!("{:.3} kN", quantity.value / 1_000.0),
        QuantityKind::Stress | QuantityKind::Pressure => format!("{:.3} MPa", quantity.value / 1_000_000.0),
        QuantityKind::Length => {
            if quantity.value.abs() > 0.0 && quantity.value.abs() < 1.0 {
                format!("{:.1} mm", quantity.value * 1_000.0)
            } else {
                format!("{:.3} m", quantity.value)
            }
        }
        QuantityKind::Area => format!("{:.3} m²", quantity.value),
        QuantityKind::Volume => format!("{:.3} m³", quantity.value),
        QuantityKind::HeatTransferCoefficient => format!("{:.3} W/(m²K)", quantity.value),
        QuantityKind::ThermalResistance => format!("{:.3} m²K/W", quantity.value),
        QuantityKind::ThermalConductivity => format!("{:.3} W/(m·K)", quantity.value),
        QuantityKind::Energy => registered(UnitId::KilowattHour),
        QuantityKind::EnergyPerArea => registered(UnitId::KilowattHourPerSquareMetre),
        QuantityKind::PowerPerPerson => registered(UnitId::KilowattHourPerPersonYear),
        QuantityKind::Power => format!("{:.3} W", quantity.value),
        QuantityKind::FanPower => registered(UnitId::WattPerCubicMetrePerSecond),
        QuantityKind::Moment => format!("{:.3} kN·m", quantity.value / 1_000.0),
        QuantityKind::Mass => format!("{:.3} kg", quantity.value),
        QuantityKind::MassPerArea => registered(UnitId::KilogramPerSquareMetre),
        QuantityKind::Time => format!("{:.3} s", quantity.value),
        QuantityKind::Temperature => format!("{:.2} {}", UnitId::Celsius.from_si(quantity.value), UnitId::Celsius.symbol()),
        QuantityKind::TemperatureDifference => format!("{:.2} K", quantity.value),
        QuantityKind::Acceleration => format!("{:.3} m/s²", quantity.value),
        QuantityKind::Velocity => format!("{:.3} m/s", quantity.value),
        QuantityKind::AirPermeability => format!("{:.3} m³/(m²h)", quantity.value),
        QuantityKind::VentilationRate => format!("{:.3} 1/h", quantity.value),
        QuantityKind::Dimensionless => format!("{:.3}", quantity.value),
    }
}

/// 🆔️ Editor controller id for a norm variant (`s.<owner>.<variant>@1/*#editor`), `owner` being the plugin that declares the family.
pub fn editor_controller_id(owner: &str, variant: &str) -> String {
    format!("s.{owner}.{variant}@1/*#editor")
}
//#endregion 🔖️LocaleChrome

//#region 🔖️FaultNotices
/// 📢️ The localized notice of every refusal and warning code the norm editors raise (`norm.editor.*`), the table each norm editor and viewer declares as `fault_notices`; one fixed sentence per code, never the English developer detail.
pub fn norm_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        [
            ("norm.editor.unhandled-action", "The norm editor does not handle this action.", "Der Norm-Editor verarbeitet diese Aktion nicht."),
            ("norm.editor.value-refused", "The document does not accept this value. Nothing was changed.", "Das Dokument nimmt diesen Wert nicht an. Es wurde nichts geändert."),
            ("norm.editor.value-path", "The field path is not valid.", "Der Feldpfad ist ungültig."),
            ("norm.editor.set-field-value", "The value does not fit this field.", "Der Wert passt nicht zu diesem Feld."),
            ("norm.editor.set-active-example-invalid", "This example is not available.", "Dieses Beispiel ist nicht verfügbar."),
            ("norm.editor.insert-item-value", "The row could not be inserted.", "Die Zeile konnte nicht eingefügt werden."),
            ("norm.editor.set-fields-args", "The live edit arguments are incomplete or malformed.", "Die Argumente der Live-Änderung sind unvollständig oder fehlerhaft."),
            ("norm.editor.insert-placement", "The item could not be placed at this position.", "Das Element konnte an dieser Position nicht platziert werden."),
            ("norm.editor.edit-unresolved", "The edit could not be resolved against the document.", "Die Änderung konnte im Dokument nicht aufgelöst werden."),
            ("norm.editor.apply-remedy-option-type", "The chosen remedy option has the wrong type.", "Die gewählte Abhilfe-Variante hat den falschen Typ."),
            ("norm.editor.apply-remedy-uint", "The remedy value must be a non-negative whole number.", "Der Abhilfewert muss eine nicht negative ganze Zahl sein."),
            ("norm.editor.apply-remedy-int", "The remedy value must be a whole number.", "Der Abhilfewert muss eine ganze Zahl sein."),
            ("norm.editor.apply-remedy-not-applicable", "This remedy cannot be applied to the check.", "Diese Abhilfe kann auf den Nachweis nicht angewendet werden."),
            ("norm.editor.apply-remedy-missing-remedy", "The check offers no such remedy.", "Der Nachweis bietet diese Abhilfe nicht an."),
            ("norm.editor.apply-remedy-missing-option", "The remedy offers no such option.", "Die Abhilfe bietet diese Variante nicht an."),
            ("norm.editor.apply-remedy-missing-check", "The check no longer exists.", "Der Nachweis existiert nicht mehr."),
            ("norm.editor.apply-remedy-empty-path", "The remedy names no field to change.", "Die Abhilfe nennt kein zu änderndes Feld."),
            ("norm.editor.apply-remedy-remove-path", "A removing remedy must target a list row.", "Eine entfernende Abhilfe muss auf eine Listenzeile zielen."),
            ("norm.editor.entity-delete-empty", "Select at least one row to delete.", "Mindestens eine Zeile zum Löschen auswählen."),
            ("norm.editor.entity-delete-unknown", "A selected row no longer exists, so nothing was deleted.", "Eine ausgewählte Zeile existiert nicht mehr, daher wurde nichts gelöscht."),
            ("norm.exchange.format", "This file format is not supported.", "Dieses Dateiformat wird nicht unterstützt."),
            ("norm.exchange.locale", "Choose English or German for the report.", "Für den Bericht Englisch oder Deutsch wählen."),
            ("norm.exchange.schema", "The input schema of this norm cannot be read.", "Das Eingabeschema dieser Norm ist nicht lesbar."),
            ("norm.exchange.write", "The file could not be written.", "Die Datei konnte nicht geschrieben werden."),
            ("norm.exchange.read", "The file could not be read as inputs of this norm.", "Die Datei ließ sich nicht als Eingaben dieser Norm lesen."),
            ("norm.exchange.unreached", "Some fields of the file cannot be set, so nothing was imported.", "Einige Felder der Datei lassen sich nicht setzen, daher wurde nichts importiert."),
            ("norm.editor.remedy-removes-row", "This remedy removes a row and writes no value.", "Diese Abhilfe entfernt eine Zeile und schreibt keinen Wert."),
            ("norm.editor.whole-number", "This field takes whole numbers only, within its range. The entry was not applied.", "Dieses Feld nimmt nur ganze Zahlen in seinem zulässigen Bereich an. Die Eingabe wurde nicht übernommen."),
            ("norm.editor.invalid-position", "This position is not valid, so nothing was changed.", "Diese Position ist ungültig, daher wurde nichts geändert."),
            ("norm.editor.action-args", "The action could not be read, so nothing was changed.", "Die Aktion ließ sich nicht lesen, daher wurde nichts geändert."),
            ("norm.editor.remedy-preview-structural", "A remedy that adds or removes rows has no preview.", "Eine Abhilfe, die Zeilen hinzufügt oder entfernt, hat keine Vorschau."),
            ("norm.editor.apply-remedy-invalid-bundle", "The changes of this remedy do not fit together, so none was made.", "Die Änderungen dieser Abhilfe passen nicht zusammen, daher wurde keine vorgenommen."),
            ("norm.editor.entity-args", "The selected rows could not be read, so nothing was changed.", "Die ausgewählten Zeilen ließen sich nicht lesen, daher wurde nichts geändert."),
            ("norm.editor.entity-copy", "The selected rows could not be copied.", "Die ausgewählten Zeilen konnten nicht kopiert werden."),
            ("norm.editor.entity-edit", "The selected rows could not be changed.", "Die ausgewählten Zeilen konnten nicht geändert werden."),
            ("norm.editor.evaluation-args", "The calculation could not be started with these settings.", "Die Berechnung ließ sich mit diesen Einstellungen nicht starten."),
            ("norm.view.host-route", "This action is not available here.", "Diese Aktion ist hier nicht verfügbar."),
            ("norm.editor.remedy-inserts-row", "This remedy adds a row and writes no value.", "Diese Abhilfe fügt eine Zeile hinzu und schreibt keinen Wert."),
            ("norm.editor.apply-remedy-insert-path", "This remedy names no list to add a row to.", "Diese Abhilfe nennt keine Liste, in die eine Zeile eingefügt wird."),
            ("norm.editor.apply-remedy-insert-row", "The row this remedy adds is incomplete.", "Die Zeile, die diese Abhilfe einfügt, ist unvollständig."),
            ("norm.view.unknown-layer", "The view has no such layer.", "Die Ansicht hat keine solche Ebene."),
            ("norm.view.unknown-load-case", "The view has no such load case.", "Die Ansicht hat keinen solchen Lastfall."),
        ]
        .into_iter()
        .map(|(code, en, de)| (code, LocalizedLabel::native(en, de)))
        .collect()
    });
    NOTICES.as_slice()
}
//#endregion 🔖️FaultNotices

/// 🖐️ The window actions that open and close the touch Edit menu (the shell answers a long press with the first); both become `viewportTouchMenu` of `viewportAct`.
pub const TOUCH_MENU_OPEN: &str = "norm.touch.menu-open";
pub const TOUCH_MENU_CLOSE: &str = "norm.touch.menu-close";

/// 🖐️ The window action a double tap raises: it toggles the camera between the whole scene and the selected entities (`viewportTouchFrame` of `viewportAct`).
pub const TOUCH_FRAME_SELECTION: &str = "norm.touch.frame-selection";

//#region 🔖️ArtifactKind
/// 🗿️ A norm artifact kind — Data × Value document per owner-table (IO coverage lattice). `artifact_schema` is the
/// family's DOCUMENT_SCHEMA — the ONE schema identity the hub's codec rows, open targets and genesis key on (the same
/// value `norm_io` declares); the former `norm.<variant>.document` media string stays declared as `source_format`.
pub fn artifact_kind_spec(variant: &str, label: &str, artifact_schema: &str) -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: artifact_kind_id(variant),
        label: LocalizedLabel::data(label),
        source_format: format!("norm.{variant}.document"),
        component_kind: "norm".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        schema: artifact_schema.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}

/// 🆔️ `computation.norm.<variant>` — the artifact kind id `report:out` pins itself to.
pub fn artifact_kind_id(variant: &str) -> String {
    format!("computation.norm.{variant}")
}
//#endregion 🔖️ArtifactKind
