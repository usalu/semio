//! 🧱️ Fatigue of weld attachments and stiffeners under DIN EN 1993-1-9 Table 8.4.

use super::{Inputs, Outcome, fatigue, nominal_direct_checks};
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy, Refusal};

pub(super) fn longitudinal_category(length: f64) -> f64 {
    fatigue(match length {
        l if l <= 50.0 => "t84.1.l50",
        l if l <= 80.0 => "t84.1.l80",
        l if l <= 100.0 => "t84.1.l100",
        _ => "t84.1.long",
    })
}

pub(super) fn edge_gusset_category(radius: f64, length: f64) -> f64 {
    fatigue(if radius > fatigue("t84.3.radius") || radius / length >= 1.0 / 3.0 {
        "t84.4.large"
    } else if radius / length >= 1.0 / 6.0 {
        "t84.4.medium"
    } else {
        "t84.4.small"
    })
}

/// 🧱️ Chooses the classified detail for the nominal or specified principal stress range.
pub fn attachment_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("weld84_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.t84.basis", &["weld84_basis"], "Confirm detail, weld finishing and stress definition for Table 8.4", "Detail, Nahtnachbehandlung und Spannungsdefinition für Tabelle 8.4 bestätigen"));
    }
    let (reference, category) = match q.t("weld84_detail")? {
        "longitudinal" => {
            let length = q.positive("weld84_length")?;
            if q.positive("weld84_thickness")? >= q.positive("weld84_height")? {
                return Err(Refusal::new("en1993.t84.thinner", &["weld84_thickness", "weld84_height"], "Table 8.4, detail 1 requires an attachment thinner than it is high; otherwise check Table 8.5, detail 5 or 6", "Tabelle 8.4, Detail 1 verlangt einen Anschluss, der dünner als hoch ist; sonst Tabelle 8.5, Detail 5 oder 6 prüfen"));
            }
            (("Table 8.4(1), longitudinal attachment", "Tabelle 8.4(1), Längssteife"), longitudinal_category(length))
        }
        "sloped" => {
            let length = q.positive("weld84_length")?;
            let angle = q.n("weld84_angle")?;
            if length <= 100.0 {
                return Err(Refusal::new("en1993.t84.sloped-length", &["weld84_length"], "Table 8.4, detail 2 requires a length over 100 mm", "Tabelle 8.4, Detail 2 verlangt eine Länge über 100 mm"));
            }
            let limit = fatigue("t84.2.angle");
            if !(0.0..limit).contains(&angle) {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t84.sloped-angle", &["weld84_angle"], format!("Table 8.4, detail 2 requires a transition angle from 0° to below {limit}°"), format!("Tabelle 8.4, Detail 2 verlangt einen Übergangswinkel von 0° bis unter {limit_de}°")));
            }
            (("Table 8.4(2), longitudinal attachment with sloped transition", "Tabelle 8.4(2), Längssteife mit geneigtem Übergang"), fatigue("t84.2"))
        }
        "gusset-reinforced" => {
            let radius = q.positive("weld84_radius")?;
            let weld = q.positive("weld84_reinforced_length")?;
            let limit = fatigue("t84.3.radius");
            if radius <= limit {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t84.radius", &["weld84_radius"], format!("Table 8.4, detail 3 requires a radius over {limit} mm"), format!("Tabelle 8.4, Detail 3 verlangt einen Radius über {limit_de} mm")));
            }
            if weld <= radius {
                return Err(Refusal::new("en1993.t84.reinforcement", &["weld84_reinforced_length", "weld84_radius"], "Table 8.4, detail 3 requires a full-penetration reinforcement longer than the radius", "Tabelle 8.4, Detail 3 verlangt eine durchgeschweißte Verstärkungsnaht, die länger als der Radius ist"));
            }
            (("Table 8.4(3), reinforced and finished gusset transition", "Tabelle 8.4(3), verstärkter und bearbeiteter Übergang des Knotenblechs"), fatigue("t84.3"))
        }
        "gusset-edge" => {
            let radius = q.positive("weld84_radius")?;
            let length = q.positive("weld84_length")?;
            (("Table 8.4(4), corrected radius to length ratio r/ℓ", "Tabelle 8.4(4), berichtigtes Verhältnis Radius zu Länge r/ℓ"), edge_gusset_category(radius, length))
        }
        "gusset-as-welded" => (("Table 8.4(5), as-welded gusset without transition radius", "Tabelle 8.4(5), Knotenblech wie geschweißt ohne Ausrundung"), fatigue("t84.5")),
        detail @ ("transverse" | "beam-stiffener" | "web-stiffener" | "box-diaphragm") => {
            let length = q.positive("weld84_length")?;
            if length > 80.0 {
                return Err(Refusal::new("en1993.t84.length", &["weld84_length"], "Table 8.4 has categories for transverse attachments only up to ℓ = 80 mm", "Tabelle 8.4 enthält Kerbfälle für Queranschlüsse nur bis ℓ = 80 mm"));
            }
            let reference = match detail {
                "transverse" => ("Table 8.4(6), transverse plate stiffener", "Tabelle 8.4(6), Quersteife am Blech"),
                "beam-stiffener" => ("Table 8.4(7), vertical beam stiffener", "Tabelle 8.4(7), vertikale Steife am Träger"),
                "web-stiffener" => ("Table 8.4(7), principal stress at a stiffener ending in the web", "Tabelle 8.4(7), Hauptspannung an einer im Steg endenden Steife"),
                _ => ("Table 8.4(8), box-girder diaphragm or qualifying ring stiffener", "Tabelle 8.4(8), Querschott im Kastenträger oder zulässige Ringsteife"),
            };
            (reference, fatigue(if length <= 50.0 { "t84.6-8.l50" } else { "t84.6-8.l80" }))
        }
        "stud-base" => (("Table 8.4(9), base material under a welded stud", "Tabelle 8.4(9), Grundwerkstoff unter einem aufgeschweißten Bolzen"), fatigue("t84.9")),
        _ => return Err(Refusal::new("en1993.detail.select", &["weld84_detail"], "Select a construction detail of Table 8.4", "Ein Konstruktionsdetail aus Tabelle 8.4 wählen")),
    };
    let equivalent = q.non_negative("weld84_range")?;
    let frequent = q.non_negative("weld84_frequent")?;
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    nominal_direct_checks(q, equivalent, frequent, category, LocalizedCopy::new(reference.0, reference.1))
}
