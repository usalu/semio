//! 🧾️ Bounds of the numeric entries of a masonry document, as the snapshot schema declares them (`exclusiveMinimum: 0`, `minimum: 0` and the most held edges of a wall). Only entries without a meaningful sign are bounded: an uplifting concentrated load, a suction coefficient `cPe`, eccentricities and in-plane effects keep theirs. Mutations refuse a value outside its bound; a document that already holds one fails in the evaluation.

use crate::{ConcentratedLoad, ConfinedElement, MasonryWall, ShearFlange, WallBar, WallChase, WallLintel, WallLoadCase, WallOpening, WallPier, WallPrestress, WallTie};

/// 🧱️ A wall has four edges, so at most four of them are held.
pub const MOST_SUPPORT_SIDES: f64 = 4.0;

/// 🏷️ The name the editor gives a bounded or named number, by schema definition and field, in English and German; what 0 means is left out.
const FIELD_LABELS: &[(&str, &str, &str, &str)] = &[
    ("MasonryWall", "thicknessM", "Thickness", "Dicke"),
    ("MasonryWall", "heightM", "Clear height", "Lichte Höhe"),
    ("MasonryWall", "lengthM", "Length", "Länge"),
    ("MasonryWall", "supportSides", "Supported sides", "Gehaltene Seiten"),
    ("MasonryWall", "slabBearingDepthM", "Slab bearing depth", "Deckenauflagerungstiefe"),
    ("MasonryWall", "eccentricityTopM", "Eccentricity at top", "Exzentrizität oben"),
    ("MasonryWall", "eccentricityBottomM", "Eccentricity at bottom", "Exzentrizität unten"),
    ("MasonryWall", "fBPa", "Normalized unit strength f_b", "Normierte Steindruckfestigkeit f_b"),
    ("MasonryWall", "unitLengthM", "Unit length", "Steinlänge"),
    ("MasonryWall", "unitWidthM", "Unit width", "Steinbreite"),
    ("MasonryWall", "unitHeightM", "Unit height", "Steinhöhe"),
    ("MasonryWall", "mortarStrengthPa", "Mortar strength f_m", "Mörtelfestigkeit f_m"),
    ("MasonryWall", "bedJointThicknessM", "Bed-joint thickness", "Lagerfugendicke"),
    ("MasonryWall", "asVerticalM2", "Vertical reinforcement As", "Vertikale Bewehrung As"),
    ("MasonryWall", "asHorizontalM2", "Horizontal / bed-joint reinforcement As", "Horizontale / Lagerfugenbewehrung As"),
    ("MasonryWall", "fYdPa", "Reinforcement design yield f_yd", "Bemessungsstreckgrenze f_yd"),
    ("MasonryWall", "mu", "Friction coefficient μ", "Reibungsbeiwert μ"),
    ("MasonryWall", "densityKgM3", "Masonry density", "Rohdichte Mauerwerk"),
    ("MasonryWall", "phiInfinity", "Final creep coefficient φ_∞", "Endkriechzahl φ_∞"),
    ("MasonryWall", "coverM", "Cover to reinforcement", "Betondeckung bzw. Überdeckung der Bewehrung"),
    ("MasonryWall", "deflectionLimit", "Deflection limit span/x", "Verformungsgrenze Stützweite/x"),
    ("MasonryWall", "soilHeightM", "Retained soil height", "Höhe der Anschüttung"),
    ("MasonryWall", "soilDensityKgM3", "Soil density", "Wichte des Bodens"),
    ("MasonryWall", "isothermDepthM", "Isotherm depth a_θ", "Isothermentiefe a_θ"),
    ("MasonryWall", "inPlaneShearN", "In-plane shear V_Ed", "Scheibenschub V_Ed"),
    ("MasonryWall", "inPlaneMomentNm", "In-plane moment M_Ed", "Scheibenmoment M_Ed"),
    ("MasonryWall", "diaphragmStiffnessNPerM", "Diaphragm in-plane stiffness", "Scheibensteifigkeit der Decke"),
    ("MasonryWall", "webSpacingM", "Web spacing of the shear wall", "Stegabstand der Schubwand"),
    ("WallOpening", "widthM", "Opening width", "Öffnungsbreite"),
    ("WallOpening", "heightM", "Opening height", "Öffnungshöhe"),
    ("WallOpening", "sillHeightM", "Sill height", "Brüstungshöhe"),
    ("WallOpening", "positionM", "Opening position x", "Öffnungslage x"),
    ("WallLoadCase", "gKSlabN", "Permanent slab load G_k", "Ständige Deckenlast G_k"),
    ("WallLoadCase", "qKImposedPa", "Imposed floor load q_k", "Nutzlast q_k"),
    ("WallLoadCase", "tributaryAreaM2", "Tributary area", "Einzugsfläche"),
    ("WallLoadCase", "slabSpanM", "Slab clear span", "Deckenstützweite"),
    ("WallLoadCase", "qKSnowPa", "Snow load q_k", "Schneelast q_k"),
    ("WallLoadCase", "qPWindPa", "Peak velocity pressure q_p", "Böengeschwindigkeitsdruck q_p"),
    ("WallLoadCase", "cPe", "External pressure coefficient c_pe", "Außendruckbeiwert c_pe"),
    ("WallLoadCase", "hKEarthN", "Earth pressure resultant H_k", "Erddruckresultierende H_k"),
    ("ConcentratedLoad", "forceN", "Characteristic force F_k", "Charakteristische Kraft F_k"),
    ("ConcentratedLoad", "bearingAreaM2", "Bearing area", "Aufstandsfläche"),
    ("ConcentratedLoad", "bearingLengthM", "Bearing length", "Auflagerlänge"),
    ("ConcentratedLoad", "distanceA1M", "Distance a1 to wall end", "Abstand a1 vom Wandende"),
    ("ConcentratedLoad", "positionM", "Load position x", "Lastlage x"),
    ("WallPier", "positionM", "Pier position x", "Pfeilerlage x"),
    ("WallPier", "widthM", "Pier width", "Pfeilerbreite"),
    ("WallLintel", "positionM", "Lintel position x", "Sturzlage x"),
    ("WallLintel", "spanM", "Lintel clear span", "Sturz-Lichtweite"),
    ("WallLintel", "depthM", "Lintel depth", "Sturzhöhe"),
    ("WallLintel", "bearingLengthM", "Lintel bearing length", "Sturz-Auflagerlänge"),
    ("WallTie", "positionM", "Tie position x", "Ankerlage x"),
    ("WallTie", "levelM", "Tie level y", "Ankerhöhe y"),
    ("WallTie", "capacityN", "Tie design resistance", "Bemessungswiderstand Anker"),
    ("WallPrestress", "forceN", "Initial prestressing force P0", "Anfängliche Vorspannkraft P0"),
    ("WallPrestress", "areaM2", "Tendon area A_p", "Spannstahlfläche A_p"),
    ("WallPrestress", "fPkPa", "Characteristic tendon strength f_pk", "Charakteristische Spannstahlfestigkeit f_pk"),
    ("WallPrestress", "positionM", "Tendon position x", "Spanngliedlage x"),
    ("WallPrestress", "eccentricityM", "Tendon eccentricity", "Spanngliedausmitte"),
    ("WallPrestress", "lossRatio", "Prestress loss ratio", "Spannkraftverlust"),
    ("ConfinedElement", "positionM", "Column position x", "Stützenlage x"),
    ("ConfinedElement", "widthM", "Column width", "Stützenbreite"),
    ("ConfinedElement", "depthM", "Column depth", "Stützentiefe"),
    ("ConfinedElement", "asM2", "Column reinforcement A_s", "Stützenbewehrung A_s"),
    ("ShearFlange", "lengthM", "Flange length", "Flanschlänge"),
    ("ShearFlange", "thicknessM", "Flange thickness", "Flanschdicke"),
    ("ShearFlange", "positionM", "Flange position x", "Flanschlage x"),
    ("WallBar", "diameterM", "Bar diameter", "Stabdurchmesser"),
    ("WallBar", "lengthM", "Provided bar length", "Vorhandene Stablänge"),
    ("WallBar", "spacingM", "Bar spacing", "Stababstand"),
    ("WallChase", "widthM", "Chase width", "Schlitzbreite"),
    ("WallChase", "lengthM", "Chase length", "Schlitzlänge"),
    ("WallChase", "depthM", "Chase depth", "Schlitztiefe"),
];

/// 🏷️ Every row of the label table: schema definition, field, English and German label.
pub fn field_labels() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    FIELD_LABELS
}

/// 🏷️ The English and German name of a number as the editor shows it.
pub fn field_label(definition: &str, field: &str) -> (&'static str, &'static str) {
    FIELD_LABELS.iter().find(|row| row.0 == definition && row.1 == field).map_or(("Value", "Wert"), |row| (row.2, row.3))
}

/// 🚧️ What the schema asks of a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bound {
    AboveZero,
    NotNegative,
    AtMost(f64),
}

impl Bound {
    /// 💬️ Why `value` of the row `id` lies outside the bound.
    pub fn refusal(self, definition: &str, field: &str, id: &str, value: f64) -> Option<String> {
        match self {
            Self::AboveZero => above_zero(definition, field, id, value),
            Self::NotNegative => not_negative(definition, field, id, value),
            Self::AtMost(limit) => at_most(definition, field, id, value, limit),
        }
    }
}

/// 📏️ One bounded number of a document row: the schema definition and field that bound it, the id of its row, its value and the path of its row.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub id: String,
    pub value: f64,
    pub bound: Bound,
    pub row: String,
    pub key: String,
}

impl InputBound {
    /// 🚫️ Whether the value lies outside its bound.
    pub fn violated(&self) -> bool {
        self.refusal().is_some()
    }

    /// 💬️ Why a mutation refuses the value.
    pub fn refusal(&self) -> Option<String> {
        self.bound.refusal(self.definition, self.field, &self.id, self.value)
    }
}

/// ➕️ The refusal of a value that has to be greater than 0.
pub fn above_zero(definition: &str, field: &str, id: &str, value: f64) -> Option<String> {
    (!value.is_finite() || value <= 0.0).then(|| format!("{} ({id}) must be a finite value greater than 0.", field_label(definition, field).0))
}

/// 0️⃣ The refusal of a value that has to be 0 or greater.
pub fn not_negative(definition: &str, field: &str, id: &str, value: f64) -> Option<String> {
    (!value.is_finite() || value < 0.0).then(|| format!("{} ({id}) must be a finite value of 0 or greater.", field_label(definition, field).0))
}

/// 🔝️ The refusal of a value above `limit`.
pub fn at_most(definition: &str, field: &str, id: &str, value: f64, limit: f64) -> Option<String> {
    (!value.is_finite() || value > limit).then(|| format!("{} ({id}) must be {limit} or less.", field_label(definition, field).0))
}

/// 🗂️ A document row with bounded numbers.
pub trait BoundedRow {
    const DEFINITION: &'static str;

    fn id(&self) -> &str;

    fn positive(&self) -> Vec<(&'static str, f64)>;

    fn not_negative(&self) -> Vec<(&'static str, f64)>;

    /// 🔝️ The fields with an upper limit: field, value and limit.
    fn at_most(&self) -> Vec<(&'static str, f64, f64)> {
        Vec::new()
    }

    /// 🚧️ Every bounded field of the row itself: field, value and bound.
    fn own_fields(&self) -> Vec<(&'static str, f64, Bound)> {
        let above = self.positive().into_iter().map(|(field, value)| (field, value, Bound::AboveZero));
        let zero = self.not_negative().into_iter().map(|(field, value)| (field, value, Bound::NotNegative));
        let most = self.at_most().into_iter().map(|(field, value, limit)| (field, value, Bound::AtMost(limit)));
        above.chain(zero).chain(most).collect()
    }

    /// 🧭️ The bounds of the row itself under its document path and check id suffix.
    fn own_bounds(&self, row: String, key: String) -> Vec<InputBound> {
        self.own_fields().into_iter().map(|(field, value, bound)| InputBound { definition: Self::DEFINITION, field, id: self.id().to_owned(), value, bound, row: row.clone(), key: key.clone() }).collect()
    }

    /// 🪆️ The bounds of the row and of every row it holds.
    fn bounds(&self, row: String, key: String) -> Vec<InputBound> {
        self.own_bounds(row, key)
    }

    /// ✅️ Whether every number of the row itself lies within its bound.
    fn own_sound(&self) -> bool {
        self.own_fields().into_iter().all(|(field, value, bound)| bound.refusal(Self::DEFINITION, field, self.id(), value).is_none())
    }

    /// ✅️ Whether every number of the row and of every row it holds lies within its bound; a row that is not sound is reported, never calculated or drawn.
    fn is_sound(&self) -> bool {
        self.own_sound()
    }

    /// 💬️ Why a mutation refuses to insert the row: its first number outside a bound.
    fn refusal(&self) -> Option<String> {
        self.bounds(String::new(), String::new()).iter().find_map(InputBound::refusal)
    }
}

impl BoundedRow for MasonryWall {
    const DEFINITION: &'static str = "MasonryWall";

    fn id(&self) -> &str {
        &self.id
    }

    fn positive(&self) -> Vec<(&'static str, f64)> {
        vec![
            ("thicknessM", self.thickness_m),
            ("heightM", self.height_m),
            ("lengthM", self.length_m),
            ("slabBearingDepthM", self.slab_bearing_depth_m),
            ("fBPa", self.f_b_pa),
            ("unitLengthM", self.unit_length_m),
            ("unitWidthM", self.unit_width_m),
            ("unitHeightM", self.unit_height_m),
            ("mortarStrengthPa", self.mortar_strength_pa),
            ("bedJointThicknessM", self.bed_joint_thickness_m),
            ("densityKgM3", self.density_kg_m3),
            ("deflectionLimit", self.deflection_limit),
            ("soilDensityKgM3", self.soil_density_kg_m3),
        ]
    }

    fn not_negative(&self) -> Vec<(&'static str, f64)> {
        vec![
            ("asVerticalM2", self.as_vertical_m2),
            ("asHorizontalM2", self.as_horizontal_m2),
            ("fYdPa", self.f_yd_pa),
            ("mu", self.mu),
            ("phiInfinity", self.phi_infinity),
            ("coverM", self.cover_m),
            ("soilHeightM", self.soil_height_m),
            ("isothermDepthM", self.isotherm_depth_m),
            ("diaphragmStiffnessNPerM", self.diaphragm_stiffness_n_per_m),
            ("webSpacingM", self.web_spacing_m),
        ]
    }

    fn at_most(&self) -> Vec<(&'static str, f64, f64)> {
        vec![("supportSides", f64::from(self.support_sides), MOST_SUPPORT_SIDES)]
    }

    fn bounds(&self, row: String, key: String) -> Vec<InputBound> {
        fn rows<T: BoundedRow>(items: &[T], id: fn(&T) -> &str, coll: &str, row: &str, key: &str) -> Vec<InputBound> {
            items.iter().flat_map(|item| item.bounds(format!("{row}.{coll}[id={}]", id(item)), format!("{key}.{coll}.{}", id(item)))).collect()
        }
        let mut out = self.own_bounds(row.clone(), key.clone());
        out.extend(rows(&self.load_cases, |r| r.id.as_str(), "loadCases", &row, &key));
        out.extend(rows(&self.openings, |r| r.id.as_str(), "openings", &row, &key));
        out.extend(rows(&self.piers, |r| r.id.as_str(), "piers", &row, &key));
        out.extend(rows(&self.lintels, |r| r.id.as_str(), "lintels", &row, &key));
        out.extend(rows(&self.ties, |r| r.id.as_str(), "ties", &row, &key));
        out.extend(rows(&self.prestress, |r| r.id.as_str(), "prestress", &row, &key));
        out.extend(rows(&self.confined, |r| r.id.as_str(), "confined", &row, &key));
        out.extend(rows(&self.flanges, |r| r.id.as_str(), "flanges", &row, &key));
        out.extend(rows(&self.bars, |r| r.id.as_str(), "bars", &row, &key));
        out
    }

    fn is_sound(&self) -> bool {
        fn all<T: BoundedRow>(items: &[T]) -> bool {
            items.iter().all(T::is_sound)
        }
        self.own_sound()
            && all(&self.load_cases)
            && all(&self.openings)
            && all(&self.piers)
            && all(&self.lintels)
            && all(&self.ties)
            && all(&self.prestress)
            && all(&self.confined)
            && all(&self.flanges)
            && all(&self.bars)
    }
}

impl BoundedRow for WallLoadCase {
    const DEFINITION: &'static str = "WallLoadCase";

    fn id(&self) -> &str {
        &self.id
    }

    fn positive(&self) -> Vec<(&'static str, f64)> {
        vec![("tributaryAreaM2", self.tributary_area_m2), ("slabSpanM", self.slab_span_m)]
    }

    fn not_negative(&self) -> Vec<(&'static str, f64)> {
        vec![("gKSlabN", self.g_k_slab_n), ("qKImposedPa", self.q_k_imposed_pa), ("qKSnowPa", self.q_k_snow_pa), ("qPWindPa", self.q_p_wind_pa), ("hKEarthN", self.h_k_earth_n)]
    }

    fn bounds(&self, row: String, key: String) -> Vec<InputBound> {
        let mut out = self.own_bounds(row.clone(), key.clone());
        out.extend(self.concentrated.iter().flat_map(|load| load.bounds(format!("{row}.concentrated[id={}]", load.id), format!("{key}.concentrated.{}", load.id))));
        out
    }

    fn is_sound(&self) -> bool {
        self.own_sound() && self.concentrated.iter().all(ConcentratedLoad::is_sound)
    }
}

/// 📋️ The bounded rows that hold no further rows: type, positive fields, fields of 0 or greater.
macro_rules! bounded_rows {
    ($($row:ident: [$($above:literal = $above_value:ident),*], [$($zero:literal = $zero_value:ident),*];)+) => {
        $(impl BoundedRow for $row {
            const DEFINITION: &'static str = stringify!($row);

            fn id(&self) -> &str {
                &self.id
            }

            fn positive(&self) -> Vec<(&'static str, f64)> {
                vec![$(($above, self.$above_value)),*]
            }

            fn not_negative(&self) -> Vec<(&'static str, f64)> {
                vec![$(($zero, self.$zero_value)),*]
            }
        })+
    };
}

bounded_rows! {
    ConcentratedLoad: ["bearingAreaM2" = bearing_area_m2, "bearingLengthM" = bearing_length_m], ["distanceA1M" = distance_a1_m, "positionM" = position_m];
    WallOpening: ["widthM" = width_m, "heightM" = height_m], ["sillHeightM" = sill_height_m, "positionM" = position_m];
    WallPier: ["widthM" = width_m], ["positionM" = position_m];
    WallLintel: ["spanM" = span_m, "depthM" = depth_m, "bearingLengthM" = bearing_length_m], ["positionM" = position_m];
    WallTie: [], ["capacityN" = capacity_n, "positionM" = position_m, "levelM" = level_m];
    WallPrestress: ["fPkPa" = f_pk_pa], ["areaM2" = area_m2, "lossRatio" = loss_ratio, "forceN" = force_n, "positionM" = position_m];
    ConfinedElement: ["widthM" = width_m, "depthM" = depth_m], ["asM2" = as_m2, "positionM" = position_m];
    ShearFlange: ["lengthM" = length_m, "thicknessM" = thickness_m], ["positionM" = position_m];
    WallBar: ["diameterM" = diameter_m, "lengthM" = length_m, "spacingM" = spacing_m], [];
    WallChase: ["widthM" = width_m, "lengthM" = length_m, "depthM" = depth_m], [];
}

/// 🧱️ Every bounded number of a wall and its member rows.
pub fn wall_input_bounds(wall: &MasonryWall) -> Vec<InputBound> {
    wall.bounds(format!("walls[id={}]", wall.id), wall.id.clone())
}

/// 🪚️ Every bounded number of a chase or recess.
pub fn chase_input_bounds(chase: &WallChase) -> Vec<InputBound> {
    chase.bounds(format!("chases[id={}]", chase.id), format!("chases.{}", chase.id))
}
