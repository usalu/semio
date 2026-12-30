//! 🌬️ Localized documented air-treatment indicator draft.
use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
use semio_s_plugin_norm_app_surface::{action_args_map, handcrafted_panels::stack, render_text, ui_value_text};
use semio_ui_locale::Locale;

pub(crate) const DRAFT_PATH: &str = "airTreatmentEvidenceDraft";
const LABELS: [[&str; 7]; 2] = [
    ["Period", "Process", "Indicator kWh per m3/h", "Supply airflow m3/h", "Indicator source", "Airflow source", "Non-residential mechanical outdoor air"],
    ["Zeitraum", "Prozess", "Kennwert kWh je m3/h", "Zuluft m3/h", "Kennwertquelle", "Volumenstromquelle", "Nichtwohngebäude mit mechanischer Außenluft"],
];
fn field<'a>(line: &'a str, index: usize) -> Option<&'a str> {
    let (key,value) = line.split_once('=')?;
    LABELS.iter().any(|labels| labels[index] == key.trim()).then(|| value.trim())
}
fn text(value: &str) -> Option<String> {
    if value.starts_with('"') { semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject).ok() } else { Some(value.into()) }
}
fn decimal(value: &str) -> Option<f64> { let value=value.replace(',', ".").parse::<f64>().ok()?; (value.is_finite() && value>=0.0).then_some(value) }
pub(crate) fn parse(text_value: &str) -> Option<String> {
    if matches!(text_value.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let mut lines=text_value.lines().filter(|line| !line.trim().is_empty());
    let period=match field(lines.next()?,0)? { "j\u{e4}hrlich" => AirTreatmentPeriod::Annual, value => AirTreatmentPeriod::from_wire(value)? };
    let process=match field(lines.next()?,1)? { "Heizen" => AirTreatmentProcess::Heating, "K\u{fc}hlen" => AirTreatmentProcess::Cooling, "Befeuchten" => AirTreatmentProcess::Humidification, "Entfeuchten" => AirTreatmentProcess::Dehumidification, value => AirTreatmentProcess::from_wire(value)? };
    let indicator_kwh_per_m3_h=decimal(field(lines.next()?,2)?)?;
    let airflow_m3_h=decimal(field(lines.next()?,3)?)?;
    let indicator_reference=text(field(lines.next()?,4)?)?;
    let airflow_reference=text(field(lines.next()?,5)?)?;
    let confirmed=field(lines.next()?,6)?;
    if lines.next().is_some() || !matches!(confirmed,"yes"|"ja") || indicator_reference.trim().is_empty() || airflow_reference.trim().is_empty() { return None; }
    Some(semio_framework_pack_json::to_json_string(&AirTreatmentEvidence{period,process,indicator_kwh_per_m3_h,airflow_m3_h,indicator_reference,airflow_reference,scope:AirTreatmentScope::NonResidentialMechanicalOutsideAir}))
}
fn draft(e: Option<&AirTreatmentEvidence>, locale: Locale) -> String {
    let labels=&LABELS[usize::from(locale==Locale::De)];
    let decimal=|v:f64| if locale==Locale::De {v.to_string().replace('.',",")} else {v.to_string()};
    let quote=|v:&str| semio_framework_pack_json::to_json_string(&v.to_owned());
    let values=e.map(|e| [if locale==Locale::De && e.period==AirTreatmentPeriod::Annual {"j\u{e4}hrlich"} else {e.period.wire()}.into(),if locale==Locale::De {match e.process {AirTreatmentProcess::Heating=>"Heizen",AirTreatmentProcess::Cooling=>"K\u{fc}hlen",AirTreatmentProcess::Humidification=>"Befeuchten",AirTreatmentProcess::Dehumidification=>"Entfeuchten"}} else {e.process.wire()}.into(),decimal(e.indicator_kwh_per_m3_h),decimal(e.airflow_m3_h),quote(&e.indicator_reference),quote(&e.airflow_reference),match e.scope {AirTreatmentScope::NonResidentialMechanicalOutsideAir=>if locale==Locale::De {"ja"} else {"yes"}}.into()]).unwrap_or_default();
    labels.iter().zip(values).map(|(label,value)|format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}
pub(crate) fn render(e:Option<&AirTreatmentEvidence>,locale:Locale,revision:UiPublicationRevision)->UiAssemblyResult<BuiltNode> {
    let (apply,discard,conflict,applying,cancel,failed,syntax,validation,path,line,column,info)=match locale {
        Locale::En => ("Save air-treatment evidence","Discard","The document changed. Copy or discard the draft before saving.","Saving…","Cancel","Saving failed. The draft is retained.","Invalid air-treatment evidence.","Check the period, process, numbers, sources and scope.","Path","Line","Column","Enter annual or a month 01–12; process heating, cooling, humidification or dehumidification. Use an already corrected indicator and a separately sourced supply airflow. Confirm yes only for a non-residential mechanical outdoor-air system. Enter remove to clear."),
        Locale::De => ("Luftaufbereitungsnachweis speichern","Verwerfen","Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen.","Speichern läuft …","Abbrechen","Speichern fehlgeschlagen. Der Entwurf bleibt erhalten.","Ungültiger Luftaufbereitungsnachweis.","Zeitraum, Prozess, Zahlen, Quellen und Geltungsbereich prüfen.","Pfad","Zeile","Spalte","j\u{e4}hrlich oder Monat 01–12 eingeben; Prozess Heizen, K\u{fc}hlen, Befeuchten oder Entfeuchten. Bereits korrigierten Kennwert und separat belegten Zuluftvolumenstrom verwenden. Nur für mechanische Außenluftanlagen in Nichtwohngebäuden mit ja bestätigen. Zum Löschen entfernen eingeben."),
    };
    let args=action_args_map(vec![("path",ui_value_text(DRAFT_PATH)?)])?;
    let editor=TextWindowKit::render_draft_named(&TextDraftView{surface_id:"din18599-air-treatment-evidence".into(),text:draft(e,locale),language:None,action_id:"setField".into(),argument:"valueJson".into(),arguments:Some(args),publication_revision:revision,apply_label:apply.into(),discard_label:discard.into(),conflict_label:conflict.into(),applying_label:applying.into(),cancel_label:cancel.into(),failed_label:failed.into(),syntax_error_label:syntax.into(),validation_error_label:validation.into(),path_label:path.into(),line_label:line.into(),column_label:column.into()},locale,"Documented air-treatment energy","Dokumentierter Energiebedarf der Luftaufbereitung")?;
    stack(vec![render_text(info)?,editor])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_documented_indicator_drafts_roundtrip() {
        let evidence = AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "adjusted basis".into(), airflow_reference: "design".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir };
        for locale in [Locale::En, Locale::De] {
            let wire = parse(&draft(Some(&evidence), locale)).unwrap();
            let restored: AirTreatmentEvidence = semio_framework_pack_json::from_json_str(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(restored, evidence);
        }
        assert_eq!(parse("remove").as_deref(), Some("null"));
        assert!(parse(&draft(None, Locale::En)).is_none());
    }
}
