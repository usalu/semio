//! 🛞️ Fatigue resistance of EN 1993-1-9 Table 8.6 hollow-section details.

use super::{Inputs, Outcome, QuantityKind, Row, fatigue, frequent_factor, nominal_direct_checks, written};
use semio_s_plugin_norm_compliance::{german_number, Refusal};

/// 🛞️ Verifies the tube longitudinal stress and the separate weld shear for a slotted tube.
pub fn hollow_section_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("hollow_execution")? != "confirmed" {
        return Err(Refusal::new("en1993.t86.basis", &["hollow_execution"], "Confirm geometry, fabrication, inspection and stress location of the detail in Table 8.6", "Geometrie, Ausführung, Prüfung und Spannungsstelle des Details nach Tabelle 8.6 bestätigen"));
    }
    let thickness = q.n("hollow_wall")?;
    let limit = fatigue("t86.wall");
    if !(0.0 < thickness && thickness <= limit) {
        let limit_de = german_number(limit);
        return Err(Refusal::new("en1993.t86.wall", &["hollow_wall"], format!("Table 8.6 applies to wall thicknesses above 0 and up to {limit} mm"), format!("Tabelle 8.6 gilt für Wanddicken über 0 bis {limit_de} mm")));
    }
    let detail = q.t("hollow_detail")?;
    let step = fatigue("t86.wall-step");
    let thick = thickness > step;
    let (row, key) = match detail {
        "flattened" => {
            let diameter = q.n("hollow_diameter")?;
            let limit = fatigue("t86.1.diameter");
            if !(0.0 < diameter && diameter < limit) {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t86.diameter", &["hollow_diameter"], format!("Table 8.6, detail 1 applies to tube diameters above 0 and below {limit} mm"), format!("Tabelle 8.6, Detail 1 gilt für Rohrdurchmesser über 0 und unter {limit_de} mm")));
            }
            (1, "t86.1")
        }
        "slotted" => {
            let angle = q.n("hollow_slot_angle")?;
            if !(0.0..=180.0).contains(&angle) {
                return Err(Refusal::new("en1993.t86.slot-angle", &["hollow_slot_angle"], "Enter a slot angle of 0° to 180°", "Einen Schlitzwinkel von 0° bis 180° eingeben"));
            }
            (2, if angle <= 45.0 { "t86.2.flat" } else { "t86.2.steep" })
        }
        "chs-butt" | "rhs-butt" => {
            let weld = q.positive("hollow_weld_dimension")?;
            let reinforcement = q.n("hollow_reinforcement")?;
            let share = fatigue("t86.reinforcement");
            if !(0.0..=share * weld).contains(&reinforcement) {
                let limit = 100.0 * share;
                return Err(Refusal::new("en1993.t86.reinforcement", &["hollow_reinforcement", "hollow_weld_dimension"], format!("For Table 8.6, details 3 and 4 the weld reinforcement must be between 0 and {limit:.0} % of the weld dimension"), format!("Für Tabelle 8.6, Details 3 und 4 muss die Nahtüberhöhung zwischen 0 und {limit:.0} % der Nahtabmessung liegen")));
            }
            match (detail, thick) {
                ("chs-butt", false) => (3, "t86.3.thin"),
                ("chs-butt", true) => (3, "t86.3.thick"),
                (_, false) => (4, "t86.4.thin"),
                (_, true) => (4, "t86.4.thick"),
            }
        }
        "non-load-bearing" => {
            let width = q.n("hollow_attachment_width")?;
            let limit = fatigue("t86.5.width");
            if !(0.0 < width && width <= limit) {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t86.attachment", &["hollow_attachment_width"], format!("Table 8.6, detail 5 applies to attachment widths above 0 and up to {limit} mm along the stress; use Table 8.4 for wider attachments"), format!("Tabelle 8.6, Detail 5 gilt für Anschlussbreiten über 0 bis {limit_de} mm in Spannungsrichtung; für breitere Anschlüsse Tabelle 8.4 verwenden")));
            }
            (5, "t86.5")
        }
        "chs-butt-endplate" if thick => (6, "t86.6.thick"),
        "chs-butt-endplate" => (6, "t86.6.thin"),
        "rhs-butt-endplate" if thick => (7, "t86.7.thick"),
        "rhs-butt-endplate" => (7, "t86.7.thin"),
        "chs-fillet-endplate" | "rhs-fillet-endplate" if thick => {
            let limit = step;
            let limit_de = german_number(limit);
            return Err(Refusal::new("en1993.t86.endplate-wall", &["hollow_wall"], format!("Table 8.6, details 8 and 9 (end plates with fillet welds) apply to wall thicknesses up to {limit} mm"), format!("Tabelle 8.6, Details 8 und 9 (Kopfplatten mit Kehlnähten) gelten für Wanddicken bis {limit_de} mm")));
        }
        "chs-fillet-endplate" => (8, "t86.8"),
        "rhs-fillet-endplate" => (9, "t86.9"),
        _ => return Err(Refusal::new("en1993.detail.select", &["hollow_detail"], "Select a construction detail of Table 8.6", "Ein Konstruktionsdetail aus Tabelle 8.6 wählen")),
    };
    let equivalent = q.non_negative("hollow_range")?;
    let frequent = q.non_negative("hollow_frequent")?;
    let gamma_ff = q.positive("gamma_ff")?;
    let gamma_mf = q.positive("gamma_mf")?;
    let fy = q.positive("fy")?;
    let mut rows = nominal_direct_checks(q, equivalent, frequent, fatigue(key), written(|w| format!("{} 8.6({row}), t = {} mm", w.say("Table", "Tabelle"), w.n(format_args!("{thickness:.2}")))))?;
    if row == 2 {
        let shear = q.non_negative("hollow_weld_shear")?;
        let frequent_shear = q.non_negative("hollow_weld_frequent_shear")?;
        let demand = gamma_ff * shear;
        let (category, factor) = (fatigue("t85.8-9.shear"), frequent_factor());
        let capacity = category / gamma_mf;
        let frequent_limit = factor * fy / 3.0_f64.sqrt();
        rows.extend([
            Row::new("weld-shear-fatigue", "Weld throat shear fatigue", "Schubermüdung im Nahtquerschnitt", QuantityKind::Stress, demand * 1e6, capacity * 1e6,
                written(|w| format!("{} 8.5(8): Δτ_C = {} MPa, m = 5. γ_Ff Δτ_E,2 = {} MPa ≤ Δτ_C/γ_Mf = {} MPa.", w.say("Table", "Tabelle"), w.n(category), w.n(format_args!("{demand:.2}")), w.n(format_args!("{capacity:.2}"))))),
            Row::new("weld-shear-frequent", "Frequent weld throat shear range", "Häufige Schubspannungsschwingbreite im Nahtquerschnitt", QuantityKind::Stress, frequent_shear * 1e6, frequent_limit * 1e6,
                written(|w| format!("Δτ(ψ₁ Q_k) = {} MPa ≤ {} f_y / √3 = {} MPa.", w.n(format_args!("{frequent_shear:.2}")), w.n(factor), w.n(format_args!("{frequent_limit:.2}"))))),
        ]);
    }
    Ok(rows)
}
