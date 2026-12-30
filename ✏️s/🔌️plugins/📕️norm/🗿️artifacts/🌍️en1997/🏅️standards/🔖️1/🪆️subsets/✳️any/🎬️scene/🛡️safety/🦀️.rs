//! 🛡️ Live factor of safety: one label on every geotechnical entity with a check, FoS = 1 / governing utilisation of its [`RESISTANCES`], toned by its status; an entity without a resistance, or with another check that fails, shows the utilisation that governs it. The label is part of the entity's fragment, so every edit that moves the governing check re-projects it.

use super::kit::*;
use super::scene::*;
use super::Ctx;

const CEILING: f64 = 10.0;

/// 🛡️ The check families that compare an action with a resistance; only they give a factor of safety. An investigation depth, a soil correlation, a settlement or the regime of the earth pressure gives a utilisation.
pub const RESISTANCES: &[&str] = &["en1997.6.5.bearing.", "en1997.6.5.3.sliding.", "en1997.7.6.2.compression.", "en1997.7.6.3.tension.", "en1997.pile-06.", "en1997.pile-07.buckling.", "en1997.pile-08.", "en1997.9.sliding.", "en1997.9.overturning.", "en1998.5.7.3", "en1997.rw-07.", "en1997.rw-09.", "en1997.rw-12.", "en1997.hyd-", "en1997.10.", "en1997.11.", "en1997.anc-"];

/// 🛡️ Factor of safety of a utilisation ratio: its reciprocal, unbounded above where nothing is utilised.
pub fn factor_of_safety(ratio: f64) -> f64 {
    if ratio > 1e-9 { 1.0 / ratio } else { f64::INFINITY }
}

fn rows(d: &super::model::En1997Snapshot) -> Vec<(&'static str, &str, f64)> {
    let mut rows: Vec<(&'static str, &str, f64)> = Vec::new();
    rows.extend(d.footings.iter().map(|e| ("footings", e.id.as_str(), 1.2)));
    rows.extend(d.piles.iter().map(|e| ("piles", e.id.as_str(), 1.4)));
    rows.extend(d.retaining_walls.iter().map(|e| ("retainingWalls", e.id.as_str(), super::mechanics::crest(e) + 0.9)));
    rows.extend(d.slopes.iter().map(|e| ("slopes", e.id.as_str(), e.height + 0.9)));
    rows.extend(d.uplift_cases.iter().map(|e| ("upliftCases", e.id.as_str(), 1.0)));
    rows.extend(d.embedded_walls.iter().map(|e| ("embeddedWalls", e.id.as_str(), e.retained_height + 0.9)));
    rows.extend(d.anchors.iter().map(|e| ("anchors", e.id.as_str(), 1.0)));
    rows.extend(d.pile_groups.iter().map(|e| ("pileGroups", e.id.as_str(), 1.4)));
    rows.extend(d.lab_tests.iter().map(|e| ("labTests", e.id.as_str(), 1.2)));
    rows.extend(d.layer_waters.iter().map(|e| ("layerWaters", e.id.as_str(), 0.8)));
    rows
}

pub fn project(ctx: &Ctx, out: &mut Out) {
    let (layout, d, report) = (ctx.layout, ctx.input.document, ctx.input.report);
    for (collection, id, height) in rows(d) {
        if !out.own(collection, id) {
            continue;
        }
        let governing = ctx.binding(id, &[]);
        let failing = governing.as_ref().is_some_and(|b| b.status == CheckStatus::Fail);
        let resisted = ctx.binding(id, RESISTANCES).filter(|b| b.ratio.is_some() && (b.status == CheckStatus::Fail || !failing));
        let safety = resisted.is_some();
        let bound = resisted.or(governing);
        let Some(ratio) = bound.as_ref().and_then(|b| b.ratio) else { continue };
        let fos = factor_of_safety(ratio);
        let (en, de) = if !safety { (format!("Utilisation {ratio:.2}"), format!("Ausnutzung {}", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")))) } else if fos > CEILING { (format!("FoS > {CEILING:.0}"), format!("Sicherheit > {CEILING:.0}")) } else { (format!("FoS {fos:.2} (utilisation {ratio:.2})"), format!("Sicherheit {} (Ausnutzung {})", semio_s_plugin_norm_compliance::german_number(format_args!("{fos:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")))) };
        let anchor = layout.pose(id).at(0.0, 0.0, height);
        out.annotate(Annotation::Label { id: format!("{id}:fos"), anchor: anchor.clone(), text: LocalizedCopy::new(en, de), tone: tone_of(&bound) }, &anchor);
    }
}
