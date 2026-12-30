//! 🕳️ Assumed inputs: the fallback values of optional case inputs that keep a verification valid when the input is not entered. Every other fallback is an own assumption: the case stays open and names the input. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::design_case::{element_key, inline_label, spec, InputSpec};

/// 🕳️ Fallbacks with one reason: the entries they hold for (all when empty) and the input keys.
pub struct ValidFallback {
    pub entries: &'static [&'static str],
    pub keys: &'static [&'static str],
    pub en: &'static str,
    pub de: &'static str,
    /// 📖️ Whether the fallback is a value of the standard, which a row then states with its source.
    pub standard: bool,
}

const fn valid(entries: &'static [&'static str], keys: &'static [&'static str], en: &'static str, de: &'static str) -> ValidFallback {
    ValidFallback { entries, keys, en, de, standard: false }
}

/// 📖️ A value that a clause states for an input that is not entered.
const fn stated(entries: &'static [&'static str], keys: &'static [&'static str], en: &'static str, de: &'static str) -> ValidFallback {
    ValidFallback { entries, keys, en, de, standard: true }
}

/// 📋️ The fallback values that a clause states or that lie on the safe side. The clause references are not checked against the printed standards.
pub const VALID_FALLBACKS: &[ValidFallback] = &[
    stated(&[], &["es"], "E_s = 200 GPa, EN 1992-1-1 3.2.7(4)", "E_s = 200 GPa, EN 1992-1-1 3.2.7(4)"),
    valid(&[], &["situation"], "persistent situation: the larger partial factors", "ständige Situation: die größeren Teilsicherheitsbeiwerte"),
    valid(&["A-13"], &["steps", "kappa_points", "bisect"], "resolution of the numerical method", "Auflösung des numerischen Verfahrens"),
    valid(&["S-04", "S-11"], &["points"], "resolution of the numerical method", "Auflösung des numerischen Verfahrens"),
    valid(&["S-06"], &["step_deg"], "resolution of the numerical method", "Auflösung des numerischen Verfahrens"),
    valid(&["A-03"], &["m"], "one member: α_m = 1 is the largest value, 5.2(5)", "ein Bauteil: α_m = 1 ist der größte Wert, 5.2(5)"),
    stated(&["A-10"], &["ei"], "e_i = l_0/400, 5.2(9)", "e_i = l_0/400, 5.2(9)"),
    stated(&["A-11"], &["c0"], "c_0 = 8 gives the largest β, 5.8.7.3(2)", "c_0 = 8 ergibt das größte β, 5.8.7.3(2)"),
    valid(&["A-15"], &["transient"], "persistent situation: the stricter limits, 5.9(3)", "ständige Situation: die strengeren Grenzen, 5.9(3)"),
    valid(&["AF-01", "AL-01"], &["cot_theta"], "chosen strut angle; reinforcement and strut use the same angle", "gewählte Strebenneigung; Bewehrung und Strebe nutzen dieselbe Neigung"),
    valid(&["AJ-01"], &["b"], "reinforcement per metre", "Bewehrung je Meter"),
    valid(&["AJ-02"], &["n_bars"], "one bar carries the whole tie force", "ein Stab trägt die ganze Zugkraft"),
    stated(&["AK-01"], &["chi"], "χ = 0.8, Annex KK", "χ = 0,8, Anhang KK"),
    valid(&["B-03"], &["k_conf", "sum_ast", "welded", "p_transverse"], "no reduction of the anchorage length, 8.4.4", "keine Abminderung der Verankerungslänge, 8.4.4"),
    valid(&["B-04"], &["p_transverse", "alpha1", "alpha3"], "no reduction of the lap length, 8.7.3", "keine Abminderung der Übergreifungslänge, 8.7.3"),
    valid(&["B-05"], &["situation"], "the smaller number of bars, 8.9.1(2)", "die kleinere Stabanzahl, 8.9.1(2)"),
    valid(&["BR-02"], &["precast"], "the larger allowance Δc_dev", "das größere Vorhaltemaß Δc_dev"),
    valid(&["BR-05", "SL-04"], &["h_member", "thin_early_age"], "the largest k and no reduction for early cracking: the most reinforcement, 7.3.2(2)", "das größte k und keine Abminderung für frühe Rissbildung: die meiste Bewehrung, 7.3.2(2)"),
    valid(&["BR-05", "LQ-01", "LQ-03", "SL-06"], &["exposure"], "the smallest crack width limit of Table 7.1N", "die kleinste Rissbreitengrenze der Tabelle 7.1N"),
    stated(&["BR-07"], &["wheel_print"], "wheel area 400 × 400 mm of load model 1, EN 1991-2 4.3.2", "Radaufstandsfläche 400 × 400 mm des Lastmodells 1, EN 1991-2 4.3.2"),
    valid(&["D-02"], &["air_entrained"], "no reduction of the strength class", "keine Abminderung der Festigkeitsklasse"),
    valid(&["D-03"], &["dc_st", "dc_add"], "no reduction of the cover, 4.4.1.2", "keine Abminderung der Betondeckung, 4.4.1.2"),
    valid(&["D-04", "BR-02", "LQ-05"], &["slab", "special"], "no reduction of the structural class", "keine Abminderung der Anforderungsklasse"),
    stated(&["D-04", "BR-02", "LQ-05"], &["dc_dev"], "Δc_dev of the national annex, 4.4.1.3", "Δc_dev des Nationalen Anhangs, 4.4.1.3"),
    valid(&["D-30", "DT-01"], &["ac"], "the web alone gives the smaller maximum, 9.2.1.1(3)", "der Steg allein ergibt den kleineren Höchstwert, 9.2.1.1(3)"),
    valid(&["DT-02"], &["cot_theta", "cot_alpha"], "the largest shift a_l, 9.2.1.3(2)", "das größte Versatzmaß a_l, 9.2.1.3(2)"),
    valid(&["DT-03", "V-03", "P-04"], &["alpha_deg"], "vertical links, the least favourable inclination", "senkrechte Bügel, die ungünstigste Neigung"),
    valid(&["DT-09"], &["at_laps"], "the smaller maximum outside laps, 9.5.2(3)", "der kleinere Höchstwert außerhalb von Stößen, 9.5.2(3)"),
    stated(&["F-04"], &["gamma_f_fat"], "γ_F,fat = 1.0, 6.8.4(1)", "γ_F,fat = 1,0, 6.8.4(1)"),
    valid(&["F-07", "BR-04"], &["lambda_max"], "no upper limit of λ", "keine obere Grenze von λ"),
    valid(&["FA-03", "FA-04", "FA-05", "FA-08", "FA-09", "FA-11", "FA-13"], &["cracked"], "cracked concrete, EN 1992-4 4.7", "gerissener Beton, EN 1992-4 4.7"),
    valid(&["FA-03", "FA-05", "FA-08", "FA-11", "FA-13"], &["z_compression"], "ψ_M,N = 1, no increase by a compression load", "ψ_M,N = 1, keine Erhöhung durch eine Drucklast"),
    valid(&["FA-01"], &["x_min", "x_max", "y_min", "y_max"], "edges do not change the load distribution", "Ränder ändern die Lastverteilung nicht"),
    valid(&["SG-01"], &["fyk", "k", "eps_uk"], "the strength does not change the geometry", "die Festigkeit ändert die Geometrie nicht"),
    valid(&["SG-02"], &["fyk", "k", "eps_uk"], "linear-elastic steel", "linear-elastischer Stahl"),
    valid(&["FA-05"], &["splitting_reinforcement"], "the splitting verification is not waived", "der Spaltnachweis entfällt nicht"),
    valid(&["FA-06"], &["s2"], "resistance of a single anchor", "Widerstand eines Einzelankers"),
    valid(&["FA-07"], &["alpha_m"], "α_M = 1, the free fixture", "α_M = 1, das freie Anbauteil"),
    valid(&["FA-09"], &["edge_reinforcement", "s2", "alpha_v_deg"], "no increase of the edge resistance", "keine Erhöhung des Kantenwiderstands"),
    valid(&["LQ-01"], &["x_compression"], "no compression zone fails the check", "ohne Druckzone ist der Nachweis nicht erfüllt"),
    stated(&["LQ-02"], &["alpha_c"], "α_c = 10⁻⁵/K, 3.1.3(5)", "α_c = 10⁻⁵/K, 3.1.3(5)"),
    valid(&["M-08"], &["inclined"], "inclined branch of 3.2.7(2)", "geneigter Ast nach 3.2.7(2)"),
    stated(&["M-09"], &["ep", "eps_ud"], "E_p = 195 GPa and ε_ud = 0.02, 3.3.6", "E_p = 195 GPa und ε_ud = 0,02, 3.3.6"),
    stated(&["A-10", "A-13", "LQ-03", "S-01", "S-02", "S-04", "S-06", "S-10", "S-11", "SG-01", "SG-02", "SL-06"], &["ep", "eps_ud_p", "fpk"], "E_p = 195 GPa, ε_ud = 0.02 and f_p0.1k/f_pk = 0.9, 3.3.6", "E_p = 195 GPa, ε_ud = 0,02 und f_p0,1k/f_pk = 0,9, 3.3.6"),
    valid(&["P-01", "P-02", "P-03", "P-04", "P-05", "P-07"], &["e1", "e2"], "the shortest perimeter", "der kürzeste Rundschnitt"),
    valid(&["P-01"], &["capital_l"], "no column head, the shortest perimeter", "keine Stützenkopfverstärkung, der kürzeste Rundschnitt"),
    valid(&["P-03", "P-04", "P-05", "P-07", "BR-07"], &["delta_v"], "no relief of the punching force", "keine Entlastung der Durchstanzkraft"),
    valid(&["BR-07"], &["circular"], "a wheel area is rectangular", "eine Radaufstandsfläche ist rechteckig"),
    stated(&["P-02", "P-03", "P-04", "P-05", "P-07", "BR-07"], &["beta_computed"], "β of 6.4.3(6)", "β nach 6.4.3(6)"),
    valid(&["P-02", "P-03", "P-04", "P-05", "P-07", "BR-07"], &["e_par"], "the eccentricity of the entered actions", "die Ausmitte der eingegebenen Einwirkungen"),
    stated(&["P-04"], &["sr", "st"], "the largest permitted spacing, 9.4.3(1), gives the most reinforcement", "der größte zulässige Abstand, 9.4.3(1), ergibt die meiste Bewehrung"),
    valid(&["P-04", "P-05"], &["approval"], "no increase by an approval", "keine Erhöhung durch eine Zulassung"),
    valid(&["P-06"], &["sigma_gd"], "no relief by the soil pressure", "keine Entlastung durch den Sohldruck"),
    valid(&["P-07"], &["p_force", "tendon_angle"], "no relief by inclined tendons", "keine Entlastung durch geneigte Spannglieder"),
    valid(&["PR-03"], &["system"], "pretensioning: the full elastic loss", "sofortiger Verbund: der volle elastische Verlust"),
    stated(&["PR-05"], &["rho1000", "t_hours"], "ρ_1000 of the class and 500 000 h, 3.3.2", "ρ_1000 der Klasse und 500 000 h, 3.3.2"),
    stated(&["PR-06"], &["delta_sigma"], "Δσ_p,ULS of 5.10.8(2)", "Δσ_p,ULS nach 5.10.8(2)"),
    valid(&["PR-07"], &["bond"], "the wider scatter of post-tensioned tendons, 5.10.9(1)", "die größere Streuung bei nachträglichem Verbund, 5.10.9(1)"),
    valid(&["PR-10"], &["nonlinear_creep_proven"], "the smaller limit, 5.10.2.2(5)", "die kleinere Grenze, 5.10.2.2(5)"),
    stated(&["R-02", "R-03"], &["moisture"], "moisture 1.5 % of EN 1992-1-2 Annex A", "Feuchte 1,5 % nach EN 1992-1-2 Anhang A"),
    stated(&["R-06"], &["gamma_g", "gamma_q"], "partial factors of the national annex", "Teilsicherheitsbeiwerte des Nationalen Anhangs"),
    valid(&["S-03"], &["xi_lim"], "ξ at which the steel yields", "ξ, bei dem der Stahl fließt"),
    valid(&["S-24", "S-30", "S-31", "S-34", "SL-01", "SL-03", "SL-06", "SL-07", "SL-08", "LQ-03"], &["as2"], "no compression steel", "keine Druckbewehrung"),
    valid(&["SL-02"], &["imposed_only", "stage"], "the smallest stress limit, 7.2", "die kleinste Spannungsgrenze, 7.2"),
    valid(&["SL-06", "LQ-03"], &["duration", "ap"], "long-term load, no tendons, 7.3.4", "Langzeitbelastung, keine Spannglieder, 7.3.4"),
    stated(&["SL-06", "LQ-03"], &["k1"], "k_1 = 0.8, ribbed bars, 7.3.4(3)", "k_1 = 0,8, gerippte Stäbe, 7.3.4(3)"),
    stated(&["SL-06"], &["wk_lim"], "limit of Table 7.1N with the national annex", "Grenzwert der Tabelle 7.1N mit dem Nationalen Anhang"),
    valid(&["SL-07"], &["as_req"], "A_s,req = A_s,prov: no increase of the limit, 7.4.2(2)", "A_s,erf = A_s,vorh: keine Erhöhung der Grenze, 7.4.2(2)"),
    stated(&["SL-08"], &["beta"], "β = 0.5 for sustained loads, 7.4.3(3)", "β = 0,5 für Dauerlasten, 7.4.3(3)"),
    valid(&["ST-03"], &["confinement"], "no increase by confinement", "keine Erhöhung durch Umschnürung"),
    valid(&["T-02"], &["tension_share"], "the whole longitudinal torsion steel lies in the tension chord", "die ganze Torsionslängsbewehrung liegt im Zuggurt"),
    valid(&["T-04", "V-08"], &["asl"], "ρ_l = 0", "ρ_l = 0"),
    stated(&["BR-03", "T-04", "V-03", "V-08"], &["z"], "z = 0.9 d, 6.2.3(1)", "z = 0,9 d, 6.2.3(1)"),
    stated(&["A-09", "BR-08"], &["phi_ef"], "A = 0.7, 5.8.3.1(1)", "A = 0,7, 5.8.3.1(1)"),
    stated(&["A-09", "BR-08"], &["as"], "B = 1.1, 5.8.3.1(1)", "B = 1,1, 5.8.3.1(1)"),
    stated(&["A-09", "BR-08"], &["rm"], "C = 0.7, 5.8.3.1(1)", "C = 0,7, 5.8.3.1(1)"),
    valid(&["V-05", "BR-03"], &["beta", "rho"], "the whole force in the new concrete, no reinforcement, 6.2.5(1)", "die ganze Kraft im neuen Beton, keine Bewehrung, 6.2.5(1)"),
];

/// 🕳️ Whether the verification `entry_id` stays valid with the fallback of `key`.
pub fn is_valid_fallback(entry_id: &str, key: &str) -> bool {
    VALID_FALLBACKS.iter().any(|row| row.keys.contains(&key) && (row.entries.is_empty() || row.entries.contains(&entry_id)))
}

/// 🏷️ The input `key` of `entry_id` as the editor calls it, in English and German; an input without a vocabulary row keeps its key, which the law on the names refuses.
pub(super) fn input_name(entry_id: &str, key: &str) -> LocalizedCopy {
    let plain = |label: &str| inline_label(label).trim_end_matches(" (1 = yes)").trim_end_matches(" (1 = ja)").to_owned();
    input_row(entry_id, key).map_or_else(|| LocalizedCopy::new(key, key), |row| LocalizedCopy::new(plain(row.en), plain(row.de)))
}

fn input_row(entry_id: &str, key: &str) -> Option<&'static InputSpec> {
    spec::<En1992Cases>(entry_id, key).or_else(|| spec::<En1992Cases>(entry_id, &element_key(key, 0)))
}

/// 🏷️ An input with the value that stands in for it, a choice by its label and a yes or no as a word: `Strut inclination cot θ = 2.5`; `numbers` writes a number in English and German.
fn input_value(entry_id: &str, key: &str, value: &str, numbers: fn(&str) -> [String; 2]) -> [String; 2] {
    let name = input_name(entry_id, key);
    if value.is_empty() {
        return [name.en, name.de];
    }
    let row = input_row(entry_id, key);
    let [en, de] = match row.and_then(|row| row.choices.iter().find(|choice| choice.value == value)) {
        Some(choice) => [choice.en.to_owned(), choice.de.to_owned()],
        None if row.is_some_and(|row| row.yes_no) => if value == "0" { ["no", "nein"] } else { ["yes", "ja"] }.map(str::to_owned),
        None => numbers(value),
    };
    [format!("{} = {en}", name.en), format!("{} = {de}", name.de)]
}

/// 📖️ The note on the inputs that `entry` offers, that are not entered and for which a value of the standard stands in, in both languages; empty without one.
pub(super) fn stand_ins(entry: &Entry, read: &std::collections::BTreeMap<String, String>) -> (String, String) {
    let used: Vec<([String; 2], &ValidFallback)> = read
        .iter()
        .filter(|(key, _)| entry.inputs.contains(&key.as_str()))
        .filter_map(|(key, value)| {
            let row = VALID_FALLBACKS.iter().find(|row| row.standard && row.keys.contains(&key.as_str()) && (row.entries.is_empty() || row.entries.contains(&entry.id)))?;
            Some((input_value(entry.id, key, value, |value| value.parse::<f64>().map_or_else(|_| [value.to_owned(), value.to_owned()], |value| [f(value), f_de(value)])), row))
        })
        .collect();
    if used.is_empty() {
        return Default::default();
    }
    let list = |language: usize, reason: fn(&ValidFallback) -> &'static str| used.iter().map(|(input, row)| format!("{} ({})", input[language], reason(row))).collect::<Vec<_>>().join("; ");
    (
        format!(" [not entered, value of the standard: {}; not compared with the printed standard]", list(0, |row| row.en)),
        format!(" [nicht eingegeben, Wert der Norm: {}; nicht mit der gedruckten Norm verglichen]", list(1, |row| row.de)),
    )
}

/// 🚨️ The assumptions behind a result: the refusal that names the inputs that are not entered, one bilingual note for a result that fails already and one advisory remedy per input.
pub(super) struct OwnAssumptions {
    pub refusal: Refusal,
    pub en: String,
    pub de: String,
    pub remedies: Vec<Remedy>,
}

/// 🚨️ The assumptions of `entry_id` among the fallbacks `read` in one evaluation, `None` when each of them is valid.
pub(super) fn own_assumptions(entry_id: &str, case_id: &str, read: &std::collections::BTreeMap<String, String>) -> Option<OwnAssumptions> {
    use semio_s_plugin_norm_compliance::design_case::input_path;
    let own: Vec<(&String, &String)> = read.iter().filter(|(key, _)| !is_valid_fallback(entry_id, key)).collect();
    let (en, de): (Vec<String>, Vec<String>) = own.iter().map(|(key, value)| input_value(entry_id, key, value, |value| [value.to_owned(), german_number(value)])).map(|[en, de]| (en, de)).unzip();
    let (en, de) = (en.join(", "), de.join("; "));
    let keys: Vec<&str> = own.iter().map(|(key, _)| key.as_str()).collect();
    (!own.is_empty()).then(|| OwnAssumptions {
        refusal: not_entered(&keys),
        en: format!(" [own assumption, not entered: {en}]"),
        de: format!(" [eigene Annahme, nicht eingegeben: {de}]"),
        remedies: own
            .iter()
            .map(|(key, _)| {
                let path_key = if spec::<En1992Cases>(entry_id, key).is_some() { (*key).clone() } else { element_key(key, 0) };
                let row = spec::<En1992Cases>(entry_id, &path_key);
                let (en, de) = row.map_or((key.as_str(), key.as_str()), |row| (row.en, row.de));
                let target = SubjectRef::new(case_id, input_path(case_id, &path_key, row.is_none_or(|row| row.is_number())), LocalizedCopy::new(en, de));
                Remedy::advisory(target, LocalizedCopy::new(format!("Enter the input {en}."), format!("Die Eingabe {de} eingeben.")))
            })
            .collect(),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
