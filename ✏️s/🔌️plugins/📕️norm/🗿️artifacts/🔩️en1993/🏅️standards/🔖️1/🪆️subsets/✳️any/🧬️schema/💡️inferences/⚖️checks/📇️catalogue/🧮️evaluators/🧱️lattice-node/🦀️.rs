//! 🧱️ Nominal fatigue resistance of welded lattice node details from EN 1993-1-9 Table 8.7.

use super::{Inputs, LATTICE_NODE, Outcome, fatigue, lattice_factor, nominal_direct_checks, written};
use semio_s_plugin_norm_compliance::{german_number, Refusal};
use std::ops::Bound;

/// 🧱️ Verifies one chord or brace with its associated geometry. Table 8.7 requires separate member checks.
pub fn lattice_node_fatigue(q: &Inputs<'_>) -> Outcome {
    if q.t("node_geometry")? != "confirmed" {
        return Err(Refusal::new("en1993.t87.basis", &["node_geometry"], "Confirm the shape and the weld execution of the detail in Table 8.7", "Form und Schweißnahtausführung des Details nach Tabelle 8.7 bestätigen"));
    }
    let joint = q.t("node_joint")?;
    let member = q.t("node_member")?;
    if !matches!(member, "chord" | "diagonal") && !(member == "vertical" && matches!(joint, "gap-n" | "overlap-n")) {
        return Err(Refusal::new("en1993.t87.member", &["node_member", "node_joint"], "The selected joint has no such member; a vertical exists only in an N joint", "Der gewählte Knoten hat diesen Stab nicht; einen Pfosten gibt es nur im N-Knoten"));
    }
    let section = q.t("node_section")?;
    let gap = matches!(joint, "gap-k" | "gap-n");
    let detail = match (section, joint) {
        ("chs", "gap-k" | "gap-n") => 1,
        ("rhs", "gap-k" | "gap-n") => 2,
        ("chs" | "rhs", "overlap-k") => 3,
        ("chs" | "rhs", "overlap-n") => 4,
        ("chs" | "rhs", _) => return Err(Refusal::not_offered("node_joint", joint)),
        _ => return Err(Refusal::not_offered("node_section", section)),
    };
    let [class_low, class_high, ratio_high] = ["low", "high", "ratio"].map(|key| fatigue(&format!("t87.{detail}.{key}")));
    let above_zero = |limit: f64| (Bound::Excluded(0.0), Bound::Included(limit));
    let (max_width, min_width_ratio, wall) = (fatigue(&format!("t87.width.{section}")), fatigue(&format!("t87.beta-min.{section}")), fatigue("t87.wall"));
    let t0 = q.within("node_t0", above_zero(wall))?;
    let ti = q.within("node_ti", above_zero(wall))?;
    let ratio = t0 / ti;
    if ratio < 1.0 {
        return Err(Refusal::new("en1993.t87.wall-ratio", &["node_t0", "node_ti"], "The chord wall t₀ must be at least as thick as the brace wall tᵢ", "Die Gurtwand t₀ muss mindestens so dick wie die Strebenwand tᵢ sein"));
    }
    let width = q.within("node_chord_width", above_zero(max_width))?;
    let depth = if section == "rhs" { q.positive("node_chord_height")? } else { width };
    let limit = fatigue("t87.slenderness");
    if width / ti > limit {
        let limit_de = german_number(limit);
        return Err(Refusal::new("en1993.t87.slenderness", &["node_chord_width", "node_ti"], format!("The chord width may be at most {limit} times the brace wall tᵢ (Table 8.7)"), format!("Die Gurtbreite darf höchstens das {limit_de}-Fache der Strebenwand tᵢ betragen (Tabelle 8.7)")));
    }
    let brace = q.positive("node_brace_width")?;
    if !(min_width_ratio..=1.0).contains(&(brace / width)) {
        let least_de = german_number(min_width_ratio);
        return Err(Refusal::new("en1993.t87.width-ratio", &["node_brace_width", "node_chord_width"], format!("The ratio of brace width to chord width must be between {min_width_ratio} and 1 (Table 8.7)"), format!("Das Verhältnis von Strebenbreite zu Gurtbreite muss zwischen {least_de} und 1 liegen (Tabelle 8.7)")));
    }
    let angle = q.within("node_angle", fatigue("t87.angle-min")..=fatigue("t87.angle-max"))?;
    q.within("node_eip", -0.5 * depth..=0.25 * depth)?;
    let sideways = fatigue("t87.eccentricity-out") * width;
    q.within("node_eop", -sideways..=sideways)?;
    if gap {
        let g = q.n("node_gap")?;
        let width_difference = width - brace;
        if !g.is_finite() || g <= 0.0 || (section == "rhs" && (g < 2.0 * t0 || !(0.5 * width_difference..=1.1 * width_difference).contains(&g))) {
            return Err(Refusal::new("en1993.t87.gap", &["node_gap"], "The gap g must be greater than 0; for rectangular sections also at least 2 t₀ and between 0.5 and 1.1 times (b₀ − bᵢ)", "Der Spalt g muss größer als 0 sein; bei Rechteckprofilen auch mindestens 2 t₀ und zwischen dem 0,5- und 1,1-Fachen von (b₀ − bᵢ)"));
        }
    } else {
        let limit = fatigue("t87.overlap-min");
        if !(limit..=1.0).contains(&q.n("node_overlap")?) {
            let limit_de = german_number(limit);
            return Err(Refusal::new("en1993.t87.overlap", &["node_overlap"], format!("Enter an overlap ratio q/p from {limit} to 1"), format!("Ein Überlappungsverhältnis q/p von {limit_de} bis 1 eingeben")));
        }
    }
    let interpolation = ((ratio - 1.0) / (ratio_high - 1.0)).min(1.0);
    let category = class_low + (class_high - class_low) * interpolation;
    let basis = q.t("node_stress_basis")?;
    let (reference, factor) = match basis {
        "complete" => (written(|w| format!("{} 8.7({detail})", w.say("Table", "Tabelle"))), 1.0),
        "pinned" => {
            let (table, k1) = lattice_factor(&LATTICE_NODE, section, joint, member, [q.n("node_beta")?, q.n("node_gamma")?, ti / t0, angle])?;
            (written(|w| format!("{0} 8.7({detail}), {0} {table}: k₁ = {1}", w.say("Table", "Tabelle"), w.n(format_args!("{k1:.2}")))), k1)
        }
        _ => return Err(Refusal::new("en1993.t87.stress", &["node_stress_basis"], "Select how the stress was calculated: complete model or pinned model", "Wählen, wie die Spannung berechnet wurde: vollständiges Modell oder Gelenkmodell")),
    };
    let member_de = match member {
        "chord" => "Gurt",
        "vertical" => "Pfosten",
        _ => "Diagonale",
    };
    let equivalent = q.non_negative("node_equiv_range")?;
    let frequent = q.non_negative("node_frequent_range")?;
    for key in ["fy", "gamma_ff", "gamma_mf"] {
        q.positive(key)?;
    }
    nominal_direct_checks(q, equivalent * factor, frequent, category, written(|w| format!("{}, {}, t₀/tᵢ = {}, Δσ_C = {} MPa, m = 5", w.of(&reference), w.say(member, member_de), w.n(format_args!("{ratio:.3}")), w.n(format_args!("{category:.2}")))))
}
