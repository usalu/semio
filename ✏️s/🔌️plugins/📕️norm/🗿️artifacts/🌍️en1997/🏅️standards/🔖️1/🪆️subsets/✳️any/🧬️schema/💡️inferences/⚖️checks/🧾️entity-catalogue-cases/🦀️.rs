//! 🧾️ Catalogue reference verifications of the snapshot entities: the retaining wall (RW-01, RW-02, RW-04, RW-05, RW-06, RW-10), the slope (SLOPE-01, SLOPE-02, SLOPE-03, SLOPE-04), the uplift case (UPL-01), the footing sliding (GEO-F04) and DIN 4017 bearing resistance (GEO-F03), the passive resistance of an embedded wall (RW-03), the resistance-settlement of a pile (PILE-09) and the groundwater drawdown at an embedded wall (DEW-03). Each is one catalogue case of the entity; limit comparisons are reported as information (the governing project check of the entity decides compliance), and every result is retargeted to the entity row.

use super::*;
use crate::catalogue::{earth_pressure as ep, evaluate_standalone, outcomes_to_results, slopes::{Circle, WaterTable}, Case, Mode, Outcome, StandIn, R, SERIES_LENGTH};
use crate::stand_ins::{self, base_friction, crest_load, lengthwise_loads, level_ground, standing_on, weight_arm};
use crate::catalogue::water_unit_weight;
use crate::geo_entities::{case, retarget};
use semio_s_artifact_norm_en1997_model::{EmbeddedWall, LabTest, LayerWater, Pile, RetainingWall, Slope, UpliftCase};

/// 📖️ Turns limit comparisons into their utilisation number so a reference method informs without judging.
fn informative(outcomes: R) -> R {
    outcomes.map(|list| list.into_iter().map(|o| if o.mode == Mode::Limit { Outcome::number(&o.key, &o.en, &o.de, o.utilization()) } else { o }).collect())
}

/// 🪨️ Cohesion left out of an earth pressure.
fn no_cohesion() -> StandIn {
    stand_ins::shown(("cohesion of the backfill", "Kohäsion der Hinterfüllung"), ("0", "0"), ("cautious, it would relieve the wall", "vorsichtig, sie würde die Wand entlasten"))
}

fn reference(report: &mut CheckReport, entry: &str, input: &Case, collection: &str, id: &str, label: &LocalizedCopy, values: &[StandIn]) {
    report.extend(retarget(outcomes_to_results(entry, input, standing_on(informative(evaluate_standalone(entry, input)), values)), collection, id, &label.en, &label.de));
}

/// ⚖️ Judges the limits of an entry no other check of the document covers.
fn verdict(report: &mut CheckReport, entry: &str, input: &Case, collection: &str, id: &str, label: &LocalizedCopy, values: &[StandIn]) {
    report.extend(retarget(outcomes_to_results(entry, input, standing_on(evaluate_standalone(entry, input), values)), collection, id, &label.en, &label.de));
}

/// 🗄️ Earth-pressure, surcharge, traffic and gravity-wall reference verifications of one retaining wall from its backfill, geometry and loads.
pub fn check_wall_catalogue(doc: &En1997Snapshot, wall: &RetainingWall, report: &mut CheckReport) {
    let label = loc(&format!("Wall {}", wall.id), &format!("Wand {}", wall.id));
    let (phi, h, gamma) = (wall.backfill_phi_deg.clamp(0.0, 50.0), crate::lateral_and_seismic::thrust_height(wall, wall.base_width), wall.backfill_gamma);
    let (alpha, beta) = (wall.back_batter_deg.unwrap_or(0.0), wall.backfill_slope_deg.unwrap_or(0.0));
    let ground = level_ground(wall);
    let delta = wall.wall_friction_deg.clamp(0.0, phi);
    let base = case(doc, &wall.id).with_n("gamma", gamma).with_n("h", h).with_n("phi_deg", phi);
    reference(report, "RW-01", &base.clone().with_n("delta_deg", delta).with_n("alpha_deg", alpha).with_n("beta_deg", beta).with_n("q", wall.surcharge), "retainingWalls", &wall.id, &label, &ground);
    reference(report, "RW-02", &base.clone().with_n("beta_deg", beta).with_n("c", 0.0).with_n("z", h), "retainingWalls", &wall.id, &label, &[ground.clone(), vec![no_cohesion()]].concat());
    let mut at_rest = ground.clone();
    if wall.ocr < 1.0 {
        at_rest.push(stand_ins::missing_entry(id_path("retainingWalls", &wall.id, "ocr"), ("overconsolidation ratio OCR, at least 1", "Überkonsolidierungsgrad OCR, mindestens 1"), ("1.0, normally consolidated ground", "1,0, normalkonsolidiertem Boden"), ("the most favourable value", "der günstigste Wert")));
    }
    reference(report, "RW-04", &base.clone().with_n("ocr", wall.ocr.max(1.0)).with_n("beta_deg", beta).with_n("q", wall.surcharge), "retainingWalls", &wall.id, &label, &at_rest);
    let ka = ep::ka_coulomb(phi, delta, alpha, beta);
    let mut submerged = ground.clone();
    if doc.groundwater_level < h && wall.backfill_saturated_gamma.is_none() {
        let gamma_sat = (gamma + 2000.0) / 1000.0;
        submerged.push(stand_ins::missing_entry(format!("retainingWalls[id={}]", wall.id), ("saturated unit weight of the backfill", "Wichte der gesättigten Hinterfüllung"), (&format!("{gamma_sat:.1} kN/m³, the entered unit weight plus 2 kN/m³"), &format!("{} kN/m³, der eingegebenen Wichte plus 2 kN/m³", semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_sat:.1}")))), ("own assumption without a source", "eigene Annahme ohne Quelle")));
    }
    let water = case(doc, &wall.id).with_n("h", h).with_n("ka", ka).with_n("gamma", gamma).with_s("water_table", "level").with_n("gamma_sat", wall.backfill_saturated_gamma.unwrap_or(gamma + 2000.0)).with_n("z_w", doc.groundwater_level.clamp(0.0, h.max(0.0))).with_n("q", wall.surcharge);
    reference(report, "RW-05", &water, "retainingWalls", &wall.id, &label, &submerged);
    let traffic = case(doc, &wall.id).with_n("q_total", wall.surcharge * wall.base_width).with_n("b", wall.base_width).with_n("z", h).with_n("ka", ka);
    let (cos_d, sin_d) = ((delta + alpha).to_radians().cos(), (delta + alpha).to_radians().sin());
    let (e_soil, e_surcharge) = (0.5 * ka * gamma * h * h, ka * wall.surcharge * h);
    let eah_g = e_soil * cos_d + wall.horizontal_permanent;
    let arm_g = if eah_g > 1e-9 { (e_soil * cos_d * h / 3.0 + wall.horizontal_permanent * wall.height / 2.0) / eah_g } else { h / 3.0 };
    let weight = crate::lateral_and_seismic::wall_weight(wall);
    let gravity = case(doc, &wall.id)
        .with_n("b", wall.base_width)
        .with_n("w", weight)
        .with_n("x_w", wall.weight_arm.unwrap_or(0.5 * wall.base_width))
        .with_n("eah_g", eah_g)
        .with_n("arm_g", arm_g)
        .with_n("eah_q", e_surcharge * cos_d)
        .with_n("arm_q", 0.5 * h)
        .with_n("eav", e_soil * sin_d)
        .with_n("x_v", wall.base_width)
        .with_n("phi_base_deg", wall.base_friction_deg.unwrap_or(phi));
    reference(report, "RW-06", &gravity, "retainingWalls", &wall.id, &label, &[ground.clone(), base_friction(wall), weight_arm(wall)].concat());
    let owner = missing_inputs::Owner { collection: "retainingWalls", id: &wall.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    if wall.surcharge == 0.0 {
        report.push(owner.none(owner.catalogued("RW-10", "q_z"), "No surcharge on the backfill.", "Keine Auflast auf der Hinterfüllung."));
    } else {
        reference(report, "RW-10", &traffic, "retainingWalls", &wall.id, &label, &ground);
    }
    let tension = owner.catalogued("RW-09", "t_max");
    let needs = [
        owner.need("reinforcementSpacing", "reinforcement spacing S_v", "Bewehrungsabstand S_v", wall.reinforcement_spacing > 0.0),
        owner.need("reinforcementFriction", "reinforcement friction F*", "Reibungsbeiwert F* der Bewehrung", wall.reinforcement_friction > 0.0),
        owner.need("reinforcementWidth", "reinforcement width b (1 m for sheets)", "Bewehrungsbreite b (1 m bei Bahnen)", wall.reinforcement_width > 0.0),
    ];
    if [wall.reinforcement_spacing, wall.reinforcement_friction, wall.reinforcement_width].iter().all(|value| *value == 0.0) {
        report.push(owner.none(tension, "No soil reinforcement: no internal stability to verify.", "Keine Bodenbewehrung: keine innere Standsicherheit nachzuweisen."));
    } else if let Some(open) = owner.missing(tension, CheckStatus::UnverifiedBasis, &needs) {
        report.push(open);
    } else {
        let reinforced = case(doc, &wall.id)
            .with_n("k", ka)
            .with_n("sigma_v", gamma * h + wall.surcharge)
            .with_n("s_v", wall.reinforcement_spacing)
            .with_n("f_star", wall.reinforcement_friction)
            .with_n("b", wall.reinforcement_width);
        reference(report, "RW-09", &reinforced, "retainingWalls", &wall.id, &label, &ground);
    }
}

type GoverningKey = (AnnexChoice, String, Vec<u64>);

/// 🌀️ The water table and the circle (centre abscissa from the crest, centre elevation above the toe, radius) that govern the overall stability of a slope.
pub type Governing = (WaterTable, Option<[f64; 3]>);

static GOVERNING: std::sync::Mutex<Vec<(GoverningKey, Governing)>> = std::sync::Mutex::new(Vec::new());

const GOVERNING_ROWS: usize = 64;

/// 💧 The water table that governs the overall stability check of the drawn circle of a slope, the entered one or else the worst of the search ([`part_1::SLOPE_WATER_TABLES`]), so that the scene draws the checked model. The search is a pure function of the slope, the ground and the groundwater depth; its last answers are kept.
pub fn governing_water(doc: &En1997Snapshot, slope: &Slope) -> WaterTable {
    governing_slip(doc, slope).0
}

/// 🌀️ The circle that governs the overall stability check of a slope, the entered one or else the worst of the search, so that the scene and the catalogue methods show the checked circle; `None` when no circle has a factor.
pub fn governing_circle(doc: &En1997Snapshot, slope: &Slope) -> Option<[f64; 3]> {
    governing_slip(doc, slope).1
}

fn governing_key(doc: &En1997Snapshot, slope: &Slope) -> GoverningKey {
    let ground = doc.layers.iter().flat_map(|l| [l.depth_top, l.depth_bottom, l.gamma, l.gamma_prime, l.phi_prime_deg, l.cohesion_effective]);
    let layer_known = f64::from(u8::from(doc.layers.iter().any(|l| l.id == slope.governing_layer_id)));
    let numbers = [layer_known, slope.height, slope.angle_deg, slope.length, slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius, slope.crest_load.unwrap_or(0.0), doc.groundwater_level].into_iter().chain(ground).map(f64::to_bits).collect();
    (doc.annex, slope.governing_layer_id.clone(), numbers)
}

/// 🌀️ Keeps the slip a check has found for the scene and every other reader, the oldest of [`GOVERNING_ROWS`] leaves; a search without a circle, which may be a cancelled one, is not kept.
pub fn keep_governing(doc: &En1997Snapshot, slope: &Slope, found: Governing) {
    if found.1.is_some() {
        keep(governing_key(doc, slope), found);
    }
}

fn keep(key: GoverningKey, found: Governing) {
    let mut kept = GOVERNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if kept.iter().any(|(known, _)| *known == key) {
        return;
    }
    if kept.len() >= GOVERNING_ROWS {
        kept.remove(0);
    }
    kept.push((key, found));
}

fn governing_slip(doc: &En1997Snapshot, slope: &Slope) -> Governing {
    let key = governing_key(doc, slope);
    let known = GOVERNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().find(|(known, _)| *known == key).map(|(_, found)| *found);
    if let Some(found) = known {
        return found;
    }
    let geo3 = DesignApproach::Geo3.annex_params(doc.annex);
    let crest = part_1::design_crest_load(slope, &geo3);
    let found = if slope.circle_radius > 1e-6 {
        part_1::bishop_circle(&doc.layers, &slope.governing_layer_id, slope.height, slope.angle_deg, slope.length, crest, doc.groundwater_level, geo3.gamma_phi, geo3.gamma_c, slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius)
    } else {
        part_1::bishop_search(&doc.layers, &slope.governing_layer_id, slope.height, slope.angle_deg, slope.length, crest, doc.groundwater_level, geo3.gamma_phi, geo3.gamma_c, &mut |_| true)
    }
    .map_or((part_1::SLOPE_WATER_TABLES[0], None), |stability| (stability.water, stability.circle));
    keep(key, found);
    found
}

/// ⛰️ The slip circle of a slope for the catalogue methods: the user circle or the `searched` one that governs the overall stability check; only without one the critical Bishop circle of the governing layer as homogeneous ground with the given design strength.
pub fn slope_circle(doc: &En1997Snapshot, slope: &Slope, gwl: f64, (water, searched): Governing, tan_phi: f64, c: f64) -> Option<Circle> {
    use crate::catalogue::slopes::critical_circle;
    let layer = doc.layers.iter().find(|l| l.id == slope.governing_layer_id)?;
    let proto = Circle { h: slope.height, beta_deg: slope.angle_deg, xc: 0.0, yc: 0.0, r: 1.0, gamma: layer.gamma, gamma_sat: layer.gamma_prime + 9_810.0, gwl_level: slope.height - gwl, water, ru: 0.0, q: 0.0 };
    let circle = if slope.circle_radius > 1e-6 { Circle { xc: slope.circle_centre_x, yc: slope.circle_centre_z, r: slope.circle_radius, ..proto } } else if let Some([xc, yc, r]) = searched { Circle { xc, yc, r, ..proto } } else { critical_circle(&proto, tan_phi, c, 60)?.0 };
    Some(circle)
}

/// ⛰️ Bishop, Janbu, infinite-slope and plane-wedge reference verifications of one slope with the GEO-3 factors of the project check.
pub fn check_slope_catalogue(doc: &En1997Snapshot, slope: &Slope, annex: AnnexChoice, gwl: f64, governing: Governing, report: &mut CheckReport) {
    let label = loc(&format!("Slope {}", slope.id), &format!("Böschung {}", slope.id));
    let geo3 = DesignApproach::Geo3.annex_params(annex);
    let Some(layer) = doc.layers.iter().find(|l| l.id == slope.governing_layer_id) else { return };
    let (tan_phi, c) = (layer.phi_prime_deg.to_radians().tan() / geo3.gamma_phi, layer.cohesion_effective / geo3.gamma_c);
    let strength = |c0: Case| c0.with_s("approach", "geo3").with_n("phi_k_deg", layer.phi_prime_deg).with_n("c_k", layer.cohesion_effective);
    let loaded = slope.crest_load.is_some_and(|load| load > 0.0);
    let mut spread = crest_load(slope);
    if loaded {
        spread.push(stand_ins::method_gap(("the method spreads the crest load over the whole slope, also where it holds the slope back; the circles of the overall stability load the crest only", "das Verfahren die Auflast der Krone über die ganze Böschung verteilt, auch wo sie hält; die Gleitkreise der Gesamtstandsicherheit belasten nur die Krone")));
    }
    if let Some(circle) = slope_circle(doc, slope, gwl, governing, tan_phi, c) {
        let method = strength(case(doc, &slope.id))
            .with_n("h", circle.h)
            .with_n("beta_deg", circle.beta_deg)
            .with_n("xc", circle.xc)
            .with_n("yc", circle.yc)
            .with_n("r", circle.r)
            .with_n("gamma", circle.gamma)
            .with_n("gamma_sat", circle.gamma_sat)
            .with_n("gwl_level", circle.gwl_level)
            .with_s("water_table", circle.water.key())
            .with_n("ru", 0.0)
            .with_n("q", slope.crest_load.unwrap_or(0.0))
            .with_n("slices", 60.0);
        reference(report, "SLOPE-01", &method, "slopes", &slope.id, &label, &spread);
        reference(report, "SLOPE-02", &method, "slopes", &slope.id, &label, &spread);
    }
    let in_water = gwl < slope.height;
    let without_load = || if loaded { vec![stand_ins::method_gap(("the method has no load on the crest, but the document states one", "das Verfahren keine Auflast auf der Krone kennt, das Dokument aber eine angibt"))] } else { crest_load(slope) };
    let (mut seeped, mut wedge_values) = (without_load(), without_load());
    if in_water {
        seeped.push(stand_ins::shown(("thickness of the seeping ground", "Dicke des durchströmten Bodens"), ("seepage parallel to the slope over the whole depth and no cohesion", "Strömung parallel zur Böschung über die ganze Tiefe und ohne Kohäsion"), (&format!("cautious, the groundwater stands {gwl:.2} m below the ground"), &format!("vorsichtig, das Grundwasser steht {} m unter Gelände", semio_s_plugin_norm_compliance::german_number(format_args!("{gwl:.2}"))))));
        wedge_values.push(stand_ins::method_gap(("the plane wedge has no groundwater, but the document states a level inside the slope", "der ebene Gleitkeil kein Grundwasser kennt, das Dokument aber einen Wasserstand innerhalb der Böschung angibt")));
    }
    let infinite = strength(case(doc, &slope.id)).with_n("beta_deg", slope.angle_deg).with_n("gamma", layer.gamma).with_n("z", slope.height).with_n("gamma_sat", layer.gamma_prime + water_unit_weight(doc.annex)).with_n("seepage", if in_water { 1.0 } else { 0.0 });
    let owner = missing_inputs::Owner { collection: "slopes", id: &slope.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    let strength_given = layer.phi_prime_deg > 0.0 || layer.cohesion_effective > 0.0;
    let strength_need = missing_inputs::Need { path: id_path("layers", &layer.id, "phiPrimeDeg"), en: "strength of the soil layer, friction angle φ′ or cohesion c′", de: "Festigkeit der Bodenschicht, Reibungswinkel φ′ oder Kohäsion c′", given: strength_given };
    if let Some(open) = owner.missing(owner.catalogued("SLOPE-03", "infinite_slope"), CheckStatus::UnverifiedBasis, &[strength_need]) {
        report.push(open);
    } else if layer.phi_prime_deg == 0.0 {
        report.push(owner.none(owner.catalogued("SLOPE-03", "infinite_slope"), "Ground without friction: the infinite slope of a frictional soil does not occur; the slip circles verify the slope.", "Baugrund ohne Reibung: Der unendlich lange Hang eines Reibungsbodens tritt nicht auf; die Gleitkreise weisen die Böschung nach."));
    } else {
        reference(report, "SLOPE-03", &infinite, "slopes", &slope.id, &label, &seeped);
    }
    let wedge = strength(case(doc, &slope.id)).with_n("h", slope.height).with_n("beta_deg", slope.angle_deg).with_n("gamma", layer.gamma);
    reference(report, "SLOPE-04", &wedge, "slopes", &slope.id, &label, &wedge_values);
}

/// ⬆️ Uplift equilibrium of one uplift case as the catalogue entry UPL-01.
pub fn check_uplift_catalogue(doc: &En1997Snapshot, uplift: &UpliftCase, report: &mut CheckReport) {
    let label = loc(&format!("Uplift {}", uplift.id), &format!("Aufschwimmen {}", uplift.id));
    let c = case(doc, &uplift.id).with_n("g_dst", uplift.permanent_destabilizing).with_n("q_dst", uplift_variable(uplift, doc.annex)).with_n("g_stb", uplift.permanent_stabilizing).with_n("head", 0.0).with_n("r_d", 0.0);
    let water = stand_ins::shown(("water pressure head under the structure", "Wasserdruckhöhe unter dem Bauwerk"), ("0, the uplift force is taken as entered", "0, die Auftriebskraft gilt wie eingegeben"), ("the entered destabilising force has to contain it", "die eingegebene destabilisierende Kraft muss sie enthalten"));
    let anchorage = stand_ins::shown(("resistance of anchors or friction against uplift", "Widerstand von Ankern oder Reibung gegen Auftrieb"), ("0", "0"), ("cautious, it is left out", "vorsichtig, er bleibt außer Ansatz"));
    reference(report, "UPL-01", &c, "upliftCases", &uplift.id, &label, &[water, anchorage]);
}

/// 🏛️ Base sliding of one footing load case as the catalogue entry GEO-F04 (the supplied interface angle or soil-friction estimate, or the undrained shear strength over the base area; the passive share is left out).
pub fn footing_sliding_catalogue(doc: &En1997Snapshot, footing: &SpreadFoundation, lc: &FoundationLoadCase, h_q: f64, situation: &str, phi_deg: f64, undrained: Option<f64>, report: &mut CheckReport) {
    let label = loc(&format!("Footing {}", footing.id), &format!("Fundament {}", footing.id));
    if lc.horizontal_permanent == 0.0 && h_q == 0.0 && lc.horizontal_permanent_lengthwise.unwrap_or(0.0) == 0.0 && lc.variable_actions.iter().all(|action| action.horizontal_lengthwise.unwrap_or(0.0) == 0.0) {
        let owner = missing_inputs::Owner { collection: "footings", id: &footing.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
        report.push(owner.none(owner.catalogued("GEO-F04", "sliding"), "No horizontal action: no sliding to verify.", "Keine Horizontalkraft: kein Gleiten nachzuweisen."));
        return;
    }
    let along = lc.horizontal_permanent_lengthwise.unwrap_or(0.0);
    let q_along = [1.0, -1.0].map(|direction| combined_variable(&variable_shares(lc, doc.annex), |share| direction * share.horizontal_l)).into_iter().fold(0.0, f64::max);
    let mut c = case(doc, &footing.id).with_s("situation", situation).with_n("h_g", if along == 0.0 { lc.horizontal_permanent } else { lc.horizontal_permanent.hypot(along) }).with_n("h_q", if q_along == 0.0 { h_q } else { h_q.hypot(q_along) }).with_n("v_k", lc.vertical_permanent).with_n("delta_deg", phi_deg).with_n("e_p_k", 0.0);
    if let Some(cu) = undrained {
        c = c.with_n("cu_k", cu).with_n("a_eff", footing.width * footing.length);
    }
    let mut values = vec![stand_ins::shown(("passive earth force in front of the footing", "Erdwiderstand vor dem Fundament"), ("0", "0"), ("cautious, it is left out", "vorsichtig, er bleibt außer Ansatz"))];
    if undrained.is_none() && footing.base_interface_friction_deg.is_none() {
        values.push(stand_ins::missing_entry(format!("footings[id={}]", footing.id), ("friction angle of the base interface", "Reibungswinkel der Sohlfuge"), (&format!("{phi_deg:.1}°, the friction angle of the soil"), &format!("{}°, dem Reibungswinkel des Bodens", semio_s_plugin_norm_compliance::german_number(format_args!("{phi_deg:.1}")))), ("the most favourable value, own assumption without a source", "der günstigste Wert, eigene Annahme ohne Quelle")));
    }
    values.extend(lengthwise_loads(&footing.id, lc));
    reference(report, "GEO-F04", &c, "footings", &footing.id, &label, &values);
}

/// 💧 Consolidation settlement of the entered ground from the groundwater drawdown of the excavation at an embedded wall as the catalogue entry DEW-03: the stress increase grows from 0 at the groundwater to its full value at the lowered level and stays below it, so every layer counts with the thickness that carries the full increase, and the layers join to one with the same settlement.
pub fn drawdown_catalogue(doc: &En1997Snapshot, wall: &EmbeddedWall, head: f64, report: &mut CheckReport) {
    let label = loc(&format!("Embedded wall {}", wall.id), &format!("Eingebettete Wand {}", wall.id));
    let level = doc.groundwater_level;
    let share = |depth: f64| ((depth - level) / head).clamp(0.0, 1.0);
    let (thickness, compliance) = doc.layers.iter().filter(|layer| layer.depth_bottom > layer.depth_top).fold((0.0, 0.0), |(thickness, compliance), layer| {
        let within = |depth: f64| depth.max(layer.depth_top).min(layer.depth_bottom);
        let (from, lowered) = (within(level), within(level + head));
        let full = 0.5 * (share(from) + share(lowered)) * (lowered - from) + (layer.depth_bottom - lowered);
        (thickness + full, compliance + if full > 0.0 { full / layer.oedometric_modulus.max(0.0) } else { 0.0 })
    });
    let c = case(doc, &wall.id).with_n("delta_h", head).with_n("h", thickness).with_n("e_oed", if compliance > 0.0 { thickness / compliance } else { 0.0 });
    reference(report, "DEW-03", &c, "embeddedWalls", &wall.id, &label, &[]);
}

/// 🏛️ DIN 4017 bearing resistance of one footing load case as the catalogue entry GEO-F03 with the governing design actions of the project check (drained strength, horizontal load and moment along the width).
pub fn footing_din4017_catalogue(doc: &En1997Snapshot, footing: &SpreadFoundation, lc: &FoundationLoadCase, situation: &str, actions: &FootingActions, layer: &SoilLayer, gamma_below: f64, report: &mut CheckReport) {
    let label = loc(&format!("Footing {}", footing.id), &format!("Fundament {}", footing.id));
    let c = case(doc, &format!("{}.{}", footing.id, lc.id))
        .with_s("situation", situation)
        .with_n("b", footing.width)
        .with_n("l", footing.length)
        .with_n("d", footing.embedment)
        .with_n("v_d", actions.v)
        .with_n("hb_d", actions.h)
        .with_n("hl_d", actions.hl)
        .with_n("mb_d", actions.m)
        .with_n("ml_d", actions.ml)
        .with_n("phi_k_deg", layer.phi_prime_deg)
        .with_n("c_k", layer.cohesion_effective)
        .with_n("gamma1", gamma_below)
        .with_n("gamma2", crate::station_fields::mean_unit_weight_above(&doc.layers, doc.groundwater_level, footing.embedment));
    reference(report, "GEO-F03", &c, "footings", &footing.id, &label, &lengthwise_loads(&footing.id, lc));
}

/// 🧱️ Passive earth pressure of the embedment of one embedded wall on the curved failure surface as the catalogue entry RW-03.
pub fn embedded_passive_catalogue(doc: &En1997Snapshot, wall: &EmbeddedWall, report: &mut CheckReport) {
    let label = loc(&format!("Embedded wall {}", wall.id), &format!("Eingebettete Wand {}", wall.id));
    let c = case(doc, &wall.id).with_n("gamma", wall.backfill_gamma).with_n("t", wall.embedment).with_n("phi_deg", wall.phi_deg).with_n("delta_deg", wall.delta_passive_deg).with_n("c", 0.0).with_n("q", 0.0).with_n("mobilisation", wall.passive_mobilisation.unwrap_or(1.0));
    let mut values = vec![no_cohesion()];
    if wall.passive_mobilisation.is_none() {
        values.push(stand_ins::missing_entry(format!("embeddedWalls[id={}]", wall.id), ("share of the passive pressure that is mobilised", "Anteil des mobilisierten Erdwiderstands"), ("1.0, the full passive pressure", "1,0, dem vollen Erdwiderstand"), ("favourable, it needs a large movement of the wall", "günstig, er setzt eine große Wandbewegung voraus")));
    }
    values.push(stand_ins::shown(("surcharge in front of the wall", "Auflast vor der Wand"), ("0", "0"), ("cautious, it would raise the resistance", "vorsichtig, sie würde den Widerstand erhöhen")));
    reference(report, "RW-03", &c, "embeddedWalls", &wall.id, &label, &values);
}

/// 🪵️ Resistance-settlement of one pile at its serviceability compression per pile as the catalogue entry PILE-09: the model shaft and base resistance, mobilised on the bilinear curve, plus the elastic shortening with E_c of the pile.
pub fn pile_settlement_catalogue(doc: &En1997Snapshot, pile: &Pile, report: &mut CheckReport) {
    let modulus = crate::catalogue::piles::pile_elastic_modulus_pa(pile);
    let label = loc(&format!("Pile {}", pile.id), &format!("Pfahl {}", pile.id));
    let owner = missing_inputs::Owner { collection: "piles", id: &pile.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    let compression = pile.compression_permanent + pile_variable(pile, doc.annex, |a| a.compression);
    if let Some(open) = owner.zero_or_forgotten(owner.catalogued("PILE-09", "s_total"), &[owner.need("compressionPermanent", "permanent axial load of the pile, compression or tension", "ständige Axiallast des Pfahls, Druck oder Zug", compression != 0.0 || pile_is_loaded(pile))]) {
        report.push(open);
        return;
    }
    if compression == 0.0 {
        report.push(owner.none(owner.catalogued("PILE-09", "s_total"), "No compression: no pile settlement to determine.", "Keine Druckkraft: keine Pfahlsetzung zu ermitteln."));
        return;
    }
    if let Some(open) = owner.missing(owner.catalogued("PILE-09", "s_total"), CheckStatus::UnverifiedBasis, &[owner.need("concreteClass", "concrete class of the shaft or modulus E_c", "Betonfestigkeitsklasse des Schafts oder Elastizitätsmodul E_c", modulus > 0.0)]) {
        report.push(open);
        return;
    }
    let area = std::f64::consts::PI * pile.diameter * pile.diameter / 4.0;
    let c = case(doc, &pile.id)
        .with_n("n", compression / f64::from(pile.count.max(1)))
        .with_n("rs_max", crate::part_1::shaft_resistance_n(pile.alpha_s, pile.diameter, pile.unit_shaft_resistance, pile.length))
        .with_n("rb_max", crate::part_1::base_resistance_n(pile.unit_base_resistance, area))
        .with_n("d", pile.diameter)
        .with_n("l", pile.length);
    let c = match pile.elastic_modulus > 0.0 {
        true => c.with_n("ea", modulus * area),
        false => c.with_s("concrete_class", pile.concrete_class.designation().unwrap_or_default()).with_n("area", area),
    };
    let mut mobilisation = vec![stand_ins::shown(("settlement that mobilises the base resistance", "Setzung bis zum vollen Spitzenwiderstand"), ("the cited registry share of the pile diameter", "dem angegebenen Registeranteil des Pfahldurchmessers"), ("source and status are those of the cited row", "Quelle und Status siehe angegebene Zeile"))];
    let c = match pile.shaft_mobilisation_settlement {
        Some(settlement) => c.with_n("s_ref_s", settlement),
        None => {
            mobilisation.push(stand_ins::missing_entry(format!("piles[id={}]", pile.id), ("settlement that mobilises the shaft resistance", "Setzung bis zur vollen Mantelreibung"), ("1 % of the pile diameter", "1 % des Pfahldurchmessers"), ("own assumption, source not yet found", "eigene Annahme, Quelle noch nicht gefunden")));
            c
        }
    };
    reference(report, "PILE-09", &c, "piles", &pile.id, &label, &mobilisation);
}

/// 🧪️ Primary consolidation with time (SLS-02) and secondary compression (SLS-03) of the layer of one oedometer series: thickness and mid-depth effective stress from the layer, the indices and the stress increment from the series; an entry whose index or stress increment is entered without its other inputs is reported as unverified.
pub fn lab_settlement_catalogue(doc: &En1997Snapshot, test: &LabTest, layer: &SoilLayer, report: &mut CheckReport) {
    let label = loc(&format!("Laboratory test {}", test.id), &format!("Laborversuch {}", test.id));
    let thickness = layer.depth_bottom - layer.depth_top;
    let base = case(doc, &test.id).with_n("h", thickness).with_n("e0", test.void_ratio);
    let owner = missing_inputs::Owner { collection: "labTests", id: &test.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    let height = || missing_inputs::Need { path: id_path("layers", &layer.id, "depthBottom"), en: "layer thickness", de: "Schichtdicke", given: thickness > 0.0 };
    let void_ratio = || owner.need("voidRatio", "initial void ratio e₀", "Anfangsporenzahl e₀", test.void_ratio > 0.0);
    let primary = owner.catalogued("SLS-02", "s_c");
    let primary_needs = [
        owner.need("compressionIndex", "compression index C_c", "Kompressionsbeiwert C_c", test.compression_index > 0.0),
        owner.need("stressIncrement", "stress increment Δσ", "Spannungszuwachs Δσ", test.stress_increment > 0.0),
        void_ratio(),
        height(),
    ];
    if test.compression_index == 0.0 && test.stress_increment == 0.0 {
        report.push(owner.none(primary, "No compression index and no stress increment: no consolidation settlement to determine.", "Kein Kompressionsbeiwert und kein Spannungszuwachs: keine Konsolidationssetzung zu ermitteln."));
    } else if let Some(open) = owner.missing(primary, CheckStatus::UnverifiedBasis, &primary_needs) {
        report.push(open);
    } else {
        let sigma0 = crate::station_fields::effective_stress(&doc.layers, doc.groundwater_level, 0.5 * (layer.depth_top + layer.depth_bottom)).max(1.0);
        let mut values = Vec::new();
        if test.preload_stress <= 0.0 {
            values.push(stand_ins::shown(("preconsolidation stress σ_p", "Vorbelastungsspannung σ_p"), ("the present effective stress", "der vorhandenen wirksamen Spannung"), ("cautious, normally consolidated ground settles most", "vorsichtig, normalkonsolidierter Boden setzt sich am stärksten")));
        } else if test.preload_stress > sigma0 && test.swelling_index <= 0.0 {
            values.push(stand_ins::missing_entry(id_path("labTests", &test.id, "swellingIndex"), ("swelling index C_s", "Schwellbeiwert C_s"), ("0.1·C_c", "0,1·C_c"), ("own assumption without a source", "eigene Annahme ohne Quelle")));
        }
        let mut c = base
            .clone()
            .with_n("cc", test.compression_index)
            .with_n("sigma0", sigma0)
            .with_n("dsigma", test.stress_increment)
            .with_n("cs", if test.swelling_index > 0.0 { test.swelling_index } else { 0.1 * test.compression_index })
            .with_n("sigma_p", if test.preload_stress > 0.0 { test.preload_stress } else { sigma0 });
        if test.drainage_height > 0.0 && test.consolidation_time > 0.0 {
            c = c.with_n("cv", crate::catalogue::settlement::t90_factor() * test.drainage_height * test.drainage_height / test.consolidation_time).with_n("h_dr", test.drainage_height);
            if test.design_life > 0.0 {
                c = c.with_n("t", test.design_life);
            }
        }
        reference(report, "SLS-02", &c, "labTests", &test.id, &label, &values);
    }
    let secondary = owner.catalogued("SLS-03", "s_sec");
    let secondary_needs = [
        owner.need("secondaryCompressionIndex", "secondary compression index C_α", "Kriechbeiwert C_α", test.secondary_compression_index > 0.0),
        owner.need("consolidationTime", "consolidation time t₁", "Konsolidationszeit t₁", test.consolidation_time > 0.0),
        owner.need("designLife", "design life t₂", "Nutzungsdauer t₂", test.design_life > 0.0),
        void_ratio(),
        height(),
    ];
    if test.secondary_compression_index == 0.0 {
        report.push(owner.none(secondary, "No secondary compression index: no creep settlement to determine.", "Kein Kriechbeiwert: keine Kriechsetzung zu ermitteln."));
    } else if test.design_life > 0.0 && test.design_life <= test.consolidation_time {
        report.push(owner.none(secondary, "The design life ends within the primary consolidation: no creep settlement.", "Die Nutzungsdauer endet innerhalb der Primärkonsolidation: keine Kriechsetzung."));
    } else if let Some(open) = owner.missing(secondary, CheckStatus::UnverifiedBasis, &secondary_needs) {
        report.push(open);
    } else {
        let c = base.with_n("c_alpha", test.secondary_compression_index).with_n("t1", test.consolidation_time).with_n("t2", test.design_life);
        reference(report, "SLS-03", &c, "labTests", &test.id, &label, &[]);
    }
}

/// 💧 Single-well discharge (DEW-01) of the pumped well in one layer water: undisturbed head and water level of the well above the layer base, confined when the piezometric level stands above the layer top.
pub fn well_catalogue(doc: &En1997Snapshot, water: &LayerWater, layer: &SoilLayer, report: &mut CheckReport) {
    let label = loc(&format!("Layer water {}", water.id), &format!("Schichtwasser {}", water.id));
    let owner = missing_inputs::Owner { collection: "layerWaters", id: &water.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    let discharge = owner.catalogued("DEW-01", "q");
    if [water.well_radius, water.well_water_depth, water.influence_radius, water.well_capacity].iter().all(|value| *value == 0.0) {
        report.push(owner.none(discharge, "No well in this layer: no discharge to determine.", "Kein Brunnen in dieser Schicht: kein Förderstrom zu ermitteln."));
        return;
    }
    let needs = [
        owner.need("wellRadius", "well radius r_w", "Brunnenradius r_w", water.well_radius > 0.0),
        owner.need("wellWaterDepth", "water level in the well below ground", "Wasserspiegel im Brunnen unter Gelände", water.well_water_depth > 0.0),
        owner.need("permeability", "permeability k", "Durchlässigkeit k", water.permeability > 0.0),
    ];
    if let Some(open) = owner.missing(discharge, CheckStatus::UnverifiedBasis, &needs) {
        report.push(open);
        return;
    }
    let mut c = case(doc, &water.id)
        .with_n("k", water.permeability)
        .with_n("h_aquifer", layer.depth_bottom - water.piezometric_depth)
        .with_n("h_well", layer.depth_bottom - water.well_water_depth)
        .with_n("r_well", water.well_radius)
        .with_n("thickness", layer.depth_bottom - layer.depth_top)
        .with_s("aquifer", if water.piezometric_depth < layer.depth_top { "confined" } else { "unconfined" });
    c = if water.influence_radius > 0.0 { c.with_n("r_influence", water.influence_radius) } else { c.with_s("radius", "sichardt") };
    if water.well_capacity > 0.0 {
        c = c.with_n("q_well", water.well_capacity);
    }
    let values: Vec<StandIn> = (water.influence_radius <= 0.0)
        .then(|| stand_ins::missing_entry(id_path("layerWaters", &water.id, "influenceRadius"), ("radius of influence of the well", "Reichweite des Brunnens"), ("the formula of Sichardt, R = 3000·s·√k", "der Formel von Sichardt, R = 3000·s·√k"), ("empirical, source not yet found", "empirisch, Quelle noch nicht gefunden")))
        .into_iter()
        .collect();
    reference(report, "DEW-01", &c, "layerWaters", &water.id, &label, &values);
}

/// 🪵️ Negative skin friction (PILE-05) of the settling ground along the shaft with the downdrag verdict F_c,d + F_neg,d against the design compressive resistance R_c,d of the pile and the dynamic-test evaluation with the driving formula (PILE-08) of one pile; the dynamic series is rebuilt from its count, mean and lowest value, which fix the characteristic value min{mean/ξ5; min/ξ6}.
pub fn pile_ground_catalogue(doc: &En1997Snapshot, pile: &Pile, report: &mut CheckReport) {
    let label = loc(&format!("Pile {}", pile.id), &format!("Pfahl {}", pile.id));
    let owner = missing_inputs::Owner { collection: "piles", id: &pile.id, en: label.en.clone(), de: label.de.clone(), annex: doc.annex };
    let h1 = pile.settling_thickness.min(pile.length);
    let downdrag = owner.catalogued("PILE-05", "downdrag");
    let ground = missing_inputs::Need { path: "layers".into(), en: "soil layers along the settling ground", de: "Bodenschichten im setzenden Baugrund", given: h1 <= 0.0 || crate::station_fields::effective_stress(&doc.layers, doc.groundwater_level, 0.5 * h1) > 0.0 };
    let downdrag_needs = [
        owner.need("settlingThickness", "settling ground thickness h₁", "Dicke der setzenden Bodenschicht h₁", pile.settling_thickness > 0.0),
        owner.need("diameter", "pile diameter D", "Pfahldurchmesser D", pile.diameter > 0.0),
        owner.need("length", "pile length L", "Pfahllänge L", pile.length > 0.0),
        ground,
    ];
    if pile.settling_thickness == 0.0 {
        report.push(owner.none(downdrag, "No settling ground along the shaft: no negative skin friction.", "Kein setzender Baugrund am Schaft: keine negative Mantelreibung."));
    } else if let Some(open) = owner.missing(downdrag, CheckStatus::UnverifiedBasis, &downdrag_needs) {
        report.push(open);
    } else {
        let mut c = case(doc, &pile.id)
            .with_n("d", pile.diameter)
            .with_n("beta", if pile.negative_friction_beta > 0.0 { pile.negative_friction_beta } else { 0.25 })
            .with_n("h1", h1)
            .with_n("sv1", crate::station_fields::effective_stress(&doc.layers, doc.groundwater_level, 0.5 * h1));
        let factors = resolve_params(parse_design_approach(doc.design_approach.as_str()), doc.annex, doc.design_situation.as_str());
        let per_pile = f64::from(pile.count.max(1));
        let resistance = pile_design_resistance(pile, parse_design_approach(doc.design_approach.as_str()), &factors);
        c = c.with_n("f_cd", (factors.gamma_g * pile.compression_permanent + factors.gamma_q * pile_variable(pile, doc.annex, |a| a.compression)) / per_pile).with_n("r_c_d", resistance.r_c_d / per_pile);
        let values: Vec<StandIn> = (pile.negative_friction_beta <= 0.0)
            .then(|| stand_ins::missing_entry(id_path("piles", &pile.id, "negativeFrictionBeta"), ("coefficient β of the negative skin friction", "Beiwert β der negativen Mantelreibung"), ("0.25", "0,25"), ("own assumption without a source, favourable for soils with a larger β", "eigene Annahme ohne Quelle, günstig für Böden mit größerem β")))
            .into_iter()
            .collect();
        verdict(report, "PILE-05", &c, "piles", &pile.id, &label, &values);
    }
    let counted = pile.dynamic_test_count >= 1.0 && pile.dynamic_test_count.fract() == 0.0;
    let count = pile.dynamic_test_count.min(f64::from(SERIES_LENGTH));
    let compression = owner.catalogued("PILE-08", "compression");
    let hammer = [
        owner.need("hammerEfficiency", "hammer efficiency η_h", "Bärwirkungsgrad η_h", pile.hammer_efficiency > 0.0),
        owner.need("hammerWeight", "hammer weight W", "Bärgewicht W", pile.hammer_weight > 0.0),
        owner.need("dropHeight", "drop height h", "Fallhöhe h", pile.drop_height > 0.0),
        owner.need("setPerBlow", "set per blow s", "Eindringung je Schlag s", pile.set_per_blow > 0.0),
        owner.need("elasticCompression", "elastic compression s_e", "elastische Zusammendrückung s_e", pile.elastic_compression > 0.0),
        owner.need("dynamicTestCount", "whole number of dynamic tests n", "ganzzahlige Anzahl der dynamischen Pfahltests n", counted),
    ];
    if [pile.hammer_efficiency, pile.hammer_weight, pile.drop_height, pile.set_per_blow].iter().any(|value| *value != 0.0) {
        report.extend(owner.missing(owner.catalogued("PILE-08", "r_driving"), CheckStatus::UnverifiedBasis, &hammer));
    }
    let series_needs = [
        owner.need("dynamicTestCount", "whole number of dynamic tests n", "ganzzahlige Anzahl der dynamischen Pfahltests n", counted),
        owner.need("dynamicResistanceMean", "mean resistance of the dynamic tests", "mittlerer Widerstand der dynamischen Pfahltests", pile.dynamic_resistance_mean > 0.0),
        owner.need("dynamicResistanceMin", "lowest resistance of the dynamic tests, at most their mean", "kleinster Widerstand der dynamischen Pfahltests, höchstens ihr Mittelwert", pile.dynamic_resistance_min > 0.0 && pile.dynamic_resistance_min <= pile.dynamic_resistance_mean),
    ];
    if [pile.dynamic_test_count, pile.dynamic_resistance_mean, pile.dynamic_resistance_min].iter().all(|value| *value == 0.0) {
        report.push(owner.none(compression, "No dynamic pile tests.", "Keine dynamischen Pfahltests."));
    } else if let Some(open) = owner.missing(compression, CheckStatus::UnverifiedBasis, &series_needs) {
        report.push(open);
    } else {
        let mut c = case(doc, &pile.id).with_n("rm1", pile.dynamic_resistance_min);
        for k in 2..=(count as usize) {
            c = c.with_n(&format!("rm{k}"), (count * pile.dynamic_resistance_mean - pile.dynamic_resistance_min) / (count - 1.0));
        }
        if pile.hammer_efficiency > 0.0 && pile.hammer_weight > 0.0 && pile.drop_height > 0.0 && pile.set_per_blow > 0.0 && pile.elastic_compression > 0.0 {
            c = c.with_n("eta_h", pile.hammer_efficiency).with_n("w", pile.hammer_weight).with_n("h_drop", pile.drop_height).with_n("s_set", pile.set_per_blow).with_n("s_e", pile.elastic_compression);
        }
        let factors = resolve_params(parse_design_approach(doc.design_approach.as_str()), doc.annex, doc.design_situation.as_str());
        c = c.with_n("f_cd", (factors.gamma_g * pile.compression_permanent + factors.gamma_q * pile_variable(pile, doc.annex, |a| a.compression)) / f64::from(pile.count.max(1)));
        let rebuilt = stand_ins::shown(("single results of the dynamic tests", "Einzelergebnisse der dynamischen Pfahltests"), ("a series with the entered count, mean and lowest value", "einer Reihe mit der eingegebenen Anzahl, dem Mittelwert und dem kleinsten Wert"), ("only these three numbers decide", "nur diese drei Zahlen entscheiden"));
        verdict(report, "PILE-08", &c, "piles", &pile.id, &label, &[rebuilt]);
    }
}
