//! 🛠️ Nominal fatigue categories for longitudinal welds under EN 1993-1-9 Table 8.2.

use super::{Inputs, Outcome, Row, attachment_fatigue::longitudinal_category, fatigue, nominal_direct_checks, written};
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy, Refusal};

fn start_stop(q: &Inputs<'_>) -> Result<&'static str, Refusal> {
    match q.t("weld82_stop")? {
        "none" => Ok("none"),
        "ordinary" => Ok("ordinary"),
        "qualified-repair" => Ok("qualified-repair"),
        _ => Err(Refusal::new("en1993.t82.stop", &["weld82_stop"], "Select whether the weld has start or stop positions", "Wählen, ob die Naht Ansatzstellen hat")),
    }
}

fn cope_category(q: &Inputs<'_>) -> Result<(f64, (&'static str, &'static str)), Refusal> {
    let height = q.positive("weld82_cope_height")?;
    let limit = fatigue("t82.9.cope");
    let limit_de = german_number(limit);
    if height == limit && q.t("weld82_cope_basis")? != "english" {
        return Err(Refusal::new("en1993.t82.cope-limit", &["weld82_cope_basis"], format!("The language versions of Table 8.2 differ for a cope hole of exactly {limit} mm: select the approved rule"), format!("Für einen Freischnitt von genau {limit_de} mm weichen die Sprachfassungen von Tabelle 8.2 ab: die bestätigte Regel wählen")));
    }
    if height <= limit {
        return Ok((fatigue("t82.9"), ("Table 8.2(9), flange longitudinal stress at the cope hole", "Tabelle 8.2(9), Längsspannung im Flansch am Freischnitt")));
    }
    let length = q.positive("weld82_attachment_length")?;
    if q.positive("weld82_attachment_thickness")? >= q.positive("weld82_attachment_height")? {
        return Err(Refusal::new("en1993.t82.cope-attachment", &["weld82_attachment_thickness", "weld82_attachment_height"], format!("For a cope hole over {limit} mm the attachment must be thinner than it is high (Table 8.4, detail 1)"), format!("Bei einem Freischnitt über {limit_de} mm muss der Anschluss dünner als hoch sein (Tabelle 8.4, Detail 1)")));
    }
    Ok((longitudinal_category(length), ("Table 8.2(9) referring to Table 8.4(1) for larger cope holes", "Tabelle 8.2(9) mit Verweis auf Tabelle 8.4(1) für größere Freischnitte")))
}

fn repaired_category(q: &Inputs<'_>) -> Result<f64, Refusal> {
    match q.t("weld82_repair")? {
        "repaired" => Ok(fatigue("t82.5-7")),
        "restored-125" => Ok(fatigue("t82.1-2")),
        "restored-112" => Ok(fatigue("t82.3")),
        "restored-100" => Ok(fatigue("t82.5-7")),
        _ => Err(Refusal::new("en1993.t82.repair", &["weld82_repair"], "Select the repaired weld, or the original category if grinding by a specialist and the inspection are documented", "Die reparierte Naht wählen, oder den ursprünglichen Kerbfall, wenn Schleifen durch eine Fachkraft und Prüfung belegt sind")),
    }
}

/// 🛠️ Verifies the longitudinal weld and records the separate cover-plate end check where required.
pub fn built_up_weld_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("weld82_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.t82.basis", &["weld82_basis"], "Confirm welding process, preparation, inspection and stress location for Table 8.2", "Schweißverfahren, Nahtvorbereitung, Prüfung und Spannungsstelle für Tabelle 8.2 bestätigen"));
    }
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    let detail = q.t("weld82_detail")?;
    let (category, reference) = match detail {
        "automatic-butt" | "automatic-fillet" => {
            if start_stop(q)? == "ordinary" {
                return Err(Refusal::new("en1993.t82.no-stops", &["weld82_stop", "weld82_detail"], "Table 8.2, details 1 and 2 exclude start or stop positions; for a weld with stops check detail 3", "Tabelle 8.2, Details 1 und 2 schließen Ansatzstellen aus; für eine Naht mit Ansatzstellen Detail 3 prüfen"));
            }
            (fatigue("t82.1-2"), if detail == "automatic-butt" { ("Table 8.2(1), double-sided mechanized butt weld", "Tabelle 8.2(1), beidseitige mechanisch geschweißte Stumpfnaht") } else { ("Table 8.2(2), mechanized fillet weld", "Tabelle 8.2(2), mechanisch geschweißte Kehlnaht") })
        }
        "two-sided-stops" => {
            if start_stop(q)? == "none" {
                return Err(Refusal::new("en1993.t82.stops", &["weld82_stop", "weld82_detail"], "Table 8.2, detail 3 is a weld with start or stop positions; without them select detail 1 or 2", "Tabelle 8.2, Detail 3 ist eine Naht mit Ansatzstellen; ohne Ansatzstellen Detail 1 oder 2 wählen"));
            }
            (fatigue("t82.3"), ("Table 8.2(3), two-sided mechanized weld with stops", "Tabelle 8.2(3), beidseitige mechanisch geschweißte Naht mit Ansatzstellen"))
        }
        "single-backed" => (fatigue(if start_stop(q)? == "none" { "t82.4" } else { "t82.4.stops" }), ("Table 8.2(4), one-sided weld with continuous backing", "Tabelle 8.2(4), einseitige Naht mit durchgehender Schweißbadsicherung")),
        "manual" => (fatigue("t82.5-7"), ("Table 8.2(5), manually made longitudinal weld", "Tabelle 8.2(5), von Hand geschweißte Längsnaht")),
        "single-sided" => (fatigue("t82.5-7"), ("Table 8.2(6), one-sided longitudinal butt weld with adequate fit", "Tabelle 8.2(6), einseitige Längsstumpfnaht mit ausreichender Passung")),
        "repair" => (repaired_category(q)?, ("Table 8.2(7), repaired weld", "Tabelle 8.2(7), ausgebesserte Naht")),
        "intermittent" => {
            let gap = q.positive("weld82_gap")?;
            let height = q.positive("weld82_web_height")?;
            let limit = fatigue("t82.8.gap");
            if gap / height > limit {
                let limit_de = german_number(limit);
                return Err(Refusal::new("en1993.t82.gap", &["weld82_gap", "weld82_web_height"], format!("Table 8.2, detail 8 requires g/h of at most {limit}: gap between the weld segments to web height"), format!("Tabelle 8.2, Detail 8 verlangt g/h von höchstens {limit_de}: Lücke zwischen den Nahtabschnitten zu Steghöhe")));
            }
            (fatigue("t82.8"), ("Table 8.2(8), flange longitudinal stress at an intermittent weld", "Tabelle 8.2(8), Längsspannung im Flansch an einer unterbrochenen Naht"))
        }
        "cope-hole" => cope_category(q)?,
        "longitudinal-butt" => {
            let key = match q.t("weld82_finish")? {
                "ground-ndt" => "t82.10.ground",
                "unground" => if start_stop(q)? == "none" { "t82.10.unground" } else { "t82.10.stops" },
                _ => return Err(Refusal::new("en1993.t82.finish", &["weld82_finish"], "Select how the longitudinal butt weld is finished and inspected", "Wählen, wie die Längsstumpfnaht nachbehandelt und geprüft ist")),
            };
            (fatigue(key), ("Table 8.2(10), longitudinal butt seam", "Tabelle 8.2(10), Längsstumpfnaht"))
        }
        "hollow-seam" => {
            let thickness = q.positive("weld82_wall")?;
            let key = if start_stop(q)? != "none" { "t82.11.stops" } else if thickness <= fatigue("t82.11.wall") { "t82.11.thin" } else { "t82.11.thick" };
            (fatigue(key), ("Table 8.2(11), mechanized hollow-section seam", "Tabelle 8.2(11), mechanisch geschweißte Längsnaht eines Hohlprofils"))
        }
        _ => return Err(Refusal::new("en1993.detail.select", &["weld82_detail"], "Select a construction detail of Table 8.2", "Ein Konstruktionsdetail aus Tabelle 8.2 wählen")),
    };
    let equivalent = q.non_negative("weld82_range")?;
    let frequent = q.non_negative("weld82_frequent")?;
    let mut rows = nominal_direct_checks(q, equivalent, frequent, category, LocalizedCopy::new(reference.0, reference.1))?;
    if detail == "automatic-fillet" {
        match q.t("weld82_ends")? {
            "none" => {}
            "assessed" => {
                let utilization = q.non_negative("weld82_ends_utilization")?;
                rows.push(Row::ratio("cover-end-fatigue", "Cover-plate-end fatigue", "Ermüdung am Gurtlamellenende", utilization,
                    written(|w| format!("{} = {} ≤ 1.", w.say("Governing utilisation of the separate check with Table 8.5(6) or (7)", "Maßgebende Ausnutzung des getrennten Nachweises nach Tabelle 8.5(6) oder (7)"), w.n(format_args!("{utilization:.4}"))))));
            }
            _ => return Err(Refusal::new("en1993.t82.ends", &["weld82_ends"], "Check the cover-plate ends separately with Table 8.5, detail 6 or 7, and enter the governing utilisation", "Die Gurtlamellenenden getrennt nach Tabelle 8.5, Detail 6 oder 7 nachweisen und die maßgebende Ausnutzung eingeben")),
        }
    }
    Ok(rows)
}
