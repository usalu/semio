//! 🔩️ Fatigue of unwelded members and mechanically fastened joints under EN 1993-1-9 Table 8.1.

use super::{Inputs, Outcome, QuantityKind, Row, fatigue, frequent_factor, nominal_direct_checks, written};
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy, Refusal};

fn clearance(q: &Inputs<'_>) -> Result<(), Refusal> {
    let d = q.positive("detail81_diameter")?;
    let (edge, spacing) = (fatigue("t81.holes.edge"), fatigue("t81.holes.pitch"));
    for key in ["detail81_end_parallel", "detail81_edge_transverse"] {
        if q.positive(key)? < edge * d {
            return Err(Refusal::new("en1993.t81.edge", &[key], format!("“{{label}}” must be at least {edge} times the diameter d"), format!("„{{label}}“ muss mindestens das {}-Fache des Durchmessers d betragen", german_number(edge))));
        }
    }
    for key in ["detail81_pitch_parallel", "detail81_pitch_transverse"] {
        let pitch = q.non_negative(key)?;
        if pitch > 0.0 && pitch < spacing * d {
            return Err(Refusal::new("en1993.t81.pitch", &[key], format!("“{{label}}” must be at least {spacing} times the diameter d, or 0 without a neighbouring hole"), format!("„{{label}}“ muss mindestens das {}-Fache des Durchmessers d betragen, oder 0 ohne benachbartes Loch", german_number(spacing))));
        }
    }
    Ok(())
}

fn shear_rows(q: &Inputs<'_>, equivalent: f64, frequent: f64, reference: (&str, &str)) -> Outcome {
    let demand = q.n("gamma_ff")? * equivalent;
    let (category, factor) = (fatigue("t81.shear"), frequent_factor());
    let limit = category / q.n("gamma_mf")?;
    let frequent_limit = factor * q.n("fy")? / 3.0_f64.sqrt();
    Ok(vec![
        Row::new("shear-fatigue", "Nominal shear fatigue", "Ermüdung unter Nennschubspannung", QuantityKind::Stress, demand * 1e6, limit * 1e6,
            written(|w| format!("{}. Δτ_C = {} MPa, m = 5. γ_Ff Δτ_E,2 = {} MPa ≤ Δτ_C/γ_Mf = {} MPa.", w.say(reference.0, reference.1), w.n(category), w.n(format_args!("{demand:.2}")), w.n(format_args!("{limit:.2}"))))),
        Row::new("shear-frequent", "Frequent shear range", "Häufige Schubspannungsschwingbreite", QuantityKind::Stress, frequent * 1e6, frequent_limit * 1e6,
            written(|w| format!("Δτ(ψ₁ Q_k) = {} MPa ≤ {} f_y / √3 = {} MPa.", w.n(format_args!("{frequent:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
    ])
}

fn member_shear(q: &Inputs<'_>, detail: &str) -> Outcome {
    let static_moment = q.non_negative("detail81_first_moment")?;
    let inertia = q.positive("detail81_inertia")?;
    let thickness = q.positive("detail81_thickness")?;
    let stress_per_force = static_moment / inertia / thickness;
    let equiv = q.non_negative("detail81_shear_force")? * stress_per_force;
    let frequent = q.non_negative("detail81_frequent_force")? * stress_per_force;
    if ![equiv, frequent].into_iter().all(f64::is_finite) {
        return Err(Refusal::inconsistent(&["detail81_first_moment", "detail81_inertia", "detail81_thickness", "detail81_shear_force", "detail81_frequent_force"]));
    }
    let reference = if detail == "rolled-shear" { ("Table 8.1(6), Δτ = ΔV S/(I t) in the rolled section", "Tabelle 8.1(6), Δτ = ΔV S/(I t) im gewalzten Querschnitt") } else { ("Table 8.1(7), Δτ = ΔV S/(I t) in the seamless section", "Tabelle 8.1(7), Δτ = ΔV S/(I t) im nahtlosen Querschnitt") };
    shear_rows(q, equiv, frequent, reference)
}

fn bolt_shear(q: &Inputs<'_>) -> Outcome {
    if q.t("detail81_threads")? != "outside" {
        return Err(Refusal::new("en1993.t81.threads", &["detail81_threads"], "Table 8.1, detail 15 applies only with the thread outside the shear plane", "Tabelle 8.1, Detail 15 gilt nur, wenn das Gewinde außerhalb der Scherfuge liegt"));
    }
    match q.t("detail81_bolt_type")? {
        "fitted" => {}
        "normal" if q.t("detail81_reversal")? != "none" => {
            return Err(Refusal::new("en1993.t81.bolt-reversal", &["detail81_reversal", "detail81_bolt_type"], "Table 8.1, detail 15 with normal bolts applies only without load reversal; use fitted bolts otherwise", "Tabelle 8.1, Detail 15 gilt mit normalen Schrauben nur ohne Lastumkehr; sonst Passschrauben verwenden"));
        }
        "normal" if !matches!(q.t("detail81_bolt_grade")?, "5.6" | "8.8" | "10.9") => {
            return Err(Refusal::new("en1993.t81.bolt-class", &["detail81_bolt_grade"], "Table 8.1, detail 15 with normal bolts applies to the classes 5.6, 8.8 and 10.9", "Tabelle 8.1, Detail 15 gilt mit normalen Schrauben für die Klassen 5.6, 8.8 und 10.9"));
        }
        "normal" => {}
        other => return Err(Refusal::not_offered("detail81_bolt_type", other)),
    }
    shear_rows(q, q.non_negative("detail81_range")?, q.non_negative("detail81_frequent")?, ("Table 8.1(15), nominal shear in the bolt shank section", "Tabelle 8.1(15), Nennschubspannung im Schaftquerschnitt der Schraube"))
}

/// 🔩️ Selects the tabulated fatigue category for the member or joint and checks the designated stress section.
pub fn plain_and_fastened_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("detail81_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.t81.basis", &["detail81_basis"], "Confirm material, execution and the cross-section the stress refers to: gross, net, tensile stress area or shank", "Werkstoff, Ausführung und den Bezugsquerschnitt der Spannung bestätigen: Brutto-, Netto-, Spannungs- oder Schaftquerschnitt"));
    }
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    let detail = q.t("detail81_detail")?;
    let (category, reference) = match detail {
        "rolled-plate" | "rolled-profile" | "seamless" | "cut-machined" | "cut-dressed" => {
            let weathering = match q.t("detail81_steel")? {
                "ordinary" => false,
                "weathering" => true,
                _ => return Err(Refusal::new("en1993.t81.steel", &["detail81_steel"], "Select ordinary or weathering steel; weathering steel has a lower category", "Normalen oder wetterfesten Stahl wählen; wetterfester Stahl hat einen niedrigeren Kerbfall")),
            };
            let table_row = match detail {
                "cut-machined" => "t81.4",
                "cut-dressed" => "t81.5",
                _ => "t81.1-3",
            };
            let category = if weathering { fatigue(&format!("{table_row}.weathering")) } else { fatigue(table_row) };
            let reference = match detail {
                "rolled-plate" => ("Table 8.1(1), as-rolled plate or flats", "Tabelle 8.1(1), gewalztes Blech oder Flachstahl"),
                "rolled-profile" => ("Table 8.1(2), rolled profile", "Tabelle 8.1(2), Walzprofil"),
                "seamless" => ("Table 8.1(3), seamless circular or rectangular section", "Tabelle 8.1(3), nahtloses rundes oder rechteckiges Hohlprofil"),
                "cut-machined" => ("Table 8.1(4), machine-cut plate with dressed edge", "Tabelle 8.1(4), maschinell geschnittenes Blech mit nachgearbeiteter Kante"),
                _ => ("Table 8.1(5), qualified cut plate", "Tabelle 8.1(5), geschnittenes Blech, das die Bedingungen erfüllt"),
            };
            (category, reference)
        }
        "rolled-shear" | "seamless-shear" => return member_shear(q, detail),
        "double-preloaded" | "double-fitted" | "single-preloaded" | "holes" | "single-fitted" | "clearance-no-preload" => {
            clearance(q)?;
            match detail {
                "double-preloaded" => (fatigue("t81.8"), ("Table 8.1(8), gross section of double-covered preloaded joint", "Tabelle 8.1(8), Bruttoquerschnitt der zweischnittigen vorgespannten Verbindung")),
                "double-fitted" => (fatigue("t81.9-11"), ("Table 8.1(9), net section of double-covered fitted or non-preloaded injection joint", "Tabelle 8.1(9), Nettoquerschnitt der zweischnittigen Verbindung mit Passschrauben oder nicht vorgespannten Injektionsschrauben")),
                "single-preloaded" => (fatigue("t81.9-11"), ("Table 8.1(10), gross section of one-sided preloaded joint", "Tabelle 8.1(10), Bruttoquerschnitt der einschnittigen vorgespannten Verbindung")),
                "holes" => (fatigue("t81.9-11"), ("Table 8.1(11), net section with holes under bending and axial force", "Tabelle 8.1(11), Nettoquerschnitt mit Löchern unter Biegung und Normalkraft")),
                "single-fitted" => (fatigue("t81.12"), ("Table 8.1(12), net section of one-sided fitted or non-preloaded injection joint", "Tabelle 8.1(12), Nettoquerschnitt der einschnittigen Verbindung mit Passschrauben oder nicht vorgespannten Injektionsschrauben")),
                _ => {
                    if q.t("detail81_reversal")? != "none" {
                        return Err(Refusal::new("en1993.t81.reversal", &["detail81_reversal"], "Table 8.1, detail 13 applies only without load reversal: non-preloaded bolts in clearance holes", "Tabelle 8.1, Detail 13 gilt nur ohne Lastumkehr: nicht vorgespannte Schrauben in Löchern mit Lochspiel"));
                    }
                    (fatigue("t81.13"), ("Table 8.1(13), net section with non-preloaded clearance-hole bolts", "Tabelle 8.1(13), Nettoquerschnitt mit nicht vorgespannten Schrauben mit Lochspiel"))
                }
            }
        }
        "bolt-tension" => {
            let d = q.positive("detail81_diameter")?;
            let reference = fatigue("t81.14.reference");
            (fatigue("t81.14") * (reference / d.max(reference)).powf(fatigue("t81.14.exponent")), ("Table 8.1(14), bolt tensile stress area with prying and other bending effects", "Tabelle 8.1(14), Spannungsquerschnitt der Schraube mit Abstützkräften und weiteren Biegeeinflüssen"))
        }
        "bolt-shear" => return bolt_shear(q),
        _ => return Err(Refusal::new("en1993.detail.select", &["detail81_detail"], "Select a construction detail of Table 8.1", "Ein Konstruktionsdetail aus Tabelle 8.1 wählen")),
    };
    nominal_direct_checks(q, q.non_negative("detail81_range")?, q.non_negative("detail81_frequent")?, category, LocalizedCopy::new(reference.0, reference.1))
}
