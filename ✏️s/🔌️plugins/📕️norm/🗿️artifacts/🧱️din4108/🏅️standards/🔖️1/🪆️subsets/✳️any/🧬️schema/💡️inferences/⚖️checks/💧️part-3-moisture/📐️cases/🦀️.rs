//! 📐 DIN 4108-3:2024-03 prescriptive floor, wall, roof and attic ceiling constructions.

#[path = "🌬️ventilated-roof/🦀️.rs"]
pub mod ventilated_roof;

/// 📖️ Reads the number of one registry row, so this crate names its limits and holds none.
pub type Limit = fn(&str) -> f64;

fn of(limit: Limit, key: &str) -> f64 {
    limit(&format!("ndp.din4108-3.{key}"))
}

/// 🧱 Room-side ground slab recommendation in §5.3.3.3 after the construction prerequisites are established.
pub fn internal_slab_sd_recommendation(limit: Limit, sd_m: f64) -> Option<bool> {
    (sd_m.is_finite() && sd_m >= 0.0).then_some(sd_m >= of(limit, "slab.inboard-sd-min"))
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
    pub minimum_airtight_sd_m: f64,
    pub maximum_room_side_fraction: f64,
    pub meets_limits: bool,
}

/// 🧮 DIN 4108-3 §5.3.5 and Figure 17, for an attic with the required outdoor openings.
pub fn attic_ceiling_limits(limit: Limit, ceiling: AtticCeiling) -> Option<AtticCeilingLimits> {
    if ceiling.attic_area_m2 <= 0.0
        || ![
            ceiling.attic_area_m2, ceiling.ventilation_openings_m2, ceiling.upper_sd_m,
            ceiling.insulation_sd_m, ceiling.airtight_layer_sd_m, ceiling.room_side_resistance_fraction,
        ].into_iter().all(|value| value.is_finite() && value >= 0.0)
        || ceiling.room_side_resistance_fraction > 1.0
    {
        return None;
    }
    let minimum_openings_m2 = ceiling.attic_area_m2 * of(limit, "attic.openings-share-min");
    let maximum_upper_sd_m = of(limit, if ceiling.insulation_sd_m >= of(limit, "attic.tight-insulation-sd") { "attic.upper-sd-max-tight" } else { "attic.upper-sd-max" });
    let (minimum_airtight_sd_m, maximum_room_side_fraction) = (of(limit, "attic.airtight-sd-min"), of(limit, "attic.inboard-share-max"));
    Some(AtticCeilingLimits {
        minimum_openings_m2,
        maximum_upper_sd_m,
        minimum_airtight_sd_m,
        maximum_room_side_fraction,
        meets_limits: ceiling.ventilation_openings_m2 >= minimum_openings_m2
            && ceiling.upper_sd_m <= maximum_upper_sd_m
            && ceiling.airtight_layer_sd_m >= minimum_airtight_sd_m
            && ceiling.room_side_resistance_fraction <= maximum_room_side_fraction,
    })
}


/// 🧱 The §5.3.3.2 limit on resistance on the room side of a perimeter-insulated slab's waterproofing.
pub fn perimeter_slab_limit(limit: Limit, inboard_fraction: f64) -> Option<bool> {
    (0.0..=1.0).contains(&inboard_fraction).then(|| inboard_fraction <= of(limit, "perimeter.inboard-share-max"))
}

/// 🧱 The §5.3.2.2 diffusion limit for walls with room-side insulation and verified rain protection.
pub fn interior_wall_limit(limit: Limit, insulation_resistance: f64, inboard_sd_m: f64) -> Option<bool> {
    if !insulation_resistance.is_finite() || insulation_resistance <= 0.0 {
        return None;
    }
    if insulation_resistance <= of(limit, "interior-insulation.resistance-without-barrier") {
        return Some(true);
    }
    if insulation_resistance > of(limit, "interior-insulation.resistance-max") {
        return Some(false);
    }
    (inboard_sd_m.is_finite() && inboard_sd_m >= 0.0).then(|| inboard_sd_m >= of(limit, "interior-insulation.inboard-sd-min"))
}

/// 🏠 The minimum room-side diffusion resistance in Table 3 for Figure 4 and 5 roofs.
pub fn unventilated_roof_minimum_sd(limit: Limit, outboard_sd_m: f64) -> Option<f64> {
    let row = |key: &str| of(limit, &format!("unventilated-roof.{key}"));
    if !(0.0..=row("outboard-sd.row-3")).contains(&outboard_sd_m) {
        return None;
    }
    Some(if outboard_sd_m <= row("outboard-sd.row-1") {
        row("inboard-sd-min.row-1")
    } else if outboard_sd_m <= row("outboard-sd.row-2") {
        row("inboard-sd-min.row-2")
    } else {
        row("inboard-sd-factor.row-3") * outboard_sd_m
    })
}

/// 🏠 Table 4 vapour-control limits and the Figure 11 room-side resistance limit.
pub fn variable_roof_limits(limit: Limit, figure: &str, wet_rh: f64, wet_sd: f64, dry_rh: f64, dry_sd: f64, room_r: f64, total_r: f64) -> [Option<bool>; 3] {
    let row = |key: &str| of(limit, &format!("roof-variable-sd.{key}"));
    let (wet_max, dry_min, dry_max) = match figure {
        "11" => (row("wet.sd-max.figure-11"), row("dry.sd-min.figure-11"), row("dry.sd-max.figure-11")),
        "8" | "14" => (row("wet.sd-max.figures-8-14"), row("dry.sd-min.figures-8-14"), f64::INFINITY),
        _ => return [None; 3],
    };
    let valid_sd = |value: f64| value.is_finite() && value >= 0.0;
    let wet = ((row("wet.rh-min")..=row("wet.rh-max")).contains(&wet_rh) && valid_sd(wet_sd)).then_some(wet_sd <= wet_max);
    let dry = ((row("dry.rh-min")..=row("dry.rh-max")).contains(&dry_rh) && valid_sd(dry_sd)).then_some((dry_min..=dry_max).contains(&dry_sd));
    let room = (figure == "11" && total_r.is_finite() && total_r > 0.0 && (0.0..=total_r).contains(&room_r))
        .then(|| room_r / total_r <= row("room.share-max") + f64::EPSILON);
    [wet, dry, room]
}

/// 🪶 Applicability and result of the lightweight inverted-roof resistance criterion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvertedRoofResistance {
    Heavy,
    Light { meets_minimum: bool },
}

/// 🔃 DIN 4108-3 §5.3.4.2.13 resistance below the waterproofing of an inverted roof.
pub fn inverted_roof_resistance(limit: Limit, mass: f64, resistance: f64) -> Option<InvertedRoofResistance> {
    if !mass.is_finite() || mass <= 0.0 {
        return None;
    }
    if mass >= of(limit, "inverted-roof.light-mass") {
        return Some(InvertedRoofResistance::Heavy);
    }
    (resistance.is_finite() && resistance >= 0.0)
        .then(|| InvertedRoofResistance::Light { meets_minimum: resistance >= of(limit, "inverted-roof.resistance-min") })
}

/// 🪵 Figure 14 height and thermal resistance share in the joist cavity.
pub fn joist_roof_limits(limit: Limit, height: f64, share: f64, cover: Option<bool>, absorptance: f64) -> [Option<bool>; 2] {
    let row = |key: &str| of(limit, &format!("roof-joist.{key}"));
    let height = (height.is_finite() && height > 0.0).then_some(height);
    let allowed_height = height.map(|value| value <= row("height.max"));
    let allowed_share = match (height, share) {
        (_, share) if !(0.0..=100.0).contains(&share) => None,
        (_, share) if share <= row("share.max") => Some(true),
        (_, share) if share > row("share.raised-max") => Some(false),
        (Some(height), _) if height > row("share.raised-height-max") => Some(false),
        (_, _) if cover == Some(true) => Some(false),
        (_, _) if (0.0..row("share.raised-absorptance-min")).contains(&absorptance) => Some(false),
        (Some(_), _) if cover == Some(false) && (row("share.raised-absorptance-min")..=1.0).contains(&absorptance) => Some(true),
        _ => None,
    };
    [allowed_height, allowed_share]
}

/// 🪵 Figure 14 layers 2 and 4, with a documented diffusion-tight layer 3 exception.
pub fn joist_roof_diffusion(limit: Limit, layer2: f64, layer4: f64, layer3: f64, layer3_documented: bool) -> [Option<bool>; 2] {
    let layer = |name: &str, value: f64| {
        if !value.is_finite() || value < 0.0 { return None; }
        if value >= of(limit, &format!("roof-joist.{name}.sd-min")) { return Some(true); }
        if !layer3_documented || !layer3.is_finite() || layer3 < 0.0 { return None; }
        Some(layer3 >= of(limit, &format!("roof-joist.{name}.tight-insulation-sd")))
    };
    [layer("layer2", layer2), layer("layer4", layer4)]
}

/// 🧱 DIN 4108-3 Figure 12 recorded diffusion and room-side resistance limits.
pub fn under_rafter_roof_limits(limit: Limit, outboard_sd: f64, insulation_sd: f64, room_share: f64) -> Option<bool> {
    let criteria = [
        (outboard_sd.is_finite() && outboard_sd >= 0.0).then(|| outboard_sd <= of(limit, "under-rafter-roof.outboard-sd-max")),
        (insulation_sd.is_finite() && insulation_sd >= 0.0).then(|| insulation_sd >= of(limit, "under-rafter-roof.insulation-sd-min")),
        (0.0..=100.0).contains(&room_share).then(|| room_share <= of(limit, "under-rafter-roof.inboard-share-max")),
    ];
    meets_construction_criteria(&criteria)
}

/// 🪚 DIN 4108-3 Figure 11 named layers, compression and roof-covering colour.
pub fn retrofit_roof_layers(limit: Limit, underlay_sd: f64, boards: f64, mineral_wool: f64, rafters: f64, medium_or_dark: Option<bool>, above_material: &str, above_thickness: f64, continuous_compression: Option<bool>) -> Option<bool> {
    let row = |key: &str| of(limit, &format!("retrofit-roof.{key}"));
    let checked = |value: f64, min: f64, max: f64| (value.is_finite() && value > 0.0).then_some((min..=max).contains(&value));
    let above = match above_material {
        "fibre" => Some(true),
        "foam" => checked(above_thickness, row("above-foam-min"), f64::INFINITY),
        _ => None,
    };
    let criteria = [
        (underlay_sd.is_finite() && underlay_sd >= 0.0).then(|| underlay_sd <= row("underlay-sd-max")),
        checked(boards, 0.0, row("boards-max")),
        checked(mineral_wool, row("wool-min"), row("wool-max")),
        checked(rafters, row("rafters-min"), row("rafters-max")),
        medium_or_dark,
        above,
        continuous_compression,
    ];
    meets_construction_criteria(&criteria)
}

/// 🧰 DIN 4108-3 Figure 13 room-side protection, timber location and resistance share.
pub fn above_structure_roof_limits(limit: Limit, route: &str, inboard_sd: f64, insulation_sd: f64, timber: &str, room_share: f64) -> [Option<bool>; 3] {
    let row = |key: &str| of(limit, &format!("roof-above-structure.{key}"));
    let vapour = match route {
        "layer" if inboard_sd.is_finite() && inboard_sd >= 0.0 => Some(inboard_sd >= row("vapour.sd-min")),
        "fully-bonded" => Some(true),
        "tight-insulation" if insulation_sd.is_finite() && insulation_sd >= 0.0 => Some(insulation_sd >= row("vapour.tight-insulation-sd")),
        _ => None,
    };
    let timber = match timber {
        "none" | "detailing" => Some(true),
        "structural" => Some(false),
        _ => None,
    };
    [vapour, timber, (0.0..=100.0).contains(&room_share).then(|| room_share <= row("share.max"))]
}

/// 🌿 DIN 4108-3 Figure 13 waterproofing recommendation for vegetated or bedded terrace roofs.
pub fn above_structure_waterproofing(limit: Limit, waterproofing_sd: f64, insulation_sd: f64) -> Option<bool> {
    if !waterproofing_sd.is_finite() || waterproofing_sd < 0.0 { return None; }
    if waterproofing_sd >= of(limit, "roof-above-structure.waterproofing.sd-min") { return Some(true); }
    (insulation_sd.is_finite() && insulation_sd >= 0.0).then(|| insulation_sd >= of(limit, "roof-above-structure.waterproofing.tight-insulation-sd"))
}

/// 🧵 DIN 4108-3 Figures 6 and 7 roof build-up with above-rafter fibre insulation.
pub fn fibre_rafter_roof_limits(limit: Limit, figure: &str, underlay: &str, underlay_sd: f64, above_r: f64, airtight_sd: f64, cavity_m: f64, inside_r: f64, inside_sd: f64, medium_or_dark: Option<bool>) -> Option<bool> {
    let row = |key: &str| of(limit, &format!("fibre-rafter-roof.{key}"));
    let (inside_r_max, inside_sd_min) = match figure {
        "6" => (row("inside-r-max.figure-6"), row("inside-sd-min.figure-6")),
        "7" => (row("inside-r-max.figure-7"), row("inside-sd-min.figure-7")),
        _ => return None,
    };
    let valid = |value: f64| value.is_finite() && value >= 0.0;
    let underlay_limit = match underlay {
        "absent" => Some(true),
        "present" if valid(underlay_sd) => Some(underlay_sd <= row("underlay-sd-max")),
        _ => None,
    };
    let cavity = if figure == "6" { Some(true) }
        else { (cavity_m.is_finite() && cavity_m > 0.0).then(|| cavity_m <= row("cavity-max")) };
    meets_construction_criteria(&[
        underlay_limit,
        valid(above_r).then(|| above_r >= row("above-r-min")),
        valid(airtight_sd).then(|| airtight_sd <= row("airtight-sd-max")),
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
pub fn foam_rafter_roof_limits(limit: Limit, roof: FoamRafterRoof<'_>) -> [Option<bool>; 4] {
    let row = |key: &str| of(limit, &format!("roof-foam-rafter.{key}"));
    let cavity_max = match (roof.figure, roof.cavity_material) {
        (figure @ ("8" | "9" | "10"), material @ ("mineral-wool" | "wood-fibre")) => Some(row(&format!("cavity.r-max.figure-{figure}.{material}"))),
        ("8" | "9" | "10", _) => None,
        _ => return [None; 4],
    };
    let valid = |value: f64| value.is_finite() && value >= 0.0;
    let exterior = match roof.exterior_sd {
        value if !valid(value) => None,
        value if value <= row("exterior.sd-max") => Some(true),
        value if value > row("exterior.sd-max-tight") => Some(false),
        _ if valid(roof.foam_sd) => Some(roof.foam_sd >= row("exterior.tight-insulation-sd")),
        _ => None,
    };
    let thickness = valid(roof.foam_thickness).then(|| roof.foam_thickness >= row("thickness.min"));
    let cavity = cavity_max.filter(|_| valid(roof.cavity_r)).map(|limit| roof.cavity_r <= limit);
    let low_share = (0.0..=100.0).contains(&roof.cavity_r_share).then(|| roof.cavity_r_share <= row("colour.free-share-max"));
    let exposed = if roof.figure == "10" { roof.rafters_exposed } else { Some(false) };
    let colour_conditions = [roof.medium_or_dark, low_share, exposed];
    let colour = if colour_conditions.contains(&Some(true)) { Some(true) }
        else if colour_conditions.contains(&None) { None }
        else { Some(false) };
    [exterior, thickness, cavity, colour]
}

/// 🧷 Airtight-layer diffusion, room-side lining diffusion and room-side resistance for Figures 8–10.
pub fn foam_roof_diffusion_limits(limit: Limit, figure: &str, mode: &str, airtight_sd: f64, lining_sd: f64, room_share: f64) -> [Option<bool>; 3] {
    let row = |key: &str| of(limit, &format!("roof-foam-diffusion.{key}"));
    let checked = |value: f64, min: f64, max: f64| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    match figure {
        "8" if mode == "constant" => [checked(airtight_sd, row("air.sd-min.figure-8"), row("air.sd-max.figure-8")), None, None],
        "9" | "10" => [
            checked(airtight_sd, row("air.sd-min.figures-9-10"), f64::INFINITY),
            checked(lining_sd, row("lining.sd-min"), row("lining.sd-max")),
            (figure == "10" && (0.0..=100.0).contains(&room_share)).then(|| room_share <= row("share.max")),
        ],
        _ => [None; 3],
    }
}

/// 🏚️ DIN 4108-3 §5.3.2.4 timber-frame wall criteria for the documented construction.
pub fn timber_frame_wall_limits(limit: Limit, route: &str, room_airtight: Option<bool>, rain_excluded: Option<bool>, airflow_blocked: Option<bool>, insulation_r: f64, sd: f64) -> Option<bool> {
    let row = |key: &str| of(limit, &format!("timber-frame-wall.{key}"));
    let checked = |value: f64, min: f64, max: f64| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    match route {
        "infill" => meets_construction_criteria(&[room_airtight, checked(sd, row("infill.sd-min"), row("infill.sd-max"))]),
        "interior" => {
            let insulation = checked(insulation_r, 0.0, row("interior.r-max"));
            let diffusion = insulation.and_then(|_| if insulation_r <= row("interior.r-without-barrier") { Some(true) } else { checked(sd, row("interior.sd-min"), row("interior.sd-max")) });
            meets_construction_criteria(&[room_airtight, rain_excluded, airflow_blocked, insulation, diffusion])
        }
        "plastered" => meets_construction_criteria(&[room_airtight, checked(sd, 0.0, row("rendered.sd-max"))]),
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
pub fn timber_wall_layer_limits(limit: Limit, wall: TimberWallLayers<'_>) -> Option<bool> {
    let row = |key: &str| of(limit, &format!("timber-wall-layers.{key}"));
    let checked = |value: f64, min: f64, max: f64| (value.is_finite() && value >= 0.0).then_some((min..=max).contains(&value));
    let interior = checked(wall.inboard_sd, row("inboard-sd-min"), f64::INFINITY);
    let exterior = || checked(wall.outboard_sd, 0.0, row("outboard-sd-max"));
    let material = || match wall.outboard_basis {
        "diffusion-open" => exterior(),
        "documented-product" => Some(true),
        _ => None,
    };
    let finish = match wall.route {
        "cladding" => material(),
        "small-elements" => meets_construction_criteria(&[material(), checked(wall.protective_sd, 0.0, row("water-shedding-sd-max"))]),
        "etics-interior" => checked(wall.protective_sd, 0.0, row("render-sd-max")),
        "etics-both" => meets_construction_criteria(&[exterior(), checked(wall.protective_sd, 0.0, row("render-sd-max"))]),
        _ => return None,
    };
    meets_construction_criteria(&[wall.joints_protected, interior, finish])
}

/// 🏠 Table 3 and §5.3.4.2.1 limits for Figure 4 and 5 roofs.
pub fn unventilated_roof_limit(limit: Limit, outboard_sd_m: f64, inboard_sd_m: f64, inboard_fraction: f64) -> Option<bool> {
    if !outboard_sd_m.is_finite() || outboard_sd_m < 0.0
        || !inboard_sd_m.is_finite() || inboard_sd_m < 0.0
        || !(0.0..=1.0).contains(&inboard_fraction)
    {
        return None;
    }
    Some(inboard_fraction <= of(limit, "unventilated-roof.inboard-share-max") && unventilated_roof_minimum_sd(limit, outboard_sd_m)
        .is_some_and(|minimum| inboard_sd_m >= minimum))
}
