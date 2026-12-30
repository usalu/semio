//! 🗄️ Registry of the EN 1992 verification catalogue: every entry id mapped to its evaluator and the conversion of outcomes into check results. See [`super`].

use super::*;

/// 🗄 Every catalogue entry implemented by this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [
        materials_and_time::ENTRIES,
        section_resistance::ENTRIES,
        section_resistance::GEOMETRY_ENTRIES,
        shear_torsion::ENTRIES,
        punching_and_struts::ENTRIES,
        detailing::ENTRIES,
        serviceability::ENTRIES,
        prestress_and_fatigue::ENTRIES,
        fire_design::ENTRIES,
        bridges_and_liquid::ENTRIES,
        fastenings::ENTRIES,
        analysis_models::ENTRIES,
        annex_parts::ENTRIES,
    ] {
        all.extend(group.iter());
    }
    all
}

/// 🔢️ Entries whose comparison rests on numbers that are only in the program beside the registry rows they read, so a held limit is no compliant verdict; an entry without any registry row needs no listing. The other entries read an unverified row in every case.
const CODED_LIMITS: &[&str] = &["A-06", "A-09", "AF-01", "AL-01", "B-04", "B-05", "B-06", "BR-01", "BR-05", "BR-08", "D-02", "DT-03", "DT-05", "DT-07", "DT-08", "DT-12", "DT-13", "F-05", "F-06", "LQ-03", "P-03", "P-04", "P-05", "P-06", "P-07", "PR-09", "R-01", "S-08", "SL-05", "SL-06", "SL-09", "T-02", "T-04", "T-05", "V-05", "V-06", "V-08", "V-09"];

/// 🔎 Entry by catalogue id such as `S-03`.
pub fn entry(id: &str) -> Option<&'static Entry> {
    registry().into_iter().find(|e| e.id == id)
}

fn subject(case: &Case) -> SubjectRef {
    SubjectRef::new(&case.id, format!("catalogue[id={}]", case.id), LocalizedCopy::new(case.id.as_str(), case.id.as_str()))
}

/// 🧾 Raw outcomes of one catalogue entry, `Err` with the reason when inputs are missing or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R {
    (entry(entry_id).ok_or_else(|| Refusal::new("catalogue.unknown-entry", &[], "The catalogue has no entry {value}", "Der Katalog hat keinen Eintrag {value}").with_value(entry_id))?.eval)(case)
}

/// 🧮 Evaluate one case against its catalogue entry; a refusal yields a single result (failed when the section cannot carry the actions, unverified when inputs are missing, not applicable when the effect does not occur), an outcome that rests on an input that is not entered or on an upper bound of the resistance is withheld and one open row names the missing inputs, unless the outcome fails already; a held limit whose numbers no registry row carries stays unverified, a value without a limit is information, and every outcome that rests on an unverified NDP value of the shared registry (`ndp.en1992.*`, read during the evaluation or listed in the entry basis) gets the status `UnverifiedBasis`.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    evaluate_rows(entry_id, case, true)
}

/// 🧮 The rows of [`evaluate_case`]; `entered` tells whether the inputs are entered as such, so that a row names those for which a value of the standard stands in. The inputs of a member check come from the member.
pub fn evaluate_rows(entry_id: &str, case: &Case, entered: bool) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1992.{entry_id}.unknown"), "DIN EN 1992", ClauseId::new("EN 1992", "§0", "0"), subject(case), LocalizedCopy::new("Unknown catalogue entry", "Unbekannter Katalogeintrag"))
            .annex(case.annex)
            .evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(format!("No catalogue entry {entry_id}."), format!("Kein Katalogeintrag {entry_id}."))).remedy(semio_s_plugin_norm_compliance::Remedy::advisory(subject(case), LocalizedCopy::new("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))
            .build()];
    };
    let base = |key: &str, en: &str, de: &str| {
        CheckResult::assess(format!("en1992.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, ClauseId::new("EN 1992", format!("§{}", e.clause), e.clause), subject(case), LocalizedCopy::new(en, de)).annex(case.annex)
    };
    let prefix = format!("ndp.en1992.{}.", e.id.to_ascii_lowercase());
    let ((evaluated, read), fallbacks) = record_fallbacks(|| record_ndp_reads(|| (e.eval)(case)));
    let assumed = own_assumptions(e.id, &case.id, &fallbacks);
    let (assumed_en, assumed_de) = assumed.as_ref().map_or(("", ""), |a| (a.en.as_str(), a.de.as_str()));
    let (stated_en, stated_de) = if entered { stand_ins(e, &fallbacks) } else { Default::default() };
    let mut ndp_ids: Vec<String> = NDP_TABLE.iter().filter(|n| n.id.starts_with(&prefix)).map(|n| n.id.to_string()).collect();
    ndp_ids.extend(e.basis.iter().chain(read.iter()).map(|id| id.to_string()));
    let unverified: Vec<&str> = ndp_ids.iter().map(String::as_str).filter(|id| !ndp_is_verified(id)).collect();
    match evaluated {
        Err(refusal) => vec![refusal.row::<En1992Cases>(base("input", e.en, e.de), e.id, Some(&case.id))],
        Ok(outcomes) => {
            let fails = |o: &Outcome| match o.mode {
                Mode::Info => false,
                Mode::Limit => o.utilization() > 1.0 || !o.utilization().is_finite(),
                Mode::Minimum => o.demand < o.capacity,
            };
            let (shown, withheld): (Vec<Outcome>, Vec<Outcome>) = outcomes.into_iter().partition(|o| (assumed.is_none() && o.bound.is_none()) || fails(o));
            let open = (!withheld.is_empty()).then(|| {
                let bound = withheld.iter().find_map(|o| o.bound);
                let reasons = bound.map(|b| b.refusal()).into_iter().chain(assumed.as_ref().map(|a| a.refusal.clone())).map(|refusal| refusal.copy::<En1992Cases>(e.id));
                let (en, de): (Vec<String>, Vec<String>) = reasons.map(|copy| (copy.en, copy.de)).unzip();
                let separately = bound.map(|b| Remedy::advisory(SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(e.en, e.de)), LocalizedCopy::new(b.action.0, b.action.1)));
                let row = base("input", e.en, e.de).evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(en.join(" "), de.join(" ")));
                assumed.iter().flat_map(|a| a.remedies.iter().cloned()).chain(separately).fold(row, |row, remedy| row.remedy(remedy)).build()
            });
            let rows = shown.into_iter().map(|o| {
                let title_en = format!("{} – {}", e.en, o.en);
                let title_de = format!("{} – {}", e.de, o.de);
                let fails = fails(&o);
                let coded = o.mode != Mode::Info && (ndp_ids.is_empty() || CODED_LIMITS.contains(&e.id));
                let (coded_en, coded_de) = if coded { let reason = coded_rule(); (format!(" {}", reason.en), format!(" {}", reason.de)) } else { Default::default() };
                let note_en = if unverified.is_empty() { String::new() } else { format!(" [unverified NDP: {}]", unverified.join(", ")) };
                let note_de = if unverified.is_empty() { String::new() } else { format!(" [ungeprüfter NDP: {}]", unverified.join(", ")) };
                let (proven_en, proven_de) = o.bound.map_or(("", ""), |bound| bound.proven);
                let expl = LocalizedCopy::new(format!("{}{proven_en}{note_en}{assumed_en}{stated_en}{coded_en}", o.steps.en), format!("{}{proven_de}{note_de}{assumed_de}{stated_de}{coded_de}", o.steps.de));
                let mut b = base(&o.key, &title_en, &title_de).explanation(expl);
                let q = |v: f64| Quantity::new(o.kind, v);
                match o.mode {
                    Mode::Info => {
                        b = b.informative(q(o.capacity));
                        if !unverified.is_empty() {
                            b = b.status(CheckStatus::UnverifiedBasis);
                        }
                    }
                    Mode::Limit => {
                        b = b.utilization(q(o.demand), q(o.capacity));
                        if fails {
                            b = b.status(CheckStatus::Fail).remedy(Remedy::at_most(subject(case), q(o.demand), q(o.capacity), LocalizedCopy::new(format!("Reduce the demand to at most {:.4e} (SI) or raise the resistance of {}.", o.capacity, e.id), format!("Einwirkung auf höchstens {} (SI) verringern oder Tragfähigkeit von {} erhöhen.", german_number(format_args!("{:.4e}", o.capacity)), e.id))));
                        }
                    }
                    Mode::Minimum => {
                        b = b.minimum(q(o.demand), q(o.capacity));
                        if fails {
                            b = b.remedy(Remedy::at_least(subject(case), q(o.demand), q(o.capacity), LocalizedCopy::new(format!("Provide at least {:.4e} (SI) for {}.", o.capacity, e.id), format!("Mindestens {} (SI) für {} vorsehen.", german_number(format_args!("{:.4e}", o.capacity)), e.id))));
                        }
                    }
                }
                if coded && !fails {
                    b = b.status(CheckStatus::UnverifiedBasis);
                }
                for id in &ndp_ids {
                    b = b.ndp(id);
                }
                b.build()
            });
            rows.chain(open).collect()
        }
    }
}

pub use semio_s_artifact_norm_en1992_checks_case_inputs as case_inputs;

#[path = "🕳️assumed-inputs/🦀️.rs"]
pub mod assumed_inputs;
use assumed_inputs::{own_assumptions, stand_ins};

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;
