//! 🔄️ EN 1990 fatigue spectra window (6.4.5 with the S–N curve of EN 1993-1-9): one group per member with its spectrum bins, the detail category Δσ_C, the stress range Δσ and the cycles n editable per bin, the endurance N and the damage share n/N per bin, the Palmgren–Miner sum D of the member and the S–N drawing with its table twin.

use super::combination_matrix::diagram_set;
use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_FATIGUE};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::{en1993_endurance_cycles, spectrum_damage};
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, FatigueSpectrum};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay, UnitId};
use semio_s_plugin_norm_compliance::CheckReport;

const BIN_CAP: usize = 6;
const MEMBER_CAP: usize = 4;

fn megapascal() -> UnitDisplay {
    UnitDisplay::between(UnitId::Pascal, UnitId::Megapascal)
}

/// 🔢️ The damage share n/N of one bin, `None` below the cut-off limit.
pub fn bin_share(bin: &FatigueSpectrum) -> Option<f64> {
    en1993_endurance_cycles(bin.stress_range, bin.detail_category).map(|endurance| bin.cycles / endurance)
}

/// 🔢️ The Palmgren–Miner sum D of the bins of a member, `None` when a bin is not valid.
pub fn member_damage(document: &En1990Snapshot, member_id: &str) -> Option<f64> {
    let bins: Vec<(f64, f64, f64)> = document.fatigue_spectra.iter().filter(|bin| bin.member_id == member_id).map(|bin| (bin.stress_range, bin.cycles, bin.detail_category)).collect();
    spectrum_damage(&bins).ok()
}

fn fresh_id(document: &En1990Snapshot) -> String {
    (1..).map(|n| format!("FS-{n}")).find(|id| !document.fatigue_spectra.iter().any(|bin| &bin.id == id)).unwrap_or_else(|| "FS".to_owned())
}

fn bin_rows(cx: &Cx, index: usize, bin: &FatigueSpectrum) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let id = format!("fatigue.bin.{}", bin.id);
    let mut rows = vec![
        number_row(cx, &format!("{id}.category"), &format!("{} — Δσ_C [MPa]", bin.id), &format!("fatigueSpectra[id={}].detailCategory", bin.id), bin.detail_category, &megapascal(), 0, Some((0.0, 1000.0)))?,
        number_row(cx, &format!("{id}.range"), &format!("{} — Δσ [MPa]", bin.id), &format!("fatigueSpectra[id={}].stressRange", bin.id), bin.stress_range, &megapascal(), 1, Some((0.0, 1000.0)))?,
        number_row(cx, &format!("{id}.cycles"), &format!("{} — n", bin.id), &format!("fatigueSpectra[id={}].cycles", bin.id), bin.cycles, &plain, 0, None)?,
    ];
    let endurance = en1993_endurance_cycles(bin.stress_range, bin.detail_category);
    let cells = match (endurance, bin_share(bin)) {
        (Some(n), Some(share)) => vec![format!("N = {n:.2e}"), format!("n/N = {share:.4}")],
        _ => vec![cx.say("below the cut-off limit", "unter der Abschneidegrenze")],
    };
    rows.push(table_row(format!("{id}.share"), &format!("{} N, n/N", bin.id), &cells)?);
    rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), bin.id), "fatigueSpectra", index)?);
    Ok(rows)
}

/// 🧱️ One group per member: its bins, the add button and the damage sum D with the verdict word.
pub fn groups(cx: &Cx, document: &En1990Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let mut groups = Vec::new();
    for member in document.members.iter().take(MEMBER_CAP) {
        let mut rows = Vec::new();
        for (index, bin) in document.fatigue_spectra.iter().enumerate().filter(|(_, bin)| bin.member_id == member.id).take(BIN_CAP) {
            rows.extend(bin_rows(cx, index, bin)?);
        }
        let new = row_value(vec![("id", ui_value_text(&fresh_id(document))?), ("memberId", ui_value_text(&member.id)?), ("detailCategory", UiValue::Number(71.0e6)), ("stressRange", UiValue::Number(0.0)), ("cycles", UiValue::Number(0.0))])?;
        rows.extend(insert_row(cx, &format!("fatigue.member.{}.add", member.id), &cx.say("Add spectrum bin", "Kollektivklasse hinzufügen"), "fatigueSpectra", document.fatigue_spectra.len(), Some(new))?);
        let damage = member_damage(document, &member.id);
        let text = damage.map_or_else(|| "–".to_owned(), |d| format!("{} {}", cx.number(d, 3), if d <= 1.0 { cx.say("≤ 1 holds", "≤ 1 erfüllt") } else { cx.say("> 1 violated", "> 1 verletzt") }));
        rows.push(info_row(&format!("fatigue.member.{}.damage", member.id), "D = Σ n/N", Some(text))?);
        groups.push(SignatureGroup { key: format!("fatigue.member.{}", member.id), title: cx.say(&member.label_en, &member.label_de), rows });
    }
    Ok(groups)
}

/// 🪟️ The fatigue spectra body.
pub fn render(cx: &Cx, document: &En1990Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sums: Vec<String> = document.members.iter().take(MEMBER_CAP).filter_map(|member| member_damage(document, &member.id).map(|d| format!("{} D = {}", member.id, cx.number(d, 3)))).collect();
    let joined = if sums.is_empty() { "–".to_owned() } else { sums.join("; ") };
    let alternative = cx.say(&format!("Spectrum bins per member with the endurance N and the Palmgren–Miner sum: {joined}."), &format!("Kollektivklassen je Bauteil mit Lebensdauer N und Palmgren-Miner-Summe: {joined}."));
    let drawings = pick_diagrams(&diagram_set(document, report), &["fatigue:"]);
    render_signature_window(BODY_FATIGUE, &cx.say("Fatigue: spectra and damage", "Ermüdung: Kollektive und Schädigung"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
