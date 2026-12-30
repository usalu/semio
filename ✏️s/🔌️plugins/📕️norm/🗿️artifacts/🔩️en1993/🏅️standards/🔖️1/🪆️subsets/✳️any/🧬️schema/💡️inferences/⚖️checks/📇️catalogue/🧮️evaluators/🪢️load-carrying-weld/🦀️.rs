//! 🪢️ EN 1993-1-9 Table 8.5 fatigue of load-carrying welded joints.

use super::{Inputs, Outcome, QuantityKind, Row, fatigue, frequent_factor, nominal_direct_checks, written};
use semio_s_plugin_norm_compliance::{german_number, Refusal};
use std::ops::Bound;

/// 📏️ Category of detail 1 for the dimension ℓ and the plate thickness; `keys` names the inputs behind the two.
pub(super) fn toe_category(length: f64, thickness: f64, keys: [&str; 2]) -> Result<f64, Refusal> {
    if let Some((key, _)) = keys.into_iter().zip([length, thickness]).find(|(_, value)| !(value.is_finite() && *value > 0.0)) {
        return Err(Refusal::out_of_range(key, (Bound::Excluded(0.0), Bound::Unbounded)));
    }
    Ok(fatigue(match length {
        l if l < 50.0 => "t85.1.l50",
        l if l == 50.0 => return Err(Refusal::new("en1993.t85.l50", &[keys[0]], "Table 8.5, detail 1 gives no category for exactly ℓ = 50 mm, only below and above; use a documented category", "Tabelle 8.5, Detail 1 nennt für genau ℓ = 50 mm keinen Kerbfall, nur darunter und darüber; einen belegten Kerbfall verwenden")),
        l if l <= 80.0 => "t85.1.l80",
        l if l <= 100.0 => "t85.1.l100",
        l if l <= 120.0 || thickness <= 20.0 => "t85.1.l120",
        l if l <= 200.0 || thickness <= 30.0 => "t85.1.l200",
        l if l <= 300.0 || thickness <= 50.0 => "t85.1.l300",
        _ => "t85.1.long",
    }))
}

const TOE: [&str; 2] = ["weld85_length", "weld85_plate"];

fn cover_category(q: &Inputs<'_>) -> Result<f64, Refusal> {
    let length = q.positive("weld85_length")?;
    let thickness = q.positive("weld85_plate")?;
    let cover = q.positive("weld85_cover")?;
    if length < 300.0 {
        return toe_category(length, thickness, TOE);
    }
    let plate = if cover < thickness { "thinner" } else { "thicker" };
    let band = match thickness {
        t if t <= 20.0 => "t20",
        t if t <= 30.0 => "t30",
        t if t <= 50.0 => "t50",
        _ => "t-over-50",
    };
    Ok(fatigue(&format!("t85.6.{plate}.{band}")))
}

fn end_distance(q: &Inputs<'_>) -> Result<(), Refusal> {
    let distance = q.n("weld85_end_distance")?;
    let limit = fatigue("t85.4-9.end");
    if !distance.is_finite() || distance < limit {
        let limit_de = german_number(limit);
        return Err(Refusal::new("en1993.t85.end", &["weld85_end_distance"], format!("The weld must end at least {limit} mm from the plate end"), format!("Die Naht muss mindestens {limit_de} mm vor dem Blechende enden")));
    }
    Ok(())
}

fn toe_and_root_alignment(q: &Inputs<'_>) -> Result<(), Refusal> {
    let thickness = q.positive("weld85_intermediate")?;
    let offset = q.n("weld85_misalignment")?;
    let share = fatigue("t85.misalignment");
    if !(0.0..=share * thickness).contains(&offset) {
        let limit = 100.0 * share;
        return Err(Refusal::new("en1993.t85.misalignment", &["weld85_misalignment", "weld85_intermediate"], format!("The misalignment of the loaded plates must be between 0 and {limit:.0} % of the intermediate plate thickness"), format!("Der Versatz der belasteten Bleche muss zwischen 0 und {limit:.0} % der Dicke des Zwischenblechs liegen")));
    }
    Ok(())
}

fn shear_rows(q: &Inputs<'_>, reference: (&str, &str)) -> Outcome {
    let range = q.non_negative("weld85_shear")?;
    let frequent = q.non_negative("weld85_shear_frequent")?;
    let demand = q.n("gamma_ff")? * range;
    let (category, factor) = (fatigue("t85.8-9.shear"), frequent_factor());
    let limit = category / q.n("gamma_mf")?;
    let frequent_limit = factor * q.n("fy")? / 3.0_f64.sqrt();
    Ok(vec![
        Row::new("weld-shear-fatigue", "Weld throat shear fatigue", "Schubermüdung im Nahtquerschnitt", QuantityKind::Stress, demand * 1e6, limit * 1e6,
            written(|w| format!("{}. Δτ_C = {} MPa, m = 5. γ_Ff Δτ_E,2 = {} MPa ≤ Δτ_C/γ_Mf = {} MPa.", w.say(reference.0, reference.1), w.n(category), w.n(format_args!("{demand:.2}")), w.n(format_args!("{limit:.2}"))))),
        Row::new("weld-shear-frequent", "Frequent weld throat shear range", "Häufige Schubspannungsschwingbreite im Nahtquerschnitt", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6,
            written(|w| format!("Δτ(ψ₁ Q_k) = {} MPa ≤ {} f_y / √3 = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ])
}

fn root_rows(q: &Inputs<'_>) -> Outcome {
    let range = q.non_negative("weld85_root")?;
    let frequent = q.non_negative("weld85_root_frequent")?;
    let demand = q.n("gamma_ff")? * range;
    let (category, factor) = (fatigue("t85.3.root"), frequent_factor());
    let limit = category / q.n("gamma_mf")?;
    let frequent_limit = factor * q.n("fy")?;
    let mut rows = vec![
        Row::new("weld-root-fatigue", "Weld throat direct fatigue", "Normalspannungsermüdung im Nahtquerschnitt", QuantityKind::Stress, demand * 1e6, limit * 1e6,
            written(|w| format!("{} {}*. γ_Ff Δσ_w,E,2 = {} MPa ≤ Δσ_C/γ_Mf = {} MPa.", w.say("Table 8.5(3), category", "Tabelle 8.5(3), Kerbfall"), w.n(category), w.n(format_args!("{demand:.2}")), w.n(format_args!("{limit:.2}"))))),
        Row::new("weld-root-frequent", "Frequent weld throat direct range", "Häufige Normalspannungsschwingbreite im Nahtquerschnitt", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6,
            written(|w| format!("Δσ_w(ψ₁ Q_k) = {} MPa ≤ {} f_y = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ];
    let shear = shear_rows(q, ("Table 8.5(3)", "Tabelle 8.5(3)"))?;
    let interaction = (demand / limit).powi(3) + (shear[0].demand / shear[0].capacity).powi(5);
    rows.extend(shear);
    rows.push(Row::ratio("weld-root-interaction", "Combined weld throat fatigue", "Kombinierte Ermüdung im Nahtquerschnitt", interaction, written(|w| format!("{} (8.3). u_σ³ + u_τ⁵ = {} ≤ 1.", w.say("Eq.", "Gl."), w.n(format_args!("{interaction:.5}"))))));
    Ok(rows)
}

/// 🪢️ Classifies Table 8.5 joints and verifies each required stress location for the selected detail.
pub fn load_carrying_weld_fatigue(q: &Inputs<'_>) -> Outcome {
    let detail = q.t("weld85_detail")?;
    if detail == "stud" {
        return Err(Refusal::new("en1993.t85.stud", &["weld85_detail"], "Headed studs (Table 8.5, detail 10) are checked with EN 1994-2; select another detail here", "Kopfbolzendübel (Tabelle 8.5, Detail 10) werden nach EN 1994-2 nachgewiesen; hier ein anderes Detail wählen"));
    }
    if q.t("weld85_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.t85.basis", &["weld85_basis"], "Confirm geometry, fabrication, inspection and stress locations of the detail in Table 8.5", "Geometrie, Ausführung, Prüfung und Spannungsstellen des Details nach Tabelle 8.5 bestätigen"));
    }
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    let (reference, category) = match detail {
        "toe" | "modified-toe" | "root" | "lap-main" => {
            if detail == "lap-main" {
                end_distance(q)?;
            } else {
                toe_and_root_alignment(q)?;
            }
            let reference = match detail {
                "toe" => ("Table 8.5(1)", "Tabelle 8.5(1)"),
                "modified-toe" => ("Table 8.5(2), modified nominal stress", "Tabelle 8.5(2), modifizierte Nennspannung"),
                "root" => ("Table 8.5(3), loaded plate toe as detail 1", "Tabelle 8.5(3), Nahtübergang am belasteten Blech wie Detail 1"),
                _ => ("Table 8.5(4), main plate stress at the specified effective area", "Tabelle 8.5(4), Spannung im Hauptblech mit der angegebenen wirksamen Fläche"),
            };
            (reference, toe_category(q.n(TOE[0])?, q.n(TOE[1])?, TOE)?)
        }
        "lap-cover" => {
            end_distance(q)?;
            (("Table 8.5(5)", "Tabelle 8.5(5)"), fatigue("t85.5"))
        }
        "cover-end" => (("Table 8.5(6), base classification", "Tabelle 8.5(6), Grundeinstufung"), cover_category(q)?),
        "cover-reinforced" => {
            let cover = q.positive("weld85_cover")?;
            let weld = q.positive("weld85_reinforcing_length")?;
            let limit = fatigue("t85.7.length");
            if weld < limit * cover {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t85.reinforcing", &["weld85_reinforcing_length", "weld85_cover"], format!("The reinforcing weld at the end must be at least {limit} times as long as the cover plate is thick"), format!("Die Verstärkungsnaht am Ende muss mindestens {limit_de}-mal so lang sein, wie die Gurtlamelle dick ist")));
            }
            let limit = fatigue("t85.7.thickness");
            if cover > limit && !(0.0..fatigue("t85.7.slope")).contains(&q.n("weld85_slope")?) {
                let slope = fatigue("t85.7.slope");
                let (limit_de, slope_de) = (german_number(limit), german_number(slope));
                return Err(Refusal::new("en1993.t85.slope", &["weld85_slope"], format!("A cover plate thicker than {limit} mm requires an end slope below {slope}"), format!("Eine Gurtlamelle über {limit_de} mm Dicke verlangt eine Endneigung unter {slope_de}")));
            }
            (("Table 8.5(7), reinforced and flush-ground end weld", "Tabelle 8.5(7), verstärkte und bündig geschliffene Stirnnaht"), fatigue("t85.7"))
        }
        "continuous-shear" => return shear_rows(q, ("Table 8.5(8)", "Tabelle 8.5(8)")),
        "lap-shear" => {
            end_distance(q)?;
            return shear_rows(q, ("Table 8.5(9), shear based on the full weld length", "Tabelle 8.5(9), Schubspannung über die gesamte Nahtlänge"));
        }
        "ring-butt" => {
            let least = fatigue("t85.11.penetration");
            if !(least..=1.0).contains(&q.n("weld85_penetration")?) {
                let limit = 100.0 * least;
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t85.penetration", &["weld85_penetration"], format!("Table 8.5, detail 11 requires a butt weld penetration of at least {limit} % and a ground weld toe"), format!("Tabelle 8.5, Detail 11 verlangt eine Durchschweißung der Stumpfnaht von mindestens {limit_de} % und einen geschliffenen Nahtübergang")));
            }
            (("Table 8.5(11), tube section at ring flange", "Tabelle 8.5(11), Rohrquerschnitt am Ringflansch"), fatigue("t85.11"))
        }
        "ring-fillet" => (("Table 8.5(12), tube section at ring flange", "Tabelle 8.5(12), Rohrquerschnitt am Ringflansch"), fatigue("t85.12")),
        _ => return Err(Refusal::new("en1993.detail.select", &["weld85_detail"], "Select a construction detail of Table 8.5", "Ein Konstruktionsdetail aus Tabelle 8.5 wählen")),
    };
    let equivalent = q.non_negative("weld85_range")?;
    let frequent = q.non_negative("weld85_frequent")?;
    let reference = written(|w| {
        let place = w.say(reference.0, reference.1);
        if detail == "lap-cover" { format!("{place}, {} {}* {}", w.say("category", "Kerbfall"), w.n(category), w.say("at the overlap plate", "am überlappenden Blech")) } else { place.to_owned() }
    });
    let mut rows = nominal_direct_checks(q, equivalent, frequent, category, reference)?;
    match detail {
        "root" => rows.extend(root_rows(q)?),
        "lap-main" | "lap-cover" => rows.extend(shear_rows(q, ("Table 8.5(8), lap joint weld throat", "Tabelle 8.5(8), Nahtquerschnitt des Überlappstoßes"))?),
        _ => {}
    }
    Ok(rows)
}
