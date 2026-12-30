//! 📏️ Input bounds of the evaluation: a number the snapshot schema forbids can still reach the evaluation, because readers and mutations accept every finite number, and would then make a verification pass or disappear. Each such value fails under the label of its field.

use super::*;
use semio_s_artifact_norm_en1997_model::field_labels::named;

/// 📐️ The range the snapshot schema allows for a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Range {
    Positive,
    NotNegative,
    UpTo(f64),
    /// 0 up to a limit that does not belong to the range.
    Below(f64),
    /// Above 0 up to a limit.
    PositiveUpTo(f64),
}

impl Range {
    fn contains(self, value: f64) -> bool {
        value.is_finite()
            && match self {
                Self::Positive => value > 0.0,
                Self::NotNegative => value >= 0.0,
                Self::UpTo(limit) => (0.0..=limit).contains(&value),
                Self::Below(limit) => (0.0..limit).contains(&value),
                Self::PositiveUpTo(limit) => value > 0.0 && value <= limit,
            }
    }

    fn describe(self) -> (String, String) {
        match self {
            Self::Positive => ("greater than 0".into(), "größer als 0".into()),
            Self::NotNegative => ("at least 0".into(), "mindestens 0".into()),
            Self::UpTo(limit) => (format!("between 0 and {limit}"), format!("zwischen 0 und {}", semio_s_plugin_norm_compliance::german_number(limit))),
            Self::Below(limit) => (format!("at least 0 and below {limit}"), format!("mindestens 0 und unter {}", semio_s_plugin_norm_compliance::german_number(limit))),
            Self::PositiveUpTo(limit) => (format!("greater than 0 and at most {limit}"), format!("größer als 0 und höchstens {}", semio_s_plugin_norm_compliance::german_number(limit))),
        }
    }
}

/// 📏️ One bounded number of a document row: the schema definition and field that bound it, its value and its place.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub value: f64,
    pub range: Range,
    pub path: String,
    pub key: String,
}

/// 🗂️ The row a group of bounds belongs to, as document path and check id suffix.
struct Row<'a> {
    definition: &'static str,
    path: String,
    key: String,
    out: &'a mut Vec<InputBound>,
}

impl<'a> Row<'a> {
    fn new(definition: &'static str, path: String, key: String, out: &'a mut Vec<InputBound>) -> Self {
        Self { definition, path, key, out }
    }

    fn root(out: &'a mut Vec<InputBound>) -> Self {
        Self::new("", String::new(), "project".into(), out)
    }

    /// 🕳️ The bounds of the optional numbers that are entered.
    fn entered(self, bounds: &[(&'static str, Option<f64>, Range)]) {
        self.bounds(&bounds.iter().filter_map(|(field, value, range)| value.map(|value| (*field, value, *range))).collect::<Vec<_>>());
    }

    fn bounds(self, fields: &[(&'static str, f64, Range)]) {
        let Self { definition, path, key, out } = self;
        out.extend(fields.iter().map(|&(field, value, range)| {
            let path = if path.is_empty() { field.to_owned() } else { format!("{path}.{field}") };
            InputBound { definition, field, value, range, path, key: key.clone() }
        }));
    }
}

/// 🧾️ Every bounded number of a document.
pub fn input_bounds(doc: &En1997Snapshot) -> Vec<InputBound> {
    let mut out = Vec::new();
    Row::root(&mut out).bounds(&[
        ("investigationDepth", doc.investigation_depth, Range::NotNegative),
    ]);
    for layer in &doc.layers {
        Row::new("SoilLayer", format!("layers[id={}]", layer.id), format!("layers.{}", layer.id), &mut out).bounds(&[
            ("depthBottom", layer.depth_bottom, Range::Positive),
            ("gamma", layer.gamma, Range::Positive),
            ("oedometricModulus", layer.oedometric_modulus, Range::Positive),
            ("depthTop", layer.depth_top, Range::NotNegative),
            ("gammaPrime", layer.gamma_prime, Range::NotNegative),
            ("cohesionEffective", layer.cohesion_effective, Range::NotNegative),
            ("cohesionUndrained", layer.cohesion_undrained, Range::NotNegative),
            ("cptQc", layer.cpt_qc, Range::NotNegative),
            ("sptN", layer.spt_n, Range::NotNegative),
            ("cptNkt", layer.cpt_nkt, Range::NotNegative),
            ("phiPrimeDeg", layer.phi_prime_deg, Range::UpTo(90.0)),
            ("poissonRatio", layer.poisson_ratio, Range::UpTo(0.5)),
        ]);
    }
    for footing in &doc.footings {
        Row::new("SpreadFoundation", format!("footings[id={}]", footing.id), format!("footings.{}", footing.id), &mut out).bounds(&[
            ("width", footing.width, Range::Positive),
            ("length", footing.length, Range::Positive),
            ("settlementLimit", footing.settlement_limit, Range::Positive),
            ("embedment", footing.embedment, Range::NotNegative),
        ]);
        Row::new("SpreadFoundation", format!("footings[id={}]", footing.id), format!("footings.{}", footing.id), &mut out).entered(&[
            ("baseInterfaceFrictionDeg", footing.base_interface_friction_deg, Range::Below(90.0)),
        ]);
    }
    for pile in &doc.piles {
        Row::new("Pile", format!("piles[id={}]", pile.id), format!("piles.{}", pile.id), &mut out).bounds(&[
            ("diameter", pile.diameter, Range::Positive),
            ("length", pile.length, Range::Positive),
            ("alphaS", pile.alpha_s, Range::NotNegative),
            ("unitShaftResistance", pile.unit_shaft_resistance, Range::NotNegative),
            ("unitBaseResistance", pile.unit_base_resistance, Range::NotNegative),
            ("compressionPermanent", pile.compression_permanent, Range::NotNegative),
            ("tensionPermanent", pile.tension_permanent, Range::NotNegative),
            ("bendingStiffnessEi", pile.bending_stiffness_ei, Range::NotNegative),
            ("horizontalSubgradeModulus", pile.horizontal_subgrade_modulus, Range::NotNegative),
            ("elasticModulus", pile.elastic_modulus, Range::NotNegative),
            ("settlingThickness", pile.settling_thickness, Range::NotNegative),
            ("negativeFrictionBeta", pile.negative_friction_beta, Range::NotNegative),
            ("dynamicTestCount", pile.dynamic_test_count, Range::NotNegative),
            ("dynamicResistanceMean", pile.dynamic_resistance_mean, Range::NotNegative),
            ("dynamicResistanceMin", pile.dynamic_resistance_min, Range::NotNegative),
            ("hammerWeight", pile.hammer_weight, Range::NotNegative),
            ("dropHeight", pile.drop_height, Range::NotNegative),
            ("setPerBlow", pile.set_per_blow, Range::NotNegative),
            ("elasticCompression", pile.elastic_compression, Range::NotNegative),
            ("hammerEfficiency", pile.hammer_efficiency, Range::NotNegative),
        ]);
        Row::new("Pile", format!("piles[id={}]", pile.id), format!("piles.{}", pile.id), &mut out).entered(&[
            ("shaftMobilisationSettlement", pile.shaft_mobilisation_settlement, Range::Positive),
        ]);
        for action in &pile.variable_actions {
            Row::new("PileVariableAction", format!("piles[id={}].variableActions[id={}]", pile.id, action.id), format!("piles.{}.variableActions.{}", pile.id, action.id), &mut out).bounds(&[
                ("compression", action.compression, Range::NotNegative),
                ("tension", action.tension, Range::NotNegative),
            ]);
        }
        for profile in &pile.test_profiles {
            Row::new("PileTestProfile", format!("piles[id={}].testProfiles[id={}]", pile.id, profile.id), format!("piles.{}.testProfiles.{}", pile.id, profile.id), &mut out).bounds(&[
                ("shaftResistance", profile.shaft_resistance, Range::NotNegative),
                ("baseResistance", profile.base_resistance, Range::NotNegative),
            ]);
        }
    }
    for wall in &doc.retaining_walls {
        Row::new("RetainingWall", format!("retainingWalls[id={}]", wall.id), format!("retainingWalls.{}", wall.id), &mut out).bounds(&[
            ("height", wall.height, Range::Positive),
            ("baseWidth", wall.base_width, Range::Positive),
            ("stemThickness", wall.stem_thickness, Range::Positive),
            ("backfillGamma", wall.backfill_gamma, Range::Positive),
            ("concreteGamma", wall.concrete_gamma, Range::Positive),
            ("embedment", wall.embedment, Range::NotNegative),
            ("ocr", wall.ocr, Range::NotNegative),
            ("surcharge", wall.surcharge, Range::NotNegative),
            ("seismicKh", wall.seismic_kh, Range::NotNegative),
            ("reinforcementSpacing", wall.reinforcement_spacing, Range::NotNegative),
            ("reinforcementWidth", wall.reinforcement_width, Range::NotNegative),
            ("reinforcementFriction", wall.reinforcement_friction, Range::NotNegative),
            ("backfillPhiDeg", wall.backfill_phi_deg, Range::UpTo(90.0)),
            ("wallFrictionDeg", wall.wall_friction_deg, Range::UpTo(90.0)),
        ]);
        Row::new("RetainingWall", format!("retainingWalls[id={}]", wall.id), format!("retainingWalls.{}", wall.id), &mut out).entered(&[
            ("backfillSlopeDeg", wall.backfill_slope_deg, Range::Below(90.0)),
            ("backBatterDeg", wall.back_batter_deg, Range::Below(45.0)),
            ("baseFrictionDeg", wall.base_friction_deg, Range::Below(90.0)),
            ("backfillSaturatedGamma", wall.backfill_saturated_gamma, Range::Positive),
            ("weightArm", wall.weight_arm, Range::NotNegative),
        ]);
    }
    for slope in &doc.slopes {
        Row::new("Slope", format!("slopes[id={}]", slope.id), format!("slopes.{}", slope.id), &mut out).bounds(&[
            ("height", slope.height, Range::Positive),
            ("length", slope.length, Range::NotNegative),
            ("circleRadius", slope.circle_radius, Range::NotNegative),
            ("width", slope.width, Range::NotNegative),
            ("angleDeg", slope.angle_deg, Range::UpTo(90.0)),
        ]);
        Row::new("Slope", format!("slopes[id={}]", slope.id), format!("slopes.{}", slope.id), &mut out).entered(&[
            ("crestLoad", slope.crest_load, Range::NotNegative),
        ]);
    }
    for case in &doc.uplift_cases {
        Row::new("UpliftCase", format!("upliftCases[id={}]", case.id), format!("upliftCases.{}", case.id), &mut out).bounds(&[
            ("permanentStabilizing", case.permanent_stabilizing, Range::NotNegative),
            ("permanentDestabilizing", case.permanent_destabilizing, Range::NotNegative),
            ("porePressure", case.pore_pressure, Range::NotNegative),
            ("totalStress", case.total_stress, Range::NotNegative),
        ]);
    }
    for anchor in &doc.anchors {
        Row::new("Anchor", format!("anchors[id={}]", anchor.id), format!("anchors.{}", anchor.id), &mut out).bounds(&[
            ("headDepth", anchor.head_depth, Range::NotNegative),
            ("freeLength", anchor.free_length, Range::NotNegative),
            ("fixedLength", anchor.fixed_length, Range::NotNegative),
            ("fixedDiameter", anchor.fixed_diameter, Range::NotNegative),
            ("bondStress", anchor.bond_stress, Range::NotNegative),
            ("designForce", anchor.design_force, Range::NotNegative),
            ("tendonYieldForce", anchor.tendon_yield_force, Range::NotNegative),
            ("minFreeLength", anchor.min_free_length, Range::NotNegative),
            ("testFactor", anchor.test_factor, Range::NotNegative),
        ]);
        Row::new("Anchor", format!("anchors[id={}]", anchor.id), format!("anchors.{}", anchor.id), &mut out).entered(&[
            ("spacing", anchor.spacing, Range::Positive),
        ]);
        for test in &anchor.tests {
            Row::new("AnchorTest", format!("anchors[id={}].tests[id={}]", anchor.id, test.id), format!("anchors.{}.tests.{}", anchor.id, test.id), &mut out).bounds(&[
                ("pullOutResistance", test.pull_out_resistance, Range::NotNegative),
            ]);
        }
    }
    for wall in &doc.embedded_walls {
        Row::new("EmbeddedWall", format!("embeddedWalls[id={}]", wall.id), format!("embeddedWalls.{}", wall.id), &mut out).bounds(&[
            ("retainedHeight", wall.retained_height, Range::Positive),
            ("thickness", wall.thickness, Range::Positive),
            ("backfillGamma", wall.backfill_gamma, Range::Positive),
            ("embedment", wall.embedment, Range::NotNegative),
            ("propDepth", wall.prop_depth, Range::NotNegative),
            ("surcharge", wall.surcharge, Range::NotNegative),
            ("undrainedStrength", wall.undrained_strength, Range::NotNegative),
            ("phiDeg", wall.phi_deg, Range::UpTo(90.0)),
            ("deltaActiveDeg", wall.delta_active_deg, Range::UpTo(90.0)),
            ("deltaPassiveDeg", wall.delta_passive_deg, Range::UpTo(90.0)),
        ]);
        Row::new("EmbeddedWall", format!("embeddedWalls[id={}]", wall.id), format!("embeddedWalls.{}", wall.id), &mut out).entered(&[
            ("passiveMobilisation", wall.passive_mobilisation, Range::PositiveUpTo(1.0)),
        ]);
    }
    for group in &doc.pile_groups {
        Row::new("PileGroup", format!("pileGroups[id={}]", group.id), format!("pileGroups.{}", group.id), &mut out).bounds(&[
            ("spacing", group.spacing, Range::NotNegative),
            ("singleResistance", group.single_resistance, Range::NotNegative),
            ("shaftCohesionSum", group.shaft_cohesion_sum, Range::NotNegative),
            ("baseCohesion", group.base_cohesion, Range::NotNegative),
        ]);
        Row::new("PileGroup", format!("pileGroups[id={}]", group.id), format!("pileGroups.{}", group.id), &mut out).entered(&[
            ("blockBearingFactor", group.block_bearing_factor, Range::Positive),
        ]);
    }
    for test in &doc.lab_tests {
        Row::new("LabTest", format!("labTests[id={}]", test.id), format!("labTests.{}", test.id), &mut out).bounds(&[
            ("voidRatio", test.void_ratio, Range::NotNegative),
            ("preloadStress", test.preload_stress, Range::NotNegative),
            ("drainageHeight", test.drainage_height, Range::NotNegative),
            ("consolidationTime", test.consolidation_time, Range::NotNegative),
            ("compressionIndex", test.compression_index, Range::NotNegative),
            ("swellingIndex", test.swelling_index, Range::NotNegative),
            ("secondaryCompressionIndex", test.secondary_compression_index, Range::NotNegative),
            ("designLife", test.design_life, Range::NotNegative),
        ]);
        for point in &test.points {
            Row::new("LabPoint", format!("labTests[id={}].points[id={}]", test.id, point.id), format!("labTests.{}.points.{}", test.id, point.id), &mut out).bounds(&[
                ("normalStress", point.normal_stress, Range::NotNegative),
            ]);
        }
    }
    for water in &doc.layer_waters {
        Row::new("LayerWater", format!("layerWaters[id={}]", water.id), format!("layerWaters.{}", water.id), &mut out).bounds(&[
            ("permeability", water.permeability, Range::NotNegative),
            ("flowLength", water.flow_length, Range::NotNegative),
            ("wellRadius", water.well_radius, Range::NotNegative),
            ("wellWaterDepth", water.well_water_depth, Range::NotNegative),
            ("influenceRadius", water.influence_radius, Range::NotNegative),
            ("wellCapacity", water.well_capacity, Range::NotNegative),
        ]);
    }
    for investigation in &doc.investigations {
        Row::new("Investigation", format!("investigations[id={}]", investigation.id), format!("investigations.{}", investigation.id), &mut out).bounds(&[
            ("depth", investigation.depth, Range::NotNegative),
        ]);
        for reading in &investigation.readings {
            Row::new("InvestigationReading", format!("investigations[id={}].readings[id={}]", investigation.id, reading.id), format!("investigations.{}.readings.{}", investigation.id, reading.id), &mut out).bounds(&[
                ("depth", reading.depth, Range::NotNegative),
            ]);
        }
    }
    out
}

/// 🚫️ One failure per number outside its bounds, `en1997.input.<field>.<row>`, with the field to correct (EN 1997-1 2.4.3).
pub fn push_bound_failures(report: &mut CheckReport, doc: &En1997Snapshot) {
    for bound in input_bounds(doc).into_iter().filter(|bound| !bound.range.contains(bound.value)) {
        let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        let (en, de) = bound.range.describe();
        let (name_en, name_de) = named(&bound.path);
        let row = missing_inputs::row_words(&bound.path);
        let subject = subject_entity(&bound.key, &bound.path, name_en, name_de);
        report.push(
            CheckResult::assess(format!("{}{}.{}", missing_inputs::INPUT, bound.field, bound.key), "EN 1997-1", ClauseId::new("EN 1997-1", "2", "2.4.3"), subject.clone(), loc("Input within its bounds", "Eingabe innerhalb ihrer Grenzen"))
                .evidence_only(CheckStatus::Fail)
                .annex(doc.annex)
                .explanation(loc(&format!("{name_en}{row} = {} is not {en}, so no result that uses it holds.", bound.value), &format!("{name_de}{row} = {} ist nicht {de}, daher gilt kein Ergebnis, das den Wert verwendet.", semio_s_plugin_norm_compliance::german_number(bound.value))))
                .remedy(Remedy::advisory(subject, loc(&format!("Enter: {name_en}, {en}."), &format!("Eingeben: {name_de}, {de}."))))
                .build(),
        );
    }
}
