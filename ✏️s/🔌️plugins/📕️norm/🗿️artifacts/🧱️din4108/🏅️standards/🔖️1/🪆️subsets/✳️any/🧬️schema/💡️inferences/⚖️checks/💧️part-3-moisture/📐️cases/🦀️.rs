//! 📐 DIN 4108-3:2024-03 prescriptive floor, wall, roof and attic ceiling constructions.

#[path = "🌬️ventilated-roof/🦀️.rs"]
pub mod ventilated_roof;

/// 🧱 Room-side ground slab recommendation in §5.3.3.3 after the construction prerequisites are established.
pub fn internal_slab_sd_recommendation(sd_m: f64) -> Option<bool> {
    (sd_m.is_finite() && sd_m >= 0.0).then_some(sd_m >= 20.0)
}

/// 🏠 Entered values for the ventilated attic ceiling construction of Figure 17.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtticCeiling {
    pub attic_area_m2: f64,
    pub ventilation_openings_m2: f64,
    pub upper_sd_m: f64,
    pub insulation_sd_m: f64,
    pub airtight_layer_sd_m: f64,
    pub room_side_resistance_fraction: f64,
}

/// 📏 Figure 17 limits and the outcome for the entered attic ceiling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtticCeilingLimits {
    pub minimum_openings_m2: f64,
    pub maximum_upper_sd_m: f64,
    pub meets_limits: bool,
}

/// 🧮 DIN 4108-3 §5.3.5 and Figure 17, for an attic with the required outdoor openings.
pub fn attic_ceiling_limits(ceiling: AtticCeiling) -> Option<AtticCeilingLimits> {
    if ceiling.attic_area_m2 <= 0.0
        || ![
            ceiling.attic_area_m2, ceiling.ventilation_openings_m2, ceiling.upper_sd_m,
            ceiling.insulation_sd_m, ceiling.airtight_layer_sd_m, ceiling.room_side_resistance_fraction,
        ].into_iter().all(|value| value.is_finite() && value >= 0.0)
        || ceiling.room_side_resistance_fraction > 1.0
    {
        return None;
    }
    let minimum_openings_m2 = ceiling.attic_area_m2 * 0.002;
    let maximum_upper_sd_m = if ceiling.insulation_sd_m >= 1500.0 { 25.0 } else { 2.0 };
    Some(AtticCeilingLimits {
        minimum_openings_m2,
        maximum_upper_sd_m,
        meets_limits: ceiling.ventilation_openings_m2 >= minimum_openings_m2
            && ceiling.upper_sd_m <= maximum_upper_sd_m
            && ceiling.airtight_layer_sd_m >= 10.0
            && ceiling.room_side_resistance_fraction <= 0.20,
    })
}


/// 🧱 The §5.3.3.2 limit on resistance on the room side of a perimeter-insulated slab's waterproofing.
pub fn perimeter_slab_limit(inboard_fraction: f64) -> Option<bool> {
    (0.0..=1.0).contains(&inboard_fraction).then_some(inboard_fraction <= 0.20)
}

/// 🧱 The §5.3.2.2 diffusion limit for walls with room-side insulation and verified rain protection.
pub fn interior_wall_limit(insulation_resistance: f64, inboard_sd_m: f64) -> Option<bool> {
    if !insulation_resistance.is_finite() || insulation_resistance <= 0.0 {
        return None;
    }
    if insulation_resistance <= 0.5 || insulation_resistance > 1.0 {
        return Some(insulation_resistance <= 0.5);
    }
    (inboard_sd_m.is_finite() && inboard_sd_m >= 0.0).then_some(inboard_sd_m >= 0.5)
}

/// 🏠 The minimum room-side diffusion resistance in Table 3 for Figure 4 and 5 roofs.
pub fn unventilated_roof_minimum_sd(outboard_sd_m: f64) -> Option<f64> {
    if !(0.0..=2.0).contains(&outboard_sd_m) {
        return None;
    }
    Some(if outboard_sd_m <= 0.1 { 1.0 } else if outboard_sd_m <= 0.3 { 2.0 } else { 6.0 * outboard_sd_m })
}

/// 🏠 Table 4 vapour-control limits and the Figure 11 room-side resistance limit.
pub fn variable_roof_limits(figure: &str, wet_rh: f64, wet_sd: f64, dry_rh: f64, dry_sd: f64, room_r: f64, total_r: f64) -> [Option<bool>; 3] {
    let (wet_max, dry_min, dry_max) = match figure {
        "11" => (0.5, 2.0, 10.0),
        "8" | "14" => (1.0, 4.0, f64::INFINITY),
        _ => return [None; 3],
    };
    let valid_sd = |value: f64| value.is_finite() && value >= 0.0;
    let wet = ((88.0..=92.0).contains(&wet_rh) && valid_sd(wet_sd)).then_some(wet_sd <= wet_max);
    let dry = ((23.0..=27.0).contains(&dry_rh) && valid_sd(dry_sd)).then_some((dry_min..=dry_max).contains(&dry_sd));
    let room = (figure == "11" && total_r.is_finite() && total_r > 0.0 && (0.0..=total_r).contains(&room_r))
        .then(|| room_r / total_r <= 0.20 + f64::EPSILON);
    [wet, dry, room]
}

/// 🪶 Applicability and result of the lightweight inverted-roof resistance criterion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvertedRoofResistance {
    Heavy,
    Light { meets_minimum: bool },
}

/// 🔃 DIN 4108-3 §5.3.4.2.13 resistance below the waterproofing of an inverted roof.
pub fn inverted_roof_resistance(mass: f64, resistance: f64) -> Option<InvertedRoofResistance> {
    if !mass.is_finite() || mass <= 0.0 {
        return None;
    }
    if mass >= 250.0 {
        return Some(InvertedRoofResistance::Heavy);
    }
    (resistance.is_finite() && resistance >= 0.0)
        .then_some(InvertedRoofResistance::Light { meets_minimum: resistance >= 0.15 })
}

/// 🪵 Figure 14 height and thermal resistance share in the joist cavity.
pub fn joist_roof_limits(height: f64, share: f64, cover: Option<bool>, absorptance: f64) -> [Option<bool>; 2] {
    let height = (height.is_finite() && height > 0.0).then_some(height);
    let allowed_height = height.map(|value| value <= 10.0);
    let allowed_share = match (height, share) {
        (_, share) if !(0.0..=100.0).contains(&share) => None,
        (_, share) if share <= 50.0 => Some(true),
        (_, share) if share > 60.0 => Some(false),
        (Some(height), _) if height > 8.0 => Some(false),
        (_, _) if cover == Some(true) => Some(false),
        (_, _) if (0.0..0.9).contains(&absorptance) => Some(false),
        (Some(_), _) if cover == Some(false) && (0.9..=1.0).contains(&absorptance) => Some(true),
        _ => None,
    };
    [allowed_height, allowed_share]
}

/// 🪵 Figure 14 layers 2 and 4, with a documented diffusion-tight layer 3 exception.
pub fn joist_roof_diffusion(layer2: f64, layer4: f64, layer3: f64, layer3_documented: bool) -> [Option<bool>; 2] {
    let layer = |value: f64| {
        if !value.is_finite() || value < 0.0 { return None; }
        if value >= 100.0 { return Some(true); }
        if !layer3_documented || !layer3.is_finite() || layer3 < 0.0 { return None; }
        Some(layer3 >= 1500.0)
    };
    [layer(layer2), layer(layer4)]
}

/// 🧱 DIN 4108-3 Figure 12 recorded diffusion and room-side resistance limits.
pub fn under_rafter_roof_limits(outboard_sd: f64, insulation_sd: f64, room_share: f64) -> Option<bool> {
    let criteria = [
        (outboard_sd.is_finite() && outboard_sd >= 0.0).then_some(outboard_sd <= 0.5),
        (insulation_sd.is_finite() && insulation_sd >= 0.0).then_some(insulation_sd >= 1500.0),
        (0.0..=100.0).contains(&room_share).then_some(room_share <= 20.0),
    ];
    meets_construction_criteria(&criteria)
}

/// 🪚 DIN 4108-3 Figure 11 named layers, compression and roof-covering colour.
pub fn retrofit_roof_layers(underlay_sd: f64, boards: f64, mineral_wool: f64, rafters: f64, medium_or_dark: Option<bool>, above_material: &str, above_thickness: f64, continuous_compression: Option<bool>) -> Option<bool> {
    let checked = |value: f64, min, max| (value.is_finite() && value > 0.0).then_some((min..=max).contains(&value));
    let above = match above_material {
        "fibre" => Some(true),
        "foam" => checked(above_thickness, 0.05, f64::INFINITY),
        _ => None,
    };
    let criteria = [
        (underlay_sd.is_finite() && underlay_sd >= 0.0).then_some(underlay_sd <= 0.5),
        checked(boards, 0.0, 0.024),
        checked(mineral_wool, 0.12, 0.20),
        checked(rafters, 0.12, 0.20),
        medium_or_dark,
        above,
        continuous_compression,
    ];
    meets_construction_criteria(&criteria)
}

/// 🧰 DIN 4108-3 Figure 13 room-side protection, timber location and resistance share.
pub fn above_structure_roof_limits(route: &str, inboard_sd: f64, insulation_sd: f64, timber: &str, room_share: f64) -> [Option<bool>; 3] {
    let vapour = match route {
        "layer" if inboard_sd.is_finite() && inboard_sd >= 0.0 => Some(inboard_sd >= 100.0),
        "fully-bonded" => Some(true),
        "tight-insulation" if insulation_sd.is_finite() && insulation_sd >= 0.0 => Some(insulation_sd >= 1500.0),
        _ => None,
    };
    let timber = match timber {
        "none" | "detailing" => Some(true),
        "structural" => Some(false),
        _ => None,
    };
    [vapour, timber, (0.0..=100.0).contains(&room_share).then_some(room_share <= 20.0)]
}

/// 🌿 DIN 4108-3 Figure 13 waterproofing recommendation for vegetated or bedded terrace roofs.
pub fn above_structure_waterproofing(waterproofing_sd: f64, insulation_sd: f64) -> Option<bool> {
    if !waterproofing_sd.is_finite() || waterproofing_sd < 0.0 { return None; }
    if waterproofing_sd >= 100.0 { return Some(true); }
    (insulation_sd.is_finite() && insulation_sd >= 0.0).then_some(insulation_sd >= 1500.0)
}

/// 🧵 DIN 4108-3 Figures 6 and 7 roof build-up with above-rafter fibre insulation.
pub fn fibre_rafter_roof_limits(figure: &str, underlay: &str, underlay_sd: f64, above_r: f64, airtight_sd: f64, cavity_m: f64, inside_r: f64, inside_sd: f64, medium_or_dark: Option<bool>) -> Option<bool> {
    let (inside_r_max, inside_sd_min) = match figure {
        "6" => (5.2, 2.0),
        "7" => (3.0, 0.1),
        _ => return None,
    };
    let valid = |value: f64| value.is_finite() && value >= 0.0;
    let underlay_limit = match underlay {
        "absent" => Some(true),
        "present" if valid(underlay_sd) => Some(underlay_sd <= 0.2),
        _ => None,
    };
    let cavity = if figure == "6" { Some(true) }
        else { (cavity_m.is_finite() && cavity_m > 0.0).then_some(cavity_m <= 0.08) };
    meets_construction_criteria(&[
        underlay_limit,
        valid(above_r).then_some(above_r >= 1.6),
        valid(airtight_sd).then_some(airtight_sd <= 0.1),
        cavity,
        valid(inside_r).then_some(inside_r <= inside_r_max),
        valid(inside_sd).then_some(inside_sd >= inside_sd_min),
        medium_or_dark,
    ])
}

fn meets_construction_criteria(criteria: &[Option<bool>]) -> Option<bool> {
    if criteria.contains(&Some(false)) { Some(false) }
    else if criteria.contains(&None) { None }
    else { Some(true) }
}

/// 🧩 Evidence for the four selected rigid-foam roof criteria for Figures 8 through 10.
pub struct FoamRafterRoof<'a> {
    pub figure: &'a str,
    pub cavity_material: &'a str,
    pub exterior_sd: f64,
    pub foam_sd: f64,
    pub foam_thickness: f64,
    pub cavity_r: f64,
    pub cavity_r_share: f64,
    pub medium_or_dark: Option<bool>,
    pub rafters_exposed: Option<bool>,
}

/// 🛡️ Exterior diffusion, above-rafter foam thickness, cavity resistance and covering colour.
pub fn foam_rafter_roof_limits(roof: FoamRafterRoof<'_>) -> [Option<bool>; 4] {
    let cavity_max = match (roof.figure, roof.cavity_material) {
        ("8", "mineral-wool") => Some(5.7),
        ("8", "wood-fibre") | ("9", "mineral-wool") => Some(5.2),
        ("9", "wood-fibre") | ("10", "mineral-wool" | "wood-fibre") => Some(4.0),
        ("8" | "9" | "10", _) => None,
        _ => return [None; 4],
    };
    let valid = |value: f64| value.is_finite() && value >= 0.0;
    let exterior = match roof.exterior_sd {
        value if !valid(value) => None,
        value if value <= 0.5 => Some(true),
        value if value > 25.0 => Some(false),
        _ if valid(roof.foam_sd) => Some(roof.foam_sd >= 1500.0),
        _ => None,
    };
    let thickness = valid(roof.foam_thickness).then_some(roof.foam_thickness >= 0.08);
    let cavity = cavity_max.filter(|_| valid(roof.cavity_r)).map(|limit| roof.cavity_r <= limit);
    let low_share = (0.0..=100.0).contains(&roof.cavity_r_share).then_some(roof.cavity_r_share <= 20.0);
    let exposed = if roof.figure == "10" { roof.rafters_exposed } else { Some(false) };
    let colour_conditions = [roof.medium_or_dark, low_share, exposed];
    let colour = if colour_conditions.contains(&Some(true)) { Some(true) }
        else if colour_conditions.contains(&None) { None }
        else { Some(false) };
    [exterior, thickness, cavity, colour]
}

/// 🧷 Airtight-layer diffusion, room-side lining diffusion and room-side resistance for Figures 8–10.
pub fn foam_roof_diffusion_limits(figure: &str, mode: &str, airtight_sd: f64, lining_sd: f64, room_share: f64) -> [Option<bool>; 3] {
    let checked = |value: f64, min, max| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    match figure {
        "8" if mode == "constant" => [checked(airtight_sd, 2.0, 10.0), None, None],
        "9" => [checked(airtight_sd, 2.0, f64::INFINITY), checked(lining_sd, 0.1, 10.0), None],
        "10" => [checked(airtight_sd, 2.0, f64::INFINITY), checked(lining_sd, 0.1, 10.0),
                (0.0..=100.0).contains(&room_share).then_some(room_share <= 20.0)],
        _ => [None; 3],
    }
}

/// 🏚️ DIN 4108-3 §5.3.2.4 timber-frame wall criteria for the documented construction.
pub fn timber_frame_wall_limits(route: &str, room_airtight: Option<bool>, rain_excluded: Option<bool>, airflow_blocked: Option<bool>, insulation_r: f64, sd: f64) -> Option<bool> {
    let checked = |value: f64, min, max| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    match route {
        "infill" => meets_construction_criteria(&[room_airtight, checked(sd, 1.0, 2.0)]),
        "interior" => {
            let insulation = checked(insulation_r, 0.0, 1.0);
            let diffusion = insulation.and_then(|_| if insulation_r <= 0.5 { Some(true) } else { checked(sd, 1.0, 2.0) });
            meets_construction_criteria(&[room_airtight, rain_excluded, airflow_blocked, insulation, diffusion])
        }
        "plastered" => meets_construction_criteria(&[room_airtight, checked(sd, 0.0, 2.0)]),
        "ventilated" => room_airtight,
        _ => None,
    }
}

/// 🪜 Evidence for the documented timber wall layer combinations in §5.3.2.3(a)–(c).
pub struct TimberWallLayers<'a> {
    pub route: &'a str,
    pub outboard_basis: &'a str,
    pub inboard_sd: f64,
    pub outboard_sd: f64,
    pub protective_sd: f64,
    pub joints_protected: Option<bool>,
}

/// 🛖 DIN 4108-3 timber wall exterior sheathing, rendered insulation and rain detailing.
pub fn timber_wall_layer_limits(wall: TimberWallLayers<'_>) -> Option<bool> {
    let checked = |value: f64, min, max| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    let interior = checked(wall.inboard_sd, 2.0, f64::INFINITY);
    let exterior = checked(wall.outboard_sd, 0.0, 0.3);
    let material = match wall.outboard_basis {
        "diffusion-open" => exterior,
        "documented-product" => Some(true),
        _ => None,
    };
    let finish = match wall.route {
        "cladding" => material,
        "small-elements" => meets_construction_criteria(&[material, checked(wall.protective_sd, 0.0, 0.3)]),
        "etics-interior" => checked(wall.protective_sd, 0.0, 0.7),
        "etics-both" => meets_construction_criteria(&[exterior, checked(wall.protective_sd, 0.0, 0.7)]),
        _ => return None,
    };
    meets_construction_criteria(&[wall.joints_protected, interior, finish])
}

/// 🏠 Table 3 and §5.3.4.2.1 limits for Figure 4 and 5 roofs.
pub fn unventilated_roof_limit(outboard_sd_m: f64, inboard_sd_m: f64, inboard_fraction: f64) -> Option<bool> {
    if !outboard_sd_m.is_finite() || outboard_sd_m < 0.0
        || !inboard_sd_m.is_finite() || inboard_sd_m < 0.0
        || !(0.0..=1.0).contains(&inboard_fraction)
    {
        return None;
    }
    Some(inboard_fraction <= 0.20 && unventilated_roof_minimum_sd(outboard_sd_m)
        .is_some_and(|minimum| inboard_sd_m >= minimum))
}
