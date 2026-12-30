//! 🔄️ EN 1990 fatigue spectra window (6.4.5 with the S–N curve of EN 1993-1-9): per member the Palmgren–Miner sum D and its spectrum bins, the detail category Δσ_C, the stress range Δσ and the cycles n editable per bin, the endurance N and the damage share n/N per bin, and the S–N drawing with its table twin. Every member and every bin is a row of one scrolling list.

use super::combination_matrix::diagram_set;
use super::{insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_FATIGUE};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1990_checks::{en1993_endurance_cycles, spectrum_damage};
use semio_s_artifact_norm_en1990_model::{En1990Snapshot, FatigueSpectrum};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_error, ui_value_text, SignatureSection, UnitDisplay, UnitId};
use semio_s_plugin_norm_compliance::CheckReport;
use std::collections::BTreeMap;

fn megapascal() -> UnitDisplay {
    UnitDisplay::between(UnitId::Pascal, UnitId::Megapascal)
}

/// 🔢️ The damage share n/N of one bin, `None` below the cut-off limit.
pub fn bin_share(bin: &FatigueSpectrum) -> Option<f64> {
    en1993_endurance_cycles(bin.stress_range, bin.detail_category).map(|endurance| bin.cycles / endurance)
}

fn fresh_id(document: &En1990Snapshot) -> String {
    (1..).map(|n| format!("FS-{n}")).find(|id| !document.fatigue_spectra.iter().any(|bin| &bin.id == id)).unwrap_or_else(|| "FS".to_owned())
}

/// 🧱️ One row of the list; members and bins by their index in the document.
#[derive(Clone, Copy)]
enum Row {
    Damage(usize),
    Orphans,
    Category(usize),
    Range(usize),
    Cycles(usize),
    Share(usize),
    Remove(usize),
    Add(usize),
}

/// 🧮️ The bins of every member in document order, the bins whose member the document does not hold, and the Palmgren–Miner sum D per member (`None` without a bin or when a bin is not valid).
struct Spectra {
    bins: Vec<Vec<usize>>,
    orphans: Vec<usize>,
    damage: Vec<Option<f64>>,
}

impl Spectra {
    fn of(document: &En1990Snapshot) -> Self {
        let members: BTreeMap<&str, usize> = document.members.iter().enumerate().map(|(index, member)| (member.id.as_str(), index)).collect();
        let (mut bins, mut orphans) = (vec![Vec::new(); document.members.len()], Vec::new());
        for (index, bin) in document.fatigue_spectra.iter().enumerate() {
            match members.get(bin.member_id.as_str()) {
                Some(member) => bins[*member].push(index),
                None => orphans.push(index),
            }
        }
        let damage = bins.iter().map(|bins| {
            let spectrum: Vec<(f64, f64, f64)> = bins.iter().map(|index| &document.fatigue_spectra[*index]).map(|bin| (bin.stress_range, bin.cycles, bin.detail_category)).collect();
            if spectrum.is_empty() { None } else { spectrum_damage(&spectrum).ok() }
        }).collect();
        Self { bins, orphans, damage }
    }

    fn rows(&self, editing: bool) -> Vec<Row> {
        let bin_rows = |rows: &mut Vec<Row>, bins: &[usize]| {
            for bin in bins {
                rows.extend([Row::Category(*bin), Row::Range(*bin), Row::Cycles(*bin), Row::Share(*bin)]);
                if editing {
                    rows.push(Row::Remove(*bin));
                }
            }
        };
        let mut rows = Vec::new();
        for (member, bins) in self.bins.iter().enumerate() {
            rows.push(Row::Damage(member));
            bin_rows(&mut rows, bins);
            if editing {
                rows.push(Row::Add(member));
            }
        }
        if !self.orphans.is_empty() {
            rows.push(Row::Orphans);
            bin_rows(&mut rows, &self.orphans);
        }
        rows
    }

    /// 🗣️ The counts of the whole document and the largest sum D, short enough for one label however long the list is.
    fn alternative(&self, cx: &Cx, document: &En1990Snapshot) -> String {
        let with_bins = || self.bins.iter().zip(&self.damage).enumerate().filter(|(_, (bins, _))| !bins.is_empty());
        let largest = with_bins().filter_map(|(member, (_, damage))| damage.map(|damage| (member, damage))).max_by(|a, b| a.1.total_cmp(&b.1));
        let largest = largest.map_or_else(|| "–".to_owned(), |(member, damage)| format!("{} ({})", cx.number(damage, 3), document.members[member].id));
        let open = with_bins().filter(|(_, (_, damage))| damage.is_none()).count();
        let (total, members) = (document.fatigue_spectra.len(), with_bins().count());
        let refused = if open == 0 { String::new() } else { cx.say(&format!(" Members without a valid sum: {open}."), &format!(" Bauteile ohne gültige Summe: {open}.")) };
        let lost = if self.orphans.is_empty() { String::new() } else { cx.say(&format!(" Bins without a member: {}.", self.orphans.len()), &format!(" Klassen ohne Bauteil: {}.", self.orphans.len())) };
        let text = cx.say(
            &format!("Spectrum bins: {total}, members with bins: {members}; endurance N per bin and Palmgren–Miner sum D per member, largest D = {largest}."),
            &format!("Kollektivklassen: {total}, Bauteile mit Klassen: {members}; Lebensdauer N je Klasse und Palmgren-Miner-Summe D je Bauteil, größte Summe D = {largest}."),
        );
        text + &refused + &lost
    }
}

fn row(cx: &Cx, document: &En1990Snapshot, spectra: &Spectra, row: Row) -> UiAssemblyResult<BuiltNode> {
    let plain = UnitDisplay::plain();
    let bin = |index: usize| (&document.fatigue_spectra[index], format!("fatigue.bin.{}", document.fatigue_spectra[index].id));
    match row {
        Row::Damage(index) => {
            let member = &document.members[index];
            let open = if spectra.bins[index].is_empty() { cx.say("no spectrum bins", "keine Kollektivklassen") } else { cx.say("not calculated, a bin is not valid", "nicht berechnet, eine Klasse ist ungültig") };
            let text = spectra.damage[index].map_or(open, |d| format!("{} {}", cx.number(d, 3), if d <= 1.0 { cx.say("≤ 1 holds", "≤ 1 erfüllt") } else { cx.say("> 1 violated", "> 1 verletzt") }));
            info_row(&format!("fatigue.member.{}.damage", member.id), &format!("{} — D = Σ n/N", cx.say(&member.label_en, &member.label_de)), Some(text))
        }
        Row::Orphans => info_row("fatigue.without-member", &cx.say("Bins without a member", "Klassen ohne Bauteil"), Some(spectra.orphans.len().to_string())),
        Row::Category(index) => {
            let (bin, id) = bin(index);
            number_row(cx, &format!("{id}.category"), &format!("{} — Δσ_C [MPa]", bin.id), &format!("fatigueSpectra[id={}].detailCategory", bin.id), bin.detail_category, &megapascal(), 0, Some((0.0, 1000.0)))
        }
        Row::Range(index) => {
            let (bin, id) = bin(index);
            number_row(cx, &format!("{id}.range"), &format!("{} — Δσ [MPa]", bin.id), &format!("fatigueSpectra[id={}].stressRange", bin.id), bin.stress_range, &megapascal(), 1, Some((0.0, 1000.0)))
        }
        Row::Cycles(index) => {
            let (bin, id) = bin(index);
            number_row(cx, &format!("{id}.cycles"), &format!("{} — n", bin.id), &format!("fatigueSpectra[id={}].cycles", bin.id), bin.cycles, &plain, 0, None)
        }
        Row::Share(index) => {
            let (bin, id) = bin(index);
            let cells = match (en1993_endurance_cycles(bin.stress_range, bin.detail_category), bin_share(bin)) {
                (Some(n), Some(share)) => {
                    let (endurance, part) = (format!("N = {n:.2e}"), format!("n/N = {share:.4}"));
                    [endurance, part].into_iter().map(|text| cx.say(&text, &semio_s_plugin_norm_compliance::german_number(&text))).collect()
                },
                _ => vec![cx.say("below the cut-off limit", "unter der Abschneidegrenze")],
            };
            table_row(format!("{id}.share"), &format!("{} N, n/N", bin.id), &cells)
        }
        Row::Remove(index) => {
            let (bin, id) = bin(index);
            remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), bin.id), "fatigueSpectra", index)?.ok_or_else(|| ui_error("ui.node.child"))
        }
        Row::Add(index) => {
            let member = &document.members[index];
            let new = row_value(vec![("id", ui_value_text(&fresh_id(document))?), ("memberId", ui_value_text(&member.id)?), ("detailCategory", UiValue::Number(71.0e6)), ("stressRange", UiValue::Number(0.0)), ("cycles", UiValue::Number(0.0))])?;
            let label = format!("{} — {}", cx.say("Add spectrum bin", "Kollektivklasse hinzufügen"), member.id);
            insert_row(cx, &format!("fatigue.member.{}.add", member.id), &label, "fatigueSpectra", document.fatigue_spectra.len(), Some(new))?.ok_or_else(|| ui_error("ui.node.child"))
        }
    }
}

/// 🪟️ The fatigue spectra body.
pub fn render(cx: &Cx, document: &En1990Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let spectra = Spectra::of(document);
    let rows = spectra.rows(cx.controller.is_some());
    let list = SignatureSection::listed("fatigue.members".into(), cx.say("Members and spectrum bins", "Bauteile und Kollektivklassen"), rows.len(), |index| row(cx, document, &spectra, rows[index]));
    let drawings = pick_diagrams(&diagram_set(document, report), &["fatigue:"]);
    render_signature_window(BODY_FATIGUE, &cx.say("Fatigue: spectra and damage", "Ermüdung: Kollektive und Schädigung"), &spectra.alternative(cx, document), vec![list], &drawings, cx.controller, windows, cx.locale)
}
