//! 📊️ Document-driven analyses of the EN 1990 report: Palmgren-Miner damage of the fatigue spectrum (§6.4.5), the FORM reliability index against Table B2 (Annex B/C) and the design value from a test series (Annex D.7). See [`super`].

use super::*;
use semio_s_artifact_norm_en1990_model::{ReliabilityAnalysis, TestSeries};

fn q_stress(pa: f64) -> Quantity {
    Quantity::new(QuantityKind::Stress, pa)
}

//#region 🔖️FatigueSpectrum
/// 🧺️ Whether a bin has an entry of 0 or an invalid one: such a spectrum says nothing about the member.
fn incomplete_bin(bins: &[&semio_s_artifact_norm_en1990_model::FatigueSpectrum]) -> bool {
    bins.iter().any(|bin| [bin.stress_range, bin.cycles, bin.detail_category].iter().any(|value| !(value.is_finite() && *value > 0.0)))
}

/// 🔩️ Whether the damage sum of the member's spectrum verifies its fatigue; without bins, or with an incomplete spectrum, its `rdFat` check stays in charge.
pub(super) fn damage_verifies(document: &En1990Snapshot, member: &Member) -> bool {
    let bins: Vec<_> = document.fatigue_spectra.iter().filter(|bin| bin.member_id == member.id).collect();
    !bins.is_empty() && !incomplete_bin(&bins)
}

/// 🕳️ The input that makes the spectrum of a member indeterminate, with its remedy.
fn refused_bin_field(bins: &[&semio_s_artifact_norm_en1990_model::FatigueSpectrum], member: &Member) -> (SubjectRef, LocalizedCopy) {
    let valid = |value: f64| value.is_finite() && value > 0.0;
    let (bin, name) = bins
        .iter()
        .find_map(|bin| if !valid(bin.detail_category) { Some((bin, "detailCategory")) } else if !valid(bin.stress_range) { Some((bin, "stressRange")) } else if !valid(bin.cycles) { Some((bin, "cycles")) } else { None })
        .unwrap_or((&bins[0], "detailCategory"));
    let label = quoted(&[name]);
    (SubjectRef::new(&bin.id, format!("fatigueSpectra[id={}].{name}", bin.id), member_label(member)), copy(format!("Enter a valid value for {} in bin {}.", label.en, bin.id), format!("Einen gültigen Wert für {} in Klasse {} eintragen.", label.de, bin.id)))
}

/// 🔩️ D = Σ n_i / N_i over the member's spectrum bins; silent for a member without bins (see [`damage_verifies`]).
pub(super) fn push_fatigue_damage(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let bins: Vec<_> = document.fatigue_spectra.iter().filter(|bin| bin.member_id == member.id).collect();
    let tuples: Vec<_> = bins.iter().map(|bin| (bin.stress_range, bin.cycles, bin.detail_category)).collect();
    let Some(at) = governing_spectrum_bin(&tuples) else { return };
    let governing = bins[at];
    let id = format!("en1990.fat.damage.{}", member.id);
    let clause = ClauseId::new("EN 1990", "§6.4.5", "6.4.5");
    let field = |name: &str| SubjectRef::new(&governing.id, format!("fatigueSpectra[id={}].{name}", governing.id), member_label(member));
    let subject = field("detailCategory");
    let title = copy("Fatigue damage sum D = Σ n/N", "Ermüdungsschädigungssumme D = Σ n/N");
    match spectrum_damage(&tuples) {
        Ok(_) if incomplete_bin(&bins) => {
            let refused = refused_bin_field(&bins, member);
            report.push(missing_input(id, "EN 1990 FAT", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![refused], copy("A bin of the fatigue spectrum has an entry of 0: the damage sum is incomplete and verifies nothing.", "Eine Klasse des Ermüdungskollektivs hat einen Eintrag 0: Die Schädigungssumme ist unvollständig und weist nichts nach.")));
        }
        Err(refusal) => {
            let refused = refused_bin_field(&bins, member);
            report.push(missing_input(id, "EN 1990 FAT", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![refused], copy(format!("Fatigue spectrum indeterminate: {}.", refusal.en), format!("Ermüdungskollektiv unbestimmt: {}.", refusal.de))));
        }
        Ok(damage) => {
            let mut builder = CheckResult::assess(id, "EN 1990 FAT", clause, subject.clone(), title)
                .utilization(q_dim(damage), q_dim(1.0))
                .annex(document.annex)
                .ndps(&SN_CURVE_NDPS)
                .ndp("ndp.en1993.1-9.gamma-ff")
                .explanation(copy(format!("D = {damage:.4} over {} bins (S-N m = 3 / 5, cut-off Δσ_L) vs 1.0; governing bin {}. No partial factors are applied: γ_Ff = γ_Mf = 1.0, so enter design values Δσ·γ_Ff and Δσ_C/γ_Mf", bins.len(), governing.id), format!("D = {} über {} Klassen (Wöhlerlinie m = 3 / 5, Abschneidegrenze Δσ_L) gegenüber 1,0; maßgebende Klasse {}. Es werden keine Teilsicherheitsbeiwerte angesetzt: γ_Ff = γ_Mf = 1,0; Bemessungswerte Δσ·γ_Ff und Δσ_C/γ_Mf eintragen", semio_s_plugin_norm_compliance::german_number(format_args!("{damage:.4}")), bins.len(), governing.id)));
            if damage > 1.0 {
                let category = required_detail_category(&tuples, at);
                let cycles = allowed_spectrum_cycles(&tuples, at);
                if let Some(category) = category {
                    builder = builder.remedy(Remedy::at_least(
                        subject.clone(),
                        q_stress(governing.detail_category),
                        q_stress(category),
                        copy(format!("Raise Δσ_C of the governing bin {} to at least {:.1} MPa (D ≤ 1 with the other bins kept).", governing.id, category * 1e-6), format!("Kerbfall Δσ_C der maßgebenden Klasse {} auf mindestens {} MPa erhöhen (D ≤ 1 bei unveränderten übrigen Klassen).", governing.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", category * 1e-6)))),
                    ));
                }
                if let Some(cycles) = cycles {
                    builder = builder.remedy(Remedy::at_most(
                        field("cycles"),
                        q_dim(governing.cycles),
                        q_dim(cycles),
                        copy(format!("Or limit the cycles n of the governing bin {} to at most {cycles:.0} (D ≤ 1 with the other bins kept).", governing.id), format!("Oder die Lastspielzahl n der maßgebenden Klasse {} auf höchstens {cycles:.0} begrenzen (D ≤ 1 bei unveränderten übrigen Klassen).", governing.id)),
                    ));
                }
                if category.is_none() && cycles.is_none() {
                    builder = builder.remedy(Remedy::advisory(
                        subject,
                        copy("The other bins alone reach D = 1: no single value of the governing bin solves the sum; revise the spectrum or the detail categories of several bins.", "Die übrigen Klassen erreichen allein D = 1: kein einzelner Wert der maßgebenden Klasse löst die Summe; Kollektiv oder Kerbfälle mehrerer Klassen überarbeiten."),
                    ));
                }
            }
            report.push(builder.build());
        }
    }
}
//#endregion 🔖️FatigueSpectrum

//#region 🔖️ReliabilityAnalysis
/// 0️⃣ The mean values of actions that are 0 while β meets its target: an action without a mean makes β too large.
fn forgotten_means(analysis: &ReliabilityAnalysis, met: bool) -> Vec<&'static str> {
    [("actionMean", analysis.action_mean, analysis.action_sd), ("secondActionMean", analysis.second_action_mean, analysis.second_action_sd)].iter().filter(|(_, mean, scatter)| met && *mean == 0.0 && *scatter > 0.0).map(|(field, _, _)| *field).collect()
}

/// 🕳️ The text of a check with its open entries, unchanged without any.
fn name_forgotten(open: &[&str], text: LocalizedCopy) -> LocalizedCopy {
    if open.is_empty() { text } else { name_open_entries(open, text) }
}

/// 🕳️ Leaves a met FORM check open while the mean value of an action is 0.
fn open_analysis(builder: CheckBuilder, analysis: &ReliabilityAnalysis, open: &[&str]) -> CheckBuilder {
    if open.is_empty() {
        return builder;
    }
    let label = copy(format!("Reliability analysis {}", analysis.id), format!("Zuverlässigkeitsanalyse {}", analysis.id));
    leave_open(builder, open.iter().map(|field| (SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].{field}", analysis.id), label.clone()), copy("Enter the mean value of the action.", "Den Mittelwert der Einwirkung eintragen."))))
}

/// 📈️ Explains the comparison with the target β; a met one stays open where the target is interpolated.
fn settle_target(builder: CheckBuilder, document: &En1990Snapshot, beta: f64, target: f64, text: LocalizedCopy) -> CheckBuilder {
    match interpolated_target_note(document.reference_period_years).filter(|_| reaches(beta, target)) {
        Some(note) => open_basis(builder, text, note),
        None => builder.explanation(text),
    }
}

/// 🎯️ β of the FORM run versus the Table B2 target of the document's RC and reference period.
pub(super) fn push_reliability_analysis(report: &mut CheckReport, document: &En1990Snapshot, analysis: &ReliabilityAnalysis) {
    let id = format!("en1990.annex-c.form.{}", analysis.id);
    let clause = ClauseId::new("EN 1990", "Annex C", "C.5 FORM");
    let subject = SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].resistanceMean", analysis.id), copy(format!("Reliability analysis {}", analysis.id), format!("Zuverlässigkeitsanalyse {}", analysis.id)));
    let title = copy("FORM reliability index β of g = R − E", "FORM-Zuverlässigkeitsindex β von g = R − E");
    let resistance = (analysis.resistance_distribution.as_str(), analysis.resistance_mean, analysis.resistance_sd);
    let action = (analysis.action_distribution.as_str(), analysis.action_mean, analysis.action_sd);
    if analysis.second_action_sd > 0.0 {
        return push_multi_reliability(report, document, analysis, id, clause, subject);
    }
    if analysis.second_action_mean != 0.0 {
        let action = SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].secondActionSd", analysis.id), subject.label.clone());
        return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::Fail, vec![(action, copy("Enter the standard deviation σ_E2 of the second action, or set its mean to 0 if there is none.", "Die Standardabweichung σ_E2 der zweiten Einwirkung eintragen oder ihren Mittelwert auf 0 setzen, wenn es keine gibt."))], copy(format!("A second action with the mean {:.1} N is entered without a standard deviation. β without this action would be too large, so it is not computed.", analysis.second_action_mean), format!("Eine zweite Einwirkung mit dem Mittelwert {} N ist ohne Standardabweichung eingetragen. β ohne diese Einwirkung wäre zu groß und wird deshalb nicht berechnet.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", analysis.second_action_mean))))));
    }
    let form = match analysis_form(resistance, action) {
        Ok(form) => form,
        Err(refusal) => return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Correct the means, standard deviations and distributions of the analysis.", "Mittelwerte, Standardabweichungen und Verteilungen der Analyse berichtigen."))], copy(format!("FORM indeterminate: {}.", refusal.en), format!("FORM unbestimmt: {}.", refusal.de)))),
    };
    let Some(target) = target_reliability_index_for(document.reliability_class.number(), document.reference_period_years) else {
        return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(SubjectRef::new(document.project_id.clone(), "referencePeriodYears", copy("Reference period", "Bezugszeitraum")), copy("Enter a reference period above 0 years.", "Einen Bezugszeitraum über 0 Jahre eintragen."))], copy("Reliability class or reference period outside Table B2.", "Zuverlässigkeitsklasse oder Bezugszeitraum außerhalb Tabelle B2.")));
    };
    let (pf, pf_target) = (form.failure_probability(), phi_cdf(-target));
    let open = forgotten_means(analysis, form.beta >= target);
    let text = name_forgotten(&open, copy(
        format!("β = {:.2} (P_f = {pf:.2e}), α_R = {:.2}, α_E = {:.2}, R* = {:.1} N, E* = {:.1} N vs β_target = {target:.2} (P_f = {pf_target:.2e}) for RC{}", form.beta, form.alpha_r, form.alpha_e, form.design_r, form.design_e, document.reliability_class.number()),
        format!("β = {} (P_f = {}), α_R = {}, α_E = {}, R* = {} N, E* = {} N gegenüber β_Ziel = {} (P_f = {}) für RC{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.beta)), semio_s_plugin_norm_compliance::german_number(format_args!("{pf:.2e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_e)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_e)), semio_s_plugin_norm_compliance::german_number(format_args!("{target:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{pf_target:.2e}")), document.reliability_class.number()),
    ));
    let builder = CheckResult::assess(id, "EN 1990 Annex C", clause, subject.clone(), title)
        .ndp("ndp.en1990.e90-28.1")
        .ndp_reads()
        .minimum(q_dim(form.beta), q_dim(target))
        .annex(document.annex);
    let mut builder = settle_target(builder, document, form.beta, target, text);
    if form.beta < target {
        builder = builder.remedy(match required_resistance_mean(resistance, action, target) {
            Some(needed) => Remedy::at_least(
                subject,
                q_force(analysis.resistance_mean),
                q_force(needed),
                copy(format!("Raise the resistance mean μ_R to at least {:.1} kN.", needed / 1000.0), format!("Mittelwert des Widerstands μ_R auf mindestens {} kN erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", needed / 1000.0)))),
            ),
            None => Remedy::advisory(subject, copy("No resistance mean within the FORM search range reaches the target β: reduce the scatter σ_R or σ_E, or change the distributions.", "Kein Widerstandsmittelwert im FORM-Suchbereich erreicht das Ziel-β: Streuung σ_R oder σ_E verringern oder die Verteilungen ändern.")),
        });
    }
    report.push(open_analysis(builder, analysis, &open).build());
    push_annex_c_derived(report, document, analysis, &form);
}

/// 🎯️ β of the FORM run of g = R − E1 − E2 versus the Table B2 target; the check carries α_R, α_E1, α_E2 and the three design points, the C.7 fixed values use α_E for the leading and 0.4 α_E for the accompanying action.
fn push_multi_reliability(report: &mut CheckReport, document: &En1990Snapshot, analysis: &ReliabilityAnalysis, id: String, clause: ClauseId, subject: SubjectRef) {
    let title = copy("FORM reliability index β of g = R − E₁ − E₂", "FORM-Zuverlässigkeitsindex β von g = R − E₁ − E₂");
    let actions = [(analysis.action_distribution.as_str(), analysis.action_mean, analysis.action_sd), (analysis.second_action_distribution.as_str(), analysis.second_action_mean, analysis.second_action_sd)];
    let form = match analysis_form_multi((analysis.resistance_distribution.as_str(), analysis.resistance_mean, analysis.resistance_sd), &actions) {
        Ok(form) => form,
        Err(refusal) => return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Correct the means, standard deviations and distributions of the analysis.", "Mittelwerte, Standardabweichungen und Verteilungen der Analyse berichtigen."))], copy(format!("FORM indeterminate: {}.", refusal.en), format!("FORM unbestimmt: {}.", refusal.de)))),
    };
    let Some(target) = target_reliability_index_for(document.reliability_class.number(), document.reference_period_years) else {
        return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(SubjectRef::new(document.project_id.clone(), "referencePeriodYears", copy("Reference period", "Bezugszeitraum")), copy("Enter a reference period above 0 years.", "Einen Bezugszeitraum über 0 Jahre eintragen."))], copy("Reliability class or reference period outside Table B2.", "Zuverlässigkeitsklasse oder Bezugszeitraum außerhalb Tabelle B2.")));
    };
    let (pf, pf_target) = (form.failure_probability(), phi_cdf(-target));
    let lead = usize::from(form.alpha_e[1].abs() > form.alpha_e[0].abs());
    let ratio = actions[lead].2 / analysis.resistance_sd;
    let (alpha_r, alpha_lead) = annex_c_alphas(document.annex, actions[lead].2, analysis.resistance_sd);
    let alpha_second = annex_c_secondary_alpha(document.annex, alpha_lead);
    let open = forgotten_means(analysis, form.beta >= target);
    let text = name_forgotten(&open, copy(
        format!("β = {:.2} (P_f = {pf:.2e}), α_R = {:.2}, α_E1 = {:.2}, α_E2 = {:.2}, R* = {:.1} N, E1* = {:.1} N, E2* = {:.1} N vs β_target = {target:.2} (P_f = {pf_target:.2e}) for RC{}; C.7 with E{} leading (σ_E/σ_R = {ratio:.3}): α_R = {alpha_r:.2}, α_E = {alpha_lead:.2}, accompanying α_E = {alpha_second:.2}", form.beta, form.alpha_r, form.alpha_e[0], form.alpha_e[1], form.design_r, form.design_e[0], form.design_e[1], document.reliability_class.number(), lead + 1),
        format!("β = {} (P_f = {}), α_R = {}, α_E1 = {}, α_E2 = {}, R* = {} N, E1* = {} N, E2* = {} N gegenüber β_Ziel = {} (P_f = {}) für RC{}; C.7 mit Leiteinwirkung E{} (σ_E/σ_R = {}): α_R = {}, α_E = {}, Begleiteinwirkung α_E = {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.beta)), semio_s_plugin_norm_compliance::german_number(format_args!("{pf:.2e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_e[0])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_e[1])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_e[0])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_e[1])), semio_s_plugin_norm_compliance::german_number(format_args!("{target:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{pf_target:.2e}")), document.reliability_class.number(), lead + 1, semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_r:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_lead:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_second:.2}"))),
    ));
    let builder = CheckResult::assess(id, "EN 1990 Annex C", clause, subject.clone(), title)
        .ndp("ndp.en1990.e90-28.1")
        .ndp_reads()
        .minimum(q_dim(form.beta), q_dim(target))
        .annex(document.annex);
    let mut builder = settle_target(builder, document, form.beta, target, text);
    if form.beta < target {
        builder = builder.remedy(match required_resistance_mean_multi((analysis.resistance_distribution.as_str(), analysis.resistance_mean, analysis.resistance_sd), &actions, target) {
            Some(needed) => Remedy::at_least(
                subject,
                q_force(analysis.resistance_mean),
                q_force(needed),
                copy(format!("Raise the resistance mean μ_R to at least {:.1} kN (solved on the multi-action FORM run).", needed / 1000.0), format!("Mittelwert des Widerstands μ_R auf mindestens {} kN erhöhen (am Mehr-Einwirkungs-FORM gelöst).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", needed / 1000.0)))),
            ),
            None => Remedy::advisory(subject, copy("No resistance mean within the FORM search range reaches the target β: reduce the scatter σ_R, σ_E1 or σ_E2, or change the distributions.", "Kein Widerstandsmittelwert im FORM-Suchbereich erreicht das Ziel-β: Streuung σ_R, σ_E1 oder σ_E2 verringern oder die Verteilungen ändern.")),
        });
    }
    report.push(open_analysis(builder, analysis, &open).build());
}

/// 🧮️ Annex C.7 from the FORM run: whether the fixed sensitivity factors apply and the partial factors γ_R = R_k / R* and γ_E = E* / E_k of the design point (R_k the 5 % fractile, E_k the 98 % fractile).
fn push_annex_c_derived(report: &mut CheckReport, document: &En1990Snapshot, analysis: &ReliabilityAnalysis, form: &FormResult) {
    let (Ok(resistance), Ok(action)) = (Dist::parse(analysis.resistance_distribution.as_str(), analysis.resistance_mean, analysis.resistance_sd), Dist::parse(analysis.action_distribution.as_str(), analysis.action_mean, analysis.action_sd)) else { return };
    let subject = SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].actionSd", analysis.id), copy(format!("Reliability analysis {}", analysis.id), format!("Zuverlässigkeitsanalyse {}", analysis.id)));
    let clause = ClauseId::new("EN 1990", "Annex C", "C.7");
    let ratio = analysis.action_sd / analysis.resistance_sd;
    let (alpha_r, alpha_e) = annex_c_alphas(document.annex, analysis.action_sd, analysis.resistance_sd);
    let (lo, hi) = (ndp(document.annex, "ndp.en1990.form.ratio_lo"), ndp(document.annex, "ndp.en1990.form.ratio_hi"));
    let inside = ratio > lo && ratio < hi;
    let mut alphas = CheckResult::assess(format!("en1990.annex-c.alpha.{}", analysis.id), "EN 1990 Annex C", clause.clone(), subject.clone(), copy("Annex C.7 sensitivity factors", "Anhang C.7 Wichtungsfaktoren"))
        .informative(q_dim(ratio))
        .annex(document.annex)
        .explanation(copy(
            format!("σ_E/σ_R = {ratio:.3} ({} the range {lo} to {hi}): C.7 uses α_R = {alpha_r:.2}, α_E = {alpha_e:.2}; FORM gives α_R = {:.2}, α_E = {:.2}.", if inside { "inside" } else { "outside" }, form.alpha_r, form.alpha_e),
            format!("σ_E/σ_R = {} ({} des Bereichs {lo} bis {hi}): C.7 verwendet α_R = {}, α_E = {}; FORM liefert α_R = {}, α_E = {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), if inside { "innerhalb" } else { "außerhalb" }, semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_r:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_e:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", form.alpha_e))),
        ));
    if !inside {
        alphas = alphas.status(CheckStatus::Warning);
    }
    report.push(alphas.ndp_reads().build());
    let (r_k, e_k) = (resistance.fractile(0.05), action.fractile(0.98));
    let id = format!("en1990.annex-c.partial-factors.{}", analysis.id);
    let title = copy("Partial factors from the design point γ_R·γ_E", "Teilsicherheitsbeiwerte aus dem Bemessungspunkt γ_R·γ_E");
    if !(r_k.is_finite() && e_k.is_finite() && r_k > 0.0 && e_k > 0.0 && form.design_r > 0.0 && form.design_e > 0.0) {
        return report.push(not_applicable(id, "EN 1990 Annex C", clause, subject, title, document.annex, copy("Characteristic or design values are not positive.", "Charakteristische oder Bemessungswerte sind nicht positiv.")));
    }
    let (gamma_r, gamma_e) = (r_k / form.design_r, form.design_e / e_k);
    report.push(
        CheckResult::assess(id, "EN 1990 Annex C", clause, subject, title)
            .informative(q_dim(gamma_r * gamma_e))
            .annex(document.annex)
            .explanation(copy(
                format!("γ_R = R_k / R* = {r_k:.1} / {:.1} = {gamma_r:.3}, γ_E = E* / E_k = {:.1} / {e_k:.1} = {gamma_e:.3}, product {:.3}.", form.design_r, form.design_e, gamma_r * gamma_e),
                format!("γ_R = R_k / R* = {} / {} = {}, γ_E = E* / E_k = {} / {} = {}, Produkt {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{r_k:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_r:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", form.design_e)), semio_s_plugin_norm_compliance::german_number(format_args!("{e_k:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_e:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", gamma_r * gamma_e))),
            ))
            .build(),
    );
}
//#endregion 🔖️ReliabilityAnalysis

//#region 🔖️TestSeries
/// 🕳️ Leaves a met evaluation of a series open while a scatter it needs is 0.
fn open_series(builder: CheckBuilder, series: &TestSeries, open: &[&str], action: LocalizedCopy) -> CheckBuilder {
    if open.is_empty() {
        return builder;
    }
    let label = copy(format!("Test series {}", series.id), format!("Versuchsreihe {}", series.id));
    leave_open(builder, open.iter().map(|field| (SubjectRef::new(&series.id, format!("testSeries[id={}].{field}", series.id), label.clone()), action.clone())))
}

/// 🧾️ Why a met comparison with a test result stays open: Annex D.7.2 divides the characteristic value by γ_m (γ_M), which the document does not hold.
fn missing_partial_factor() -> LocalizedCopy {
    copy("The check stays open: Annex D.7.2 divides the characteristic value by the partial factor γ_m, which the document does not hold. The value is a design value only if η_d already contains 1/γ_m.", "Der Nachweis bleibt offen: Anhang D.7.2 teilt den charakteristischen Wert durch den Teilsicherheitsbeiwert γ_m, den das Dokument nicht enthält. Der Wert ist nur dann ein Bemessungswert, wenn η_d bereits 1/γ_m enthält.")
}

/// 🧪️ Explains the comparison of a test result with the required value; a met one stays open because of γ_m. While one of the table `rows` it reads is unverified, the row is open for that reason too and then names these rows.
fn settle_series(builder: CheckBuilder, annex: AnnexChoice, rows: &[&str], met: bool, text: LocalizedCopy) -> CheckBuilder {
    match met {
        false => builder.explanation(text),
        true if rows.iter().all(|row| semio_s_plugin_norm_compliance::ndp_is_verified_for(row, annex)) => open_basis(builder, text, missing_partial_factor()),
        true => builder.explanation(with_note(text, missing_partial_factor())),
    }
}

/// 🧪️ Annex D.7.2 design value from a test series versus the value the structure relies on.
pub(super) fn push_test_series(report: &mut CheckReport, document: &En1990Snapshot, series: &TestSeries) {
    let id = format!("en1990.annex-d.{}", series.id);
    let clause = ClauseId::new("EN 1990", "Annex D", "D.7.2");
    let subject = SubjectRef::new(&series.id, format!("testSeries[id={}].required", series.id), copy(format!("Test series {} ({})", series.id, series.quantity), format!("Versuchsreihe {} ({})", series.id, series.quantity)));
    let title = copy("Design value from tests X_d = η_d·(m − k_n·s)", "Bemessungswert aus Versuchen X_d = η_d·(m − k_n·s)");
    let ((evaluated, kn), read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let evaluated = test_design_value(document.annex, series.distribution.as_str(), series.sample_size, series.mean, series.std_dev, series.variation_known, series.conversion_factor);
        (evaluated, k_n(document.annex, f64::from(series.sample_size), series.variation_known > 0.0).unwrap_or(f64::NAN))
    });
    match evaluated {
        Err(refusal) => report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(SubjectRef::new(&series.id, format!("testSeries[id={}].sampleSize", series.id), subject.label), copy("Enter the results n, m and s of at least 3 tests, or a known coefficient of variation.", "Die Ergebnisse n, m und s von mindestens 3 Versuchen oder einen bekannten Variationskoeffizienten eintragen."))], copy(format!("Test evaluation indeterminate: {}.", refusal.en), format!("Versuchsauswertung unbestimmt: {}.", refusal.de)))),
        Ok(design) => {
            if series.required <= 0.0 {
                report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject.clone(), copy("Enter the design value the structure relies on.", "Den Bemessungswert eintragen, auf den sich das Tragwerk stützt."))], copy(format!("X_d = {design:.4} follows from the tests, but no required value is entered to compare it with."), format!("Aus den Versuchen folgt X_d = {}, es ist aber kein geforderter Wert zum Vergleich eingetragen.", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}"))))));
                return push_test_details(report, document, series, subject);
            }
            let open: &[&str] = if series.std_dev == 0.0 && series.variation_known <= 0.0 && design >= series.required { &["stdDev"] } else { &[] };
            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title).ndps(&read).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);
            builder = settle_series(builder, document.annex, &read, reaches(design, series.required), name_forgotten(open, copy(
                format!("X_d = {design:.4} (n = {}, k_n = {kn:.2}, m = {:.4}, s = {:.4}) vs required {:.4}", series.sample_size, series.mean, series.std_dev, series.required),
                format!("X_d = {} (n = {}, k_n = {}, m = {}, s = {}) gegenüber gefordert {}", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}")), series.sample_size, semio_s_plugin_norm_compliance::german_number(format_args!("{kn:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", series.mean)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", series.std_dev)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", series.required))),
            )));
            if design < series.required {
                builder = builder
                    .remedy(Remedy::at_most(
                        subject.clone(),
                        q_dim(series.required),
                        q_dim(design),
                        copy(format!("Rely on at most X_d = {design:.4} (lowers the value the structure relies on)."), format!("Höchstens X_d = {} ansetzen (senkt den Wert, auf den sich das Tragwerk stützt).", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}")))),
                    ))
                    .remedy(Remedy::advisory(subject.clone(), copy("Or test more specimens and enter the new results (n, m, s) of the series.", "Oder mehr Proben prüfen und die neuen Ergebnisse (n, m, s) der Reihe eintragen.")));
            }
            report.push(open_series(builder, series, open, copy("Enter the standard deviation of the results or a known coefficient of variation.", "Die Standardabweichung der Ergebnisse oder einen bekannten Variationskoeffizienten eintragen.")).build());
            push_test_details(report, document, series, subject);
        }
    }
}

/// 🧪️ The rows beside the design value of a series: the direct evaluation with Table D2 and the notice for fewer than three tests.
fn push_test_details(report: &mut CheckReport, document: &En1990Snapshot, series: &TestSeries, subject: SubjectRef) {
    let (factor, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| k_d_n(document.annex, f64::from(series.sample_size), series.variation_known > 0.0));
    if let Some(kd) = factor {
        let direct = series.conversion_factor * series.mean * (1.0 - kd * series.variation_known);
        report.push(
            CheckResult::assess(format!("en1990.annex-d.{}.direct", series.id), "EN 1990 Annex D", ClauseId::new("EN 1990", "Annex D", "D.7.2 Table D2"), subject.clone(), copy("Design value directly with k_d,n (Table D2)", "Bemessungswert direkt mit k_d,n (Tabelle D2)"))
                .ndps(&read)
                .informative(q_dim(direct))
                .annex(document.annex)
                .explanation(copy(
                    format!("X_d = η_d m (1 − k_d,n V_X) = {direct:.4} with k_d,n = {kd:.2} (V_X known, normal quantity)"),
                    format!("X_d = η_d m (1 − k_d,n V_X) = {} mit k_d,n = {} (V_X bekannt, normalverteilte Größe)", semio_s_plugin_norm_compliance::german_number(format_args!("{direct:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{kd:.2}"))),
                ))
                .build(),
        );
    }
    if series.sample_size < 3 {
        report.push(
            CheckResult::assess(format!("en1990.annex-d.{}.sample", series.id), "EN 1990 Annex D", ClauseId::new("EN 1990", "Annex D", "D.7.2 Table D1"), SubjectRef::new(&series.id, format!("testSeries[id={}].sampleSize", series.id), copy(format!("Test series {}", series.id), format!("Versuchsreihe {}", series.id))), copy("Number of tests n of Table D1", "Versuchsanzahl n nach Tabelle D1"))
                .informative(q_dim(f64::from(series.sample_size)))
                .status(CheckStatus::Warning)
                .annex(document.annex)
                .explanation(copy(
                    format!("Only n = {} tests: the design value relies on the assumed V_X = {:.3}; fewer than 3 tests are not representative.", series.sample_size, series.variation_known),
                    format!("Nur n = {} Versuche: der Bemessungswert beruht auf dem angenommenen V_X = {}; weniger als 3 Versuche sind nicht repräsentativ.", series.sample_size, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", series.variation_known))),
                ))
                .remedy(Remedy::advisory(
                    SubjectRef::new(&series.id, format!("testSeries[id={}].sampleSize", series.id), copy(format!("Test series {}", series.id), format!("Versuchsreihe {}", series.id))),
                    copy("Test at least 3 specimens and enter their results (n, m, s); the sample size alone must not be raised without data.", "Mindestens 3 Proben prüfen und deren Ergebnisse (n, m, s) eintragen; der Stichprobenumfang allein darf nicht ohne Daten erhöht werden."),
                ))
                .build(),
        );
    }
}

/// 🧪️ Annex D.7.2 standard evaluation of the test pairs of a series: the design resistance r_d = η_d r_k against the value the structure relies on; silent while the series carries no pairs.
pub(super) fn push_test_standard(report: &mut CheckReport, document: &En1990Snapshot, series: &TestSeries) {
    if series.pairs.trim().is_empty() {
        return;
    }
    let id = format!("en1990.annex-d.{}.standard", series.id);
    let clause = ClauseId::new("EN 1990", "Annex D", "D.7.2");
    let subject = SubjectRef::new(&series.id, format!("testSeries[id={}].required", series.id), copy(format!("Test series {} ({})", series.id, series.quantity), format!("Versuchsreihe {} ({})", series.id, series.quantity)));
    let title = copy("Design resistance from test pairs r_d = η_d·r_k", "Bemessungswiderstand aus Versuchspaaren r_d = η_d·r_k");
    let pairs: Result<Vec<(f64, f64)>, semio_s_plugin_norm_compliance::Refusal> = series.pairs.split(';').filter(|row| !row.trim().is_empty()).map(|row| {
        let pair = row.split_once(':').and_then(|(e, t)| Some((e.trim().parse::<f64>().ok()?, t.trim().parse::<f64>().ok()?)));
        pair.ok_or_else(|| semio_s_plugin_norm_compliance::Refusal::new("series.row-form", &["pairs"], format!("Test pair “{row}” must have the form r_e:r_t, with two numbers"), format!("Versuchspaar „{row}“ muss die Form r_e:r_t mit zwei Zahlen haben")))
    }).collect();
    let (fit, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| pairs.and_then(|p| standard_evaluation(document.annex, &p, series.theory_variation, series.theory_mean).map(|fit| (p.len(), fit))));
    match fit {
        Err(refusal) => report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(SubjectRef::new(&series.id, format!("testSeries[id={}].pairs", series.id), subject.label), copy("Correct the test pairs r_e:r_t and the values of the resistance model.", "Die Versuchspaare r_e:r_t und die Werte des Widerstandsmodells berichtigen."))], copy(format!("Standard evaluation indeterminate: {}.", refusal.en), format!("Standardauswertung unbestimmt: {}.", refusal.de)))),
        Ok((n, fit)) => {
            let design = series.conversion_factor * fit.r_k;
            if series.required <= 0.0 {
                return report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject.clone(), copy("Enter the design value the structure relies on.", "Den Bemessungswert eintragen, auf den sich das Tragwerk stützt."))], copy(format!("r_d = {design:.4} follows from the test pairs, but no required value is entered to compare it with."), format!("Aus den Versuchspaaren folgt r_d = {}, es ist aber kein geforderter Wert zum Vergleich eingetragen.", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}"))))));
            }
            let open: &[&str] = if series.theory_variation == 0.0 && design >= series.required { &["theoryVariation"] } else { &[] };
            let mut builder = CheckResult::assess(id, "EN 1990 Annex D", clause, subject.clone(), title).ndps(&read).minimum(q_dim(design), q_dim(series.required)).annex(document.annex);
            builder = settle_series(builder, document.annex, &read, reaches(design, series.required), name_forgotten(open, copy(
                format!("n = {n}, b = {:.4}, V_δ = {:.4}, V_r = {:.4}, k_n = {:.2}, r_k = {:.4}, r_d = η_d r_k = {design:.4} vs required {:.4}", fit.b, fit.v_delta, fit.v_r, fit.k_n, fit.r_k, series.required),
                format!("n = {n}, b = {}, V_δ = {}, V_r = {}, k_n = {}, r_k = {}, r_d = η_d r_k = {} gegenüber gefordert {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", fit.b)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", fit.v_delta)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", fit.v_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", fit.k_n)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", fit.r_k)), semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", series.required))),
            )));
            if design < series.required {
                builder = builder
                    .remedy(Remedy::at_most(subject.clone(), q_dim(series.required), q_dim(design), copy(format!("Rely on at most r_d = {design:.4} (lowers the value the structure relies on)."), format!("Höchstens r_d = {} ansetzen (senkt den Wert, auf den sich das Tragwerk stützt).", semio_s_plugin_norm_compliance::german_number(format_args!("{design:.4}"))))))
                    .remedy(Remedy::advisory(subject, copy("Or add test pairs r_e:r_t to the series and re-evaluate.", "Oder Versuchspaare r_e:r_t zur Reihe hinzufügen und neu auswerten.")));
            }
            report.push(open_series(builder, series, open, copy("Enter the coefficient of variation of the resistance model.", "Den Variationskoeffizienten des Widerstandsmodells eintragen.")).build());
        }
    }
}
//#endregion 🔖️TestSeries
