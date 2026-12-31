//! 📊️ Immediate bounded metrics for the selected source and listener.

use semio_acoustic_simulation::{BandMetrics, Pair, Scene};
use semio_plugin::app::TableView;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren};
use semio_plugin::{ui_assembly_error, BuiltNode, Locale, UiAssemblyResult};
use semio_ui_contract::{column, text, BuiltChildren, Label, UiText};

fn display(value: Option<f64>, factor: f64, locale: Locale) -> String {
    match value.filter(|v| v.is_finite()) {
        Some(value) => {
            let formatted = format!("{:.3}", value * factor);
            if matches!(locale, Locale::De) { formatted.replace('.', ",") } else { formatted }
        }
        None => "—".into(),
    }
}

fn row(label: String, values: [Option<f64>; 8], locale: Locale) -> Vec<String> {
    let factors = [1.0, 1.0, 1.0, 1.0, 1.0, 100.0, 1.0, 1000.0];
    std::iter::once(label).chain(values.into_iter().zip(factors).map(|(value, factor)| display(value, factor, locale))).collect()
}

fn band_row(band: &BandMetrics, locale: Locale) -> Vec<String> {
    row(band.frequency.to_string(), [band.edt, band.t20, band.t30, band.clarity50, band.clarity80, band.definition50, band.direct_to_reverberant, band.centre_time], locale)
}

fn table(pair: &Pair, locale: Locale) -> TableView {
    let mut rows = vec![row(semio_plugin::surface_name(locale, "Broadband", "Breitband").into(), [pair.edt, pair.t20, pair.t30, pair.clarity50, pair.clarity80, pair.definition50, pair.direct_to_reverberant, pair.centre_time], locale)];
    rows.extend(pair.metrics_by_band.iter().map(|band| band_row(band, locale)));
    TableView { columns: vec![semio_plugin::surface_name(locale, "Frequency (Hz)", "Frequenz (Hz)").into(), "EDT (s)".into(), "T20 (s)".into(), "T30 (s)".into(), "C50 (dB)".into(), "C80 (dB)".into(), "D50 (%)".into(), "DRR (dB)".into(), "Ts (ms)".into()], rows }
}

fn selected_pair(scene: &Scene, ordinals: (u16, u16)) -> Option<Pair> {
    let (source, receiver) = ordinals;
    let selected = Scene { room: scene.room.clone(), sources: vec![scene.sources.get(usize::from(source))?.clone()], receivers: vec![scene.receivers.get(usize::from(receiver))?.clone()] };
    semio_acoustic_simulation::simulate(&selected).ok()?.pairs.into_iter().next()
}

fn line(id: &str, message: &str) -> UiAssemblyResult<BuiltNode> {
    text(Label(UiText::clipped(message))).try_id(id).map_err(|_| ui_assembly_error("acoustic.metrics.status-id"))?.try_build().map_err(|_| ui_assembly_error("acoustic.metrics.status"))
}

/// 📊️ Renders only the chosen source and listener from the current room.
pub(super) fn render_selected(scene: Option<&Scene>, ordinals: Option<(u16, u16)>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(pair) = scene.zip(ordinals).and_then(|(scene, ordinals)| selected_pair(scene, ordinals)) else {
        return line("acoustic.metrics.status", semio_plugin::surface_name(locale, "Metrics unavailable for the selected source and listener.", "Für die ausgewählte Quelle und Hörposition sind keine Kennwerte verfügbar."));
    };
    let scope = match locale {
        Locale::En => format!("Direct path: {} m · {} ms", display(Some(pair.distance), 1.0, locale), display(Some(pair.direct.delay), 1000.0, locale)),
        Locale::De => format!("Direktschallweg: {} m · {} ms", display(Some(pair.distance), 1.0, locale), display(Some(pair.direct.delay), 1000.0, locale)),
    };
    let mut children = BuiltChildren::default();
    children.try_push(line("acoustic.metrics.status", &scope)?).map_err(|_| ui_assembly_error("acoustic.metrics.children"))?;
    let data = table(&pair, locale);
    children.try_push(line("acoustic.metrics.headings", &data.columns.join(" | "))?).map_err(|_| ui_assembly_error("acoustic.metrics.children"))?;
    for (index, row) in data.rows.iter().enumerate() {
        let mut node = line(&format!("acoustic.metrics.row.{index}"), &row.join(" | "))?;
        let description = data.columns.iter().zip(row).map(|(name, value)| format!("{name}: {value}")).collect::<Vec<_>>().join("; ");
        node.accessibility.label = Some(Label(UiText::clipped(&description)));
        children.try_push(node).map_err(|_| ui_assembly_error("acoustic.metrics.children"))?;
    }
    column().try_id("acoustic.metrics").map_err(|_| ui_assembly_error("acoustic.metrics.id"))?.try_children(children).map_err(|_| ui_assembly_error("acoustic.metrics.children"))?.try_build().map_err(|_| ui_assembly_error("acoustic.metrics.build"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_metrics_are_bounded_and_localized() {
        let scene = semio_acoustic_simulation::default_scene();
        let pair = selected_pair(&scene, (0, 0)).unwrap();
        assert!(selected_pair(&scene, (1, 0)).is_none());
        assert!(render_selected(None, None, Locale::En).is_ok());
        let en = table(&pair, Locale::En);
        let de = table(&pair, Locale::De);
        assert_eq!(en.columns.len(), 9);
        assert_eq!(en.rows.len(), 7);
        assert_eq!(en.rows[0][0], "Broadband");
        assert_eq!(de.rows[0][0], "Breitband");
        assert_eq!(en.rows[1][0], "125");
        assert_eq!(en.rows[6][0], "4000");
        assert_eq!(display(Some(0.5), 100.0, Locale::En), "50.000");
        assert_eq!(display(Some(0.5), 1000.0, Locale::De), "500,000");
        assert_eq!(display(None, 1.0, Locale::En), "—");
        for (i, row) in en.rows.iter().enumerate() { assert!(line(&format!("acoustic.metrics.row.{i}"), &row.join(" | ")).is_ok()); }
    }

    #[test]
    fn selected_pair_matches_shared_fixture() {
        let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/native-pair-metrics.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = super::super::AcousticSnapshot { revision: 1, scene: fixture.get("scene").unwrap().clone() };
        let selection = semio_framework_value::FromValue::from_value(fixture.get("selection").unwrap().clone()).unwrap();
        let ordinals = super::super::playback_config::ordinals(&snapshot, &selection).unwrap();
        assert_eq!(ordinals, (1, 1));
        let scene = super::super::super::wire::decode_scene(&snapshot.scene).unwrap();
        let pair = selected_pair(&scene, ordinals).unwrap();
        assert_eq!((&pair.source_id, &pair.receiver_id), (&"source-2".to_string(), &"receiver-2".to_string()));
        let expected = fixture.get("expected").unwrap();
        assert!((pair.distance - expected.get("distance").unwrap().as_f64().unwrap()).abs() < 1e-9);
        assert!((pair.direct.delay - expected.get("delay").unwrap().as_f64().unwrap()).abs() < 1e-9);
        let actual = table(&pair, Locale::En);
        for (index, row) in expected.get("rows").unwrap().as_array().unwrap().iter().enumerate() {
            for (column, value) in row.as_array().unwrap().iter().enumerate().skip(1) {
                let factor = [1.0, 1.0, 1.0, 1.0, 1.0, 100.0, 1.0, 1000.0][column - 1];
                assert_eq!(actual.rows[index][column], display(value.as_f64(), factor, Locale::En));
            }
        }
        assert!(render_selected(Some(&scene), Some(ordinals), Locale::En).is_ok());
    }

}
