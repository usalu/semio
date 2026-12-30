//! 🪡️ Nominal fatigue checks for transverse butt welds in Table 8.3 of EN 1993-1-9.

use super::{Inputs, Outcome, attachment_fatigue::edge_gusset_category, load_carrying_weld::toe_category, fatigue, nominal_direct_checks, written};
use crate::clauses::bridge_fatigue::size_effect;
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy, Refusal};

fn limit_taper(q: &Inputs<'_>, maximum: f64) -> Result<(), Refusal> {
    if q.non_negative("weld83_slope")? > maximum {
        let maximum_de = german_number(maximum);
        return Err(Refusal::new("en1993.t83.taper", &["weld83_slope"], format!("This detail of Table 8.3 requires a taper slope of at most {maximum}"), format!("Dieses Detail nach Tabelle 8.3 verlangt eine Neigung von höchstens {maximum_de}")));
    }
    Ok(())
}

fn limit_reinforcement(q: &Inputs<'_>, maximum: f64) -> Result<(), Refusal> {
    if q.non_negative("weld83_reinforcement")? > maximum * q.positive("weld83_weld_width")? {
        let limit = 100.0 * maximum;
        return Err(Refusal::new("en1993.t83.convexity", &["weld83_reinforcement", "weld83_weld_width"], format!("The weld convexity may be at most {limit:.0} % of the weld width for this detail"), format!("Die Nahtüberhöhung darf bei diesem Detail höchstens {limit:.0} % der Nahtbreite betragen")));
    }
    Ok(())
}

fn offset_factor(q: &Inputs<'_>, t1: f64) -> Result<f64, Refusal> {
    let t2 = q.positive("weld83_thicker")?;
    if t2 < t1 {
        return Err(Refusal::new("en1993.t83.thicker", &["weld83_thicker", "weld83_thickness"], "Table 8.3, detail 17: t₂ is the thicker plate and must not be less than t₁", "Tabelle 8.3, Detail 17: t₂ ist das dickere Blech und darf nicht kleiner als t₁ sein"));
    }
    let e = q.non_negative("weld83_offset")?;
    let offset = fatigue("t83.offset.factor") * (e / t1) / (1.0 + (t2 / t1).powf(fatigue("t83.offset.exponent")));
    Ok(size_effect(t1) / (1.0 + offset))
}

fn category_crossing(q: &Inputs<'_>, t: f64, radius: f64) -> Result<f64, Refusal> {
    let length = q.positive("weld83_length")?;
    match q.t("weld83_cross_reference")? {
        "table84" => Ok(edge_gusset_category(radius, length)),
        "table85" => toe_category(length, t, ["weld83_length", "weld83_thickness"]),
        _ => Err(Refusal::new("en1993.t83.reference", &["weld83_cross_reference"], "The language versions of Table 8.3 refer to different tables for detail 19: select the approved one", "Die Sprachfassungen von Tabelle 8.3 verweisen für Detail 19 auf verschiedene Tabellen: die bestätigte wählen")),
    }
}

fn continuous_flange(q: &Inputs<'_>) -> Outcome {
    let (category, reference) = match q.t("weld83_flange")? {
        "rounded" => (edge_gusset_category(q.positive("weld83_radius")?, q.positive("weld83_length")?), ("Table 8.4(4), continuous flange", "Tabelle 8.4(4), durchlaufender Flansch")),
        "as-welded" => (fatigue("t84.5"), ("Table 8.4(5), continuous flange", "Tabelle 8.4(5), durchlaufender Flansch")),
        _ => return Err(Refusal::new("en1993.t83.flange", &["weld83_flange"], "Select the transition of the continuous flange: as welded or rounded", "Den Übergang am durchlaufenden Flansch wählen: wie geschweißt oder ausgerundet")),
    };
    let range = q.non_negative("weld83_perpendicular_range")?;
    let frequent = q.non_negative("weld83_perpendicular_frequent")?;
    let mut rows = nominal_direct_checks(q, range, frequent, category, LocalizedCopy::new(reference.0, reference.1))?;
    rows[0].key = "flange-perpendicular-fatigue";
    rows[0].en = "Continuous flange transverse fatigue";
    rows[0].de = "Ermüdung im durchlaufenden Flansch quer zur Lastrichtung";
    rows[1].key = "flange-perpendicular-frequent";
    rows[1].en = "Frequent transverse range in continuous flange";
    rows[1].de = "Häufige Querspannungsschwingbreite im durchlaufenden Flansch";
    Ok(rows)
}

/// 🪡️ Verifies the weld and, for intersecting flanges, the continuous flange in the perpendicular direction.
pub fn transverse_butt_weld_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("weld83_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.t83.basis", &["weld83_basis"], "Confirm geometry, preparation, welding and inspection of the detail in Table 8.3", "Geometrie, Nahtvorbereitung, Schweißen und Prüfung des Details nach Tabelle 8.3 bestätigen"));
    }
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    let detail = q.t("weld83_detail")?;
    let t = q.positive("weld83_thickness")?;
    let k = size_effect(t);
    let (number, category, factor) = match detail {
        "ground-plate" => (1, fatigue("t83.1-4"), k),
        "ground-built-up" => (2, fatigue("t83.1-4"), k),
        "ground-rolled" => (3, fatigue("t83.1-4"), k),
        "ground-tapered" => {
            limit_taper(q, fatigue("t83.taper"))?;
            (4, fatigue("t83.1-4"), k)
        }
        "profile-plate" | "profile-rolled" | "profile-tapered" => {
            limit_reinforcement(q, fatigue("t83.reinforcement.profile"))?;
            let number = match detail {
                "profile-plate" => 5,
                "profile-rolled" => 6,
                _ => {
                    limit_taper(q, fatigue("t83.taper"))?;
                    7
                }
            };
            (number, fatigue("t83.5-8"), k)
        }
        "ground-cope" => (8, fatigue("t83.5-8"), k),
        "as-welded-built-up" | "as-welded-cope" | "as-welded-plate" => {
            let (number, limit) = match detail {
                "as-welded-built-up" => (9, "as-welded"),
                "as-welded-cope" => (10, "profile"),
                _ => (11, "as-welded"),
            };
            limit_reinforcement(q, fatigue(&format!("t83.reinforcement.{limit}")))?;
            (number, fatigue("t83.9-11"), k)
        }
        "unbacked-rolled" => (12, fatigue("t83.12"), 1.0),
        "single-sided" => (13, fatigue("t83.13"), 1.0),
        "single-sided-inspected" => (13, fatigue("t83.13.inspected"), k),
        "backed" | "backed-tapered" | "backed-lower-class" => {
            let (distance, limit) = (q.non_negative("weld83_end_distance")?, fatigue("t83.backing.distance"));
            let limit_de = german_number(limit);
            let fit = q.t("weld83_fit")?;
            if !matches!(fit, "good" | "uncertain") {
                return Err(Refusal::new("en1993.t83.fit", &["weld83_fit"], "Select whether a good fit of the backing strip is confirmed", "Wählen, ob eine gute Passung der Schweißbadsicherung bestätigt ist"));
            }
            if detail != "backed" {
                limit_taper(q, fatigue("t83.taper"))?;
            }
            if detail == "backed-lower-class" {
                if distance > limit && fit == "good" {
                    return Err(Refusal::new("en1993.t83.not-16", &["weld83_detail", "weld83_fit", "weld83_end_distance"], format!("With a good fit and backing welds ending more than {limit} mm from the plate edge select detail 14 or 15, not 16"), format!("Bei guter Passung und Nahtenden mehr als {limit_de} mm vom Blechrand Detail 14 oder 15 wählen, nicht 16")));
                }
                (16, fatigue("t83.16"), k)
            } else {
                if distance <= limit || fit != "good" {
                    return Err(Refusal::new("en1993.t83.use-16", &["weld83_detail", "weld83_fit", "weld83_end_distance"], format!("With an uncertain fit or backing welds ending within {limit} mm of the plate edge select detail 16"), format!("Bei unsicherer Passung oder Nahtenden höchstens {limit_de} mm vom Blechrand Detail 16 wählen")));
                }
                (if detail == "backed" { 14 } else { 15 }, fatigue("t83.14-15"), k)
            }
        }
        "unequal-section" => {
            limit_taper(q, fatigue("t83.taper.unequal"))?;
            (17, fatigue("t83.17"), offset_factor(q, t)?)
        }
        "intersecting" => (18, fatigue("t83.18"), 1.0),
        "intersecting-rounded" => {
            let radius = q.positive("weld83_radius")?;
            (19, category_crossing(q, t, radius)?, 1.0)
        }
        _ => return Err(Refusal::new("en1993.detail.select", &["weld83_detail"], "Select a construction detail of Table 8.3", "Ein Konstruktionsdetail aus Tabelle 8.3 wählen")),
    };
    let range = q.non_negative("weld83_range")?;
    let frequent = q.non_negative("weld83_frequent")?;
    let mut rows = nominal_direct_checks(q, range, frequent, category * factor, written(|w| format!("{} 8.3({number}), Δσ_C = {} MPa {} k_s = {}", w.say("Table", "Tabelle"), w.n(format_args!("{category:.2}")), w.say("and", "und"), w.n(format_args!("{factor:.5}")))))?;
    if number == 18 || number == 19 {
        rows.extend(continuous_flange(q)?);
    }
    Ok(rows)
}
