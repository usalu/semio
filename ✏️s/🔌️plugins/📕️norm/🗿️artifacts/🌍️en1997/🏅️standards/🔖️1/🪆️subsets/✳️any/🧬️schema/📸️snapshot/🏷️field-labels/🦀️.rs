//! 🏷️ The labels of the document fields and their choices: what the properties window offers for a stored value and what every sentence calls it, in English and German.

use super::*;
use semio_s_plugin_norm_app_surface_live_core::{FieldRange, FieldSpec, NormFieldChoice, UnitId};

const fn choice(value: &'static str, label_en: &'static str, label_de: &'static str) -> NormFieldChoice {
    NormFieldChoice { value, label_en, label_de }
}

pub const TENDON: &[NormFieldChoice] = &[
    choice("strand", "Strand tendon", "Litzenanker"),
    choice("bar", "Bar tendon", "Stabanker"),
];
pub const EMBEDDED_WALL_KIND: &[NormFieldChoice] = &[
    choice("freeEarth", "Free earth support", "Freie Auflagerung"),
    choice("cantilever", "Cantilever (fixed in the ground)", "Einspannung im Boden"),
];
pub const LAB_TEST_KIND: &[NormFieldChoice] = &[
    choice("oedometer", "Oedometer test", "Ödometerversuch"),
    choice("triaxial", "Triaxial test", "Triaxialversuch"),
    choice("directShear", "Direct shear test", "Rahmenscherversuch"),
];
pub const PILE_CONCRETE: &[NormFieldChoice] = &[
    choice("notGiven", "Not given (explicit modulus or none)", "Nicht angegeben (expliziter Modul oder keiner)"),
    choice("c1215", "C12/15", "C12/15"),
    choice("c1620", "C16/20", "C16/20"),
    choice("c2025", "C20/25", "C20/25"),
    choice("c2530", "C25/30", "C25/30"),
    choice("c3037", "C30/37", "C30/37"),
    choice("c3545", "C35/45", "C35/45"),
    choice("c4050", "C40/50", "C40/50"),
    choice("c4555", "C45/55", "C45/55"),
    choice("c5060", "C50/60", "C50/60"),
];
pub const ANNEX: &[NormFieldChoice] = &[
    choice("En", "EN (CEN)", "EN (CEN)"),
    choice("De", "Germany (DIN)", "Deutschland (DIN)"),
];
pub const SITUATION: &[NormFieldChoice] = &[
    choice("persistent", "Persistent (BS-P)", "Ständig (BS-P)"),
    choice("transient", "Transient (BS-T)", "Vorübergehend (BS-T)"),
    choice("accidental", "Accidental (BS-A)", "Außergewöhnlich (BS-A)"),
];
pub const ACTION_CATEGORY: &[NormFieldChoice] = &[
    choice("residential", "Residential (category A)", "Wohnflächen (Kategorie A)"),
    choice("office", "Offices (category B)", "Büroflächen (Kategorie B)"),
    choice("congregation", "Congregation areas (category C)", "Versammlungsräume (Kategorie C)"),
    choice("retail", "Shopping areas (category D)", "Verkaufsräume (Kategorie D)"),
    choice("storage", "Storage (category E)", "Lagerräume (Kategorie E)"),
    choice("trafficLight", "Traffic up to 30 kN (category F)", "Verkehrsflächen bis 30 kN (Kategorie F)"),
    choice("trafficHeavy", "Traffic 30 to 160 kN (category G)", "Verkehrsflächen 30 bis 160 kN (Kategorie G)"),
    choice("roof", "Roofs (category H)", "Dächer (Kategorie H)"),
    choice("snow", "Snow, site up to 1000 m", "Schnee, Orte bis 1000 m"),
    choice("snowHigh", "Snow, site above 1000 m", "Schnee, Orte über 1000 m"),
    choice("wind", "Wind on buildings", "Wind auf Gebäude"),
    choice("temperature", "Temperature in buildings", "Temperatur in Gebäuden"),
    choice("roadTraffic", "Road bridge traffic (gr1a tandem system)", "Straßenbrückenverkehr (gr1a Doppelachse)"),
    choice("footbridgeCrowd", "Footbridge crowd (gr1)", "Fußgängerbrücke, Menschenansammlung (gr1)"),
    choice("railTraffic", "Rail bridge traffic (LM71, SW/0)", "Eisenbahnbrückenverkehr (LM71, SW/0)"),
    choice("windBridge", "Wind on bridges", "Wind auf Brücken"),
    choice("temperatureBridge", "Temperature in bridges", "Temperatur in Brücken"),
    choice("other", "Other variable action", "Sonstige veränderliche Einwirkung"),
];
pub const APPROACH: &[NormFieldChoice] = &[
    choice("da1Str", "DA1 Combination 1 (STR)", "DA1 Kombination 1 (STR)"),
    choice("da1Geo", "DA1 Combination 2 (GEO)", "DA1 Kombination 2 (GEO)"),
    choice("da2", "DA2 (A1 + M1 + R2)", "DA2 (A1 + M1 + R2)"),
    choice("da2Star", "DA2* (effects factored)", "DA2* (Beanspruchungen faktorisiert)"),
    choice("da3", "DA3 (A1/A2 + M2 + R3)", "DA3 (A1/A2 + M2 + R3)"),
    choice("geo3", "GEO-3 / GZ 1C (A2 + M2 + R3)", "GEO-3 / GZ 1C (A2 + M2 + R3)"),
];
pub const PILE_TYPE: &[NormFieldChoice] = &[
    choice("bored", "Bored pile", "Bohrpfahl"),
    choice("driven", "Driven pile", "Rammpfahl"),
    choice("cfa", "CFA pile", "Schneckenortbetonpfahl (CFA)"),
];
pub const EP_MODE: &[NormFieldChoice] = &[
    choice("active", "Active (Rankine/Coulomb)", "Aktiv (Rankine/Coulomb)"),
    choice("atRest", "At rest (Jáky K₀)", "Ruhe (Jáky K₀)"),
    choice("increasedActive", "Increased active (DIN 4085)", "Erhöht aktiv (DIN 4085)"),
];
pub const PRECAUTION_CONCLUSION: &[NormFieldChoice] = &[
    choice("notAssessed", "Not assessed", "Nicht beurteilt"),
    choice("adequate", "Adequate", "Geeignet"),
    choice("inadequate", "Inadequate", "Nicht geeignet"),
];
pub const WALL_MOVE: &[NormFieldChoice] = &[
    choice("free", "Free (cantilever, sufficient displacement)", "Frei (Kragarm, ausreichende Verschiebung)"),
    choice("rigid", "Rigid (little displacement)", "Starr (geringe Verschiebung)"),
    choice("propped", "Propped / supported", "Gestützt"),
];
pub const SOIL: &[NormFieldChoice] = &[
    choice("sand", "Sand", "Sand"),
    choice("gravel", "Gravel", "Kies"),
    choice("clay", "Clay", "Ton"),
    choice("silt", "Silt", "Schluff"),
    choice("fill", "Fill", "Auffüllung"),
];
pub const INVESTIGATION_KIND: &[NormFieldChoice] = &[
    choice("borehole", "Borehole", "Bohrung"),
    choice("cpt", "Cone penetration test (CPT)", "Drucksondierung (CPT)"),
    choice("spt", "Standard penetration test (SPT)", "Rammsondierung (SPT)"),
];
pub const CHARACTERISTIC_PARAMETER: &[NormFieldChoice] = &[
    choice("undrainedStrength", "Undrained shear strength c_u", "Undränierte Scherfestigkeit c_u"),
    choice("frictionAngle", "Friction angle φ′", "Reibungswinkel φ′"),
];
pub const PARAMETER_BASIS: &[NormFieldChoice] = &[
    choice("declared", "Declared on the layer", "Auf der Schicht angegeben"),
    choice("derived", "Derived from investigations", "Aus Erkundungen abgeleitet"),
];

/// 🗨️ What a reader sees of the field at `path`, in English and German: the label of the editor without its closing remark such as "(0 = none)", whichever row the path selects.
pub fn named(path: &str) -> (&'static str, &'static str) {
    let mut pattern = String::with_capacity(path.len());
    let mut within = false;
    for letter in path.chars() {
        within &= letter != ']';
        if !within {
            pattern.push(letter);
        }
        within |= letter == '[';
    }
    let plain = |label: &'static str| label.split_once(" (").filter(|_| label.ends_with(')')).map_or(label, |(name, _)| name);
    field_table().iter().find(|(known, _)| *known == pattern).map_or(("This entry", "Diese Eingabe"), |(_, spec)| (plain(spec.label.en), plain(spec.label.de)))
}

/// 🏷️ The FieldSpec rows of the document fields, design-case inputs excepted.
pub fn field_table() -> &'static [(&'static str, FieldSpec)] {
    const fn ranged(spec: FieldSpec, min: f64, max: f64) -> FieldSpec {
        FieldSpec { range: Some(FieldRange::new(min, max)), ..spec }
    }

    const TABLE: &[(&str, FieldSpec)] = &[
        ("structureId", FieldSpec::new("Structure ID", "Bauwerks-ID")),
        ("geotechnicalCategory", FieldSpec::new("Geotechnical category", "Geotechnische Kategorie")),
        ("designSituation", FieldSpec::choice("Design situation (DIN 1054)", "Bemessungssituation (DIN 1054)", SITUATION)),
        ("designApproach", FieldSpec::choice("Design approach", "Nachweisverfahren", APPROACH)),
        ("annex", FieldSpec::choice("National annex", "Nationaler Anhang", ANNEX)),
        ("groundwaterLevel", FieldSpec::quantity("Groundwater level", "Grundwasserstand", UnitId::Metre)),
        ("investigationDepth", FieldSpec::quantity("Investigation depth", "Aufschlusstiefe", UnitId::Metre)),
        ("layers", FieldSpec::new("Soil layers", "Bodenschichten")),
        ("layers[].id", FieldSpec::new("Layer ID", "Schicht-ID")),
        ("layers[].soilType", FieldSpec::choice("Soil type", "Bodenart", SOIL)),
        ("layers[].depthTop", FieldSpec::quantity("Depth top", "Tiefe oben", UnitId::Metre)),
        ("layers[].depthBottom", FieldSpec::quantity("Depth bottom", "Tiefe unten", UnitId::Metre)),
        ("layers[].gamma", FieldSpec::quantity("Unit weight γ", "Wichte γ", UnitId::NewtonPerCubicMetre)),
        ("layers[].gammaPrime", FieldSpec::quantity("Submerged unit weight γ′", "Wichte unter Auftrieb γ′", UnitId::NewtonPerCubicMetre)),
        ("layers[].phiPrimeDeg", FieldSpec::quantity("Friction angle φ′", "Reibungswinkel φ′", UnitId::Degree)),
        ("layers[].cohesionEffective", FieldSpec::quantity("Effective cohesion c′", "Effektive Kohäsion c′", UnitId::Pascal)),
        ("layers[].cohesionUndrained", FieldSpec::quantity("Undrained cohesion c_u", "Undränierte Kohäsion c_u", UnitId::Pascal)),
        ("layers[].oedometricModulus", FieldSpec::quantity("Oedometric modulus E_oed", "Steifemodul E_s / E_oed", UnitId::Pascal)),
        ("layers[].poissonRatio", FieldSpec::new("Poisson ratio ν", "Querdehnzahl ν")),
        ("layers[].cptQc", FieldSpec::quantity("CPT tip resistance q_c", "CPT-Spitzenwiderstand q_c", UnitId::Pascal)),
        ("layers[].sptN", FieldSpec::new("SPT blow count N", "SPT-Schlagzahl N")),
        ("layers[].cptNkt", ranged(FieldSpec::new("Cone factor N_kt (0 = not given)", "Kegelfaktor N_kt (0 = nicht angegeben)"), 0.0, 30.0)),
        ("footings", FieldSpec::new("Spread foundations", "Flachgründungen")),
        ("footings[].id", FieldSpec::new("Footing ID", "Fundament-ID")),
        ("footings[].width", FieldSpec::quantity("Width B", "Breite B", UnitId::Metre)),
        ("footings[].length", FieldSpec::quantity("Length L", "Länge L", UnitId::Metre)),
        ("footings[].embedment", FieldSpec::quantity("Embedment D_f", "Einbindetiefe D_f", UnitId::Metre)),
        ("footings[].baseInterfaceFrictionDeg", FieldSpec::quantity("Characteristic base interface friction angle", "Charakteristischer Sohlenreibungswinkel", UnitId::Degree)),
        ("retainingWalls[].backfillSlopeDeg", FieldSpec::quantity("Slope of the ground behind the wall β (empty = not known)", "Neigung des Geländes hinter der Wand β (leer = nicht bekannt)", UnitId::Degree)),
        ("retainingWalls[].backBatterDeg", FieldSpec::quantity("Batter of the wall back α (empty = not known)", "Neigung der Wandrückseite α (leer = nicht bekannt)", UnitId::Degree)),
        ("retainingWalls[].baseFrictionDeg", FieldSpec::quantity("Friction angle of the ground under the base (empty = not known)", "Reibungswinkel des Bodens unter der Sohle (leer = nicht bekannt)", UnitId::Degree)),
        ("retainingWalls[].backfillSaturatedGamma", FieldSpec::quantity("Saturated unit weight of the backfill (empty = not known)", "Wichte der gesättigten Hinterfüllung (leer = nicht bekannt)", UnitId::NewtonPerCubicMetre)),
        ("retainingWalls[].weightArm", FieldSpec::quantity("Distance of the wall weight from the toe (empty = not known)", "Abstand der Wandlast von der Sohlvorderkante (leer = nicht bekannt)", UnitId::Metre)),
        ("slopes[].crestLoad", FieldSpec::quantity("Load on the crest (0 = none, empty = not known)", "Auflast auf der Böschungskrone (0 = keine, leer = nicht bekannt)", UnitId::Pascal)),
        ("footings[].loadCases[].horizontalPermanentLengthwise", FieldSpec::quantity("Permanent horizontal load along the length (0 = none, empty = not known)", "Ständige Horizontallast in Längsrichtung (0 = keine, leer = nicht bekannt)", UnitId::Newton)),
        ("footings[].loadCases[].momentPermanentLengthwise", FieldSpec::quantity("Permanent moment along the length (0 = none, empty = not known)", "Ständiges Moment in Längsrichtung (0 = keines, leer = nicht bekannt)", UnitId::NewtonMetre)),
        ("footings[].loadCases[].variableActions[].horizontalLengthwise", FieldSpec::quantity("Variable horizontal load along the length (0 = none, empty = not known)", "Veränderliche Horizontallast in Längsrichtung (0 = keine, leer = nicht bekannt)", UnitId::Newton)),
        ("footings[].loadCases[].variableActions[].momentLengthwise", FieldSpec::quantity("Variable moment along the length (0 = none, empty = not known)", "Veränderliches Moment in Längsrichtung (0 = keines, leer = nicht bekannt)", UnitId::NewtonMetre)),
        ("pileGroups[].blockBearingFactor", FieldSpec::quantity("Bearing factor N_c of the block base (empty = not known)", "Tragfähigkeitsbeiwert N_c der Blocksohle (leer = nicht bekannt)", UnitId::One)),
        ("piles[].shaftMobilisationSettlement", FieldSpec::quantity("Settlement that mobilises the shaft (empty = not known)", "Setzung bis zur vollen Mantelreibung (leer = nicht bekannt)", UnitId::Metre)),
        ("embeddedWalls[].passiveMobilisation", FieldSpec::quantity("Mobilised share of the passive pressure (empty = not known)", "Anteil des mobilisierten Erdwiderstands (leer = nicht bekannt)", UnitId::One)),
        ("anchors[].spacing", FieldSpec::quantity("Horizontal anchor spacing (empty = not known)", "Horizontaler Ankerabstand (leer = nicht bekannt)", UnitId::Metre)),
        ("footings[].baseInterfaceReference", FieldSpec::new("Base interface evidence reference", "Nachweisreferenz der Sohlengrenzfläche")),
        ("footings[].baseInclinationDeg", FieldSpec::quantity("Base inclination", "Sohlneigung", UnitId::Degree)),
        ("footings[].settlementLimit", FieldSpec::quantity("Settlement limit", "Setzungsgrenze", UnitId::Metre)),
        ("footings[].loadCases", FieldSpec::new("Load cases", "Lastfälle")),
        ("footings[].loadCases[].id", FieldSpec::new("Load case ID", "Lastfall-ID")),
        ("footings[].loadCases[].designSituation", FieldSpec::choice("Load-case design situation", "Lastfall-Bemessungssituation", SITUATION)),
        ("footings[].loadCases[].verticalPermanent", FieldSpec::quantity("Vertical permanent V_G including footing and soil weight", "Vertikal ständig V_G einschließlich Fundament- und Bodengewicht", UnitId::Newton)),
        ("footings[].loadCases[].horizontalPermanent", FieldSpec::quantity("Horizontal permanent H_G", "Horizontal ständig H_G", UnitId::Newton)),
        ("footings[].loadCases[].momentPermanent", FieldSpec::quantity("Moment permanent M_G", "Moment ständig M_G", UnitId::NewtonMetre)),
        ("footings[].loadCases[].precautionReference", FieldSpec::new("Precaution reference", "Nachweis besonderer Maßnahmen")),
        ("footings[].loadCases[].precautionAssessment", FieldSpec::new("Precaution assessment", "Beurteilung besonderer Maßnahmen")),
        ("footings[].loadCases[].precautionConclusion", FieldSpec::choice("Precaution conclusion", "Ergebnis besonderer Maßnahmen", PRECAUTION_CONCLUSION)),
        ("footings[].loadCases[].variableActions", FieldSpec::new("Variable actions", "Veränderliche Einwirkungen")),
        ("footings[].loadCases[].variableActions[].id", FieldSpec::new("Variable action ID", "ID der veränderlichen Einwirkung")),
        ("footings[].loadCases[].variableActions[].category", FieldSpec::choice("Action category (sets ψ0)", "Einwirkungskategorie (bestimmt ψ0)", ACTION_CATEGORY)),
        ("footings[].loadCases[].variableActions[].vertical", FieldSpec::quantity("Vertical variable V_Q", "Vertikal veränderlich V_Q", UnitId::Newton)),
        ("footings[].loadCases[].variableActions[].horizontal", FieldSpec::quantity("Horizontal variable H_Q", "Horizontal veränderlich H_Q", UnitId::Newton)),
        ("footings[].loadCases[].variableActions[].moment", FieldSpec::quantity("Moment variable M_Q", "Moment veränderlich M_Q", UnitId::NewtonMetre)),
        ("piles", FieldSpec::new("Piles", "Pfähle")),
        ("piles[].id", FieldSpec::new("Pile ID", "Pfahl-ID")),
        ("piles[].pileType", FieldSpec::choice("Pile type", "Pfahlart", PILE_TYPE)),
        ("piles[].diameter", FieldSpec::quantity("Diameter D", "Durchmesser D", UnitId::Metre)),
        ("piles[].length", FieldSpec::quantity("Length L", "Länge L", UnitId::Metre)),
        ("piles[].count", FieldSpec::new("Pile count", "Pfahlanzahl")),
        ("piles[].alphaS", FieldSpec::new("Shaft factor α_s", "Mantelfaktor α_s")),
        ("piles[].unitShaftResistance", FieldSpec::quantity("Unit shaft resistance q_s", "Mantelwiderstand q_s", UnitId::Pascal)),
        ("piles[].unitBaseResistance", FieldSpec::quantity("Unit base resistance q_b", "Spitzendruck q_b", UnitId::Pascal)),
        ("piles[].compressionPermanent", FieldSpec::quantity("Compression permanent", "Druck ständig", UnitId::Newton)),
        ("piles[].tensionPermanent", FieldSpec::quantity("Tension permanent", "Zug ständig", UnitId::Newton)),
        ("piles[].variableActions", FieldSpec::new("Variable actions", "Veränderliche Einwirkungen")),
        ("piles[].variableActions[].id", FieldSpec::new("Variable action ID", "ID der veränderlichen Einwirkung")),
        ("piles[].variableActions[].category", FieldSpec::choice("Action category (sets ψ0)", "Einwirkungskategorie (bestimmt ψ0)", ACTION_CATEGORY)),
        ("piles[].variableActions[].compression", FieldSpec::quantity("Compression variable Q_k", "Druck veränderlich Q_k", UnitId::Newton)),
        ("piles[].variableActions[].tension", FieldSpec::quantity("Tension variable Q_t,k", "Zug veränderlich Q_t,k", UnitId::Newton)),
        ("piles[].bendingStiffnessEi", FieldSpec::new("Pile bending stiffness EI [N·m²] (0 = not given)", "Pfahl-Biegesteifigkeit EI [N·m²] (0 = nicht angegeben)")),
        ("piles[].horizontalSubgradeModulus", FieldSpec::quantity("Horizontal subgrade modulus k_h (0 = not given)", "Horizontaler Bettungsmodul k_h (0 = nicht angegeben)", UnitId::NewtonPerCubicMetre)),
        ("piles[].lateralHeadLoad", FieldSpec::quantity("Lateral head load H (0 = none)", "Horizontale Kopflast H (0 = keine)", UnitId::Newton)),
        ("piles[].elasticModulus", FieldSpec::quantity("Pile material modulus E_c (0 = from the concrete class)", "Pfahl-Elastizitätsmodul E_c (0 = aus der Betonklasse)", UnitId::Pascal)),
        ("piles[].settlingThickness", FieldSpec::quantity("Settling ground thickness h₁ (0 = none)", "Setzende Bodenschicht h₁ (0 = keine)", UnitId::Metre)),
        ("piles[].negativeFrictionBeta", ranged(FieldSpec::new("Negative friction factor β (0 = 0.25)", "Faktor β der negativen Mantelreibung (0 = 0,25)"), 0.0, 2.0)),
        ("piles[].dynamicTestCount", ranged(FieldSpec::new("Dynamic tests n (0 = none)", "Dynamische Pfahltests n (0 = keine)"), 0.0, 1000.0)),
        ("piles[].dynamicResistanceMean", FieldSpec::quantity("Dynamic test mean resistance", "Mittlerer Widerstand der dynamischen Tests", UnitId::Newton)),
        ("piles[].dynamicResistanceMin", FieldSpec::quantity("Dynamic test lowest resistance", "Kleinster Widerstand der dynamischen Tests", UnitId::Newton)),
        ("piles[].hammerWeight", FieldSpec::quantity("Hammer weight W (0 = none)", "Bärgewicht W (0 = keines)", UnitId::Newton)),
        ("piles[].dropHeight", FieldSpec::quantity("Drop height h", "Fallhöhe h", UnitId::Metre)),
        ("piles[].setPerBlow", FieldSpec::quantity("Set per blow s", "Eindringung je Schlag s", UnitId::Metre)),
        ("piles[].elasticCompression", FieldSpec::quantity("Elastic compression s_e", "Elastische Zusammendrückung s_e", UnitId::Metre)),
        ("piles[].hammerEfficiency", ranged(FieldSpec::new("Hammer efficiency η_h", "Bärwirkungsgrad η_h"), 0.0, 1.0)),
        ("piles[].concreteClass", FieldSpec::choice("Concrete class of the shaft", "Betonfestigkeitsklasse des Schafts", PILE_CONCRETE)),
        ("piles[].testProfiles", FieldSpec::new("Pile test profiles", "Pfahl-Prüfprofile")),
        ("piles[].testProfiles[].id", FieldSpec::new("Test profile ID", "Prüfprofil-ID")),
        ("piles[].testProfiles[].shaftResistance", FieldSpec::quantity("Measured shaft resistance", "Gemessener Mantelwiderstand", UnitId::Newton)),
        ("piles[].testProfiles[].baseResistance", FieldSpec::quantity("Measured base resistance", "Gemessener Spitzenwiderstand", UnitId::Newton)),
        ("retainingWalls", FieldSpec::new("Retaining walls", "Stützbauwerke")),
        ("retainingWalls[].id", FieldSpec::new("Wall ID", "Wand-ID")),
        ("retainingWalls[].height", FieldSpec::quantity("Wall height from base to top", "Wandhöhe von der Sohle bis zur Krone", UnitId::Metre)),
        ("retainingWalls[].embedment", FieldSpec::quantity("Embedment", "Einbindung", UnitId::Metre)),
        ("retainingWalls[].baseWidth", FieldSpec::quantity("Base width", "Sohlbreite", UnitId::Metre)),
        ("retainingWalls[].stemThickness", FieldSpec::quantity("Stem thickness", "Schaftdicke", UnitId::Metre)),
        ("retainingWalls[].backfillPhiDeg", FieldSpec::quantity("Backfill φ′", "Hinterfüllung φ′", UnitId::Degree)),
        ("retainingWalls[].backfillGamma", FieldSpec::quantity("Backfill γ", "Hinterfüllung γ", UnitId::NewtonPerCubicMetre)),
        ("retainingWalls[].wallFrictionDeg", FieldSpec::quantity("Wall friction δ", "Wandreibung δ", UnitId::Degree)),
        ("retainingWalls[].earthPressureMode", FieldSpec::choice("Earth-pressure mode", "Erddruckansatz", EP_MODE)),
        ("retainingWalls[].wallMovement", FieldSpec::choice("Wall movement class", "Wandbewegungsklasse", WALL_MOVE)),
        ("retainingWalls[].concreteGamma", FieldSpec::quantity("Concrete unit weight γ_c", "Beton-Wichte γ_c", UnitId::NewtonPerCubicMetre)),
        ("retainingWalls[].ocr", FieldSpec::new("OCR", "OCR")),
        ("retainingWalls[].surcharge", FieldSpec::quantity("Surcharge", "Auflast", UnitId::Pascal)),
        ("retainingWalls[].verticalPermanent", FieldSpec::quantity("Vertical permanent", "Vertikal ständig", UnitId::Newton)),
        ("retainingWalls[].horizontalPermanent", FieldSpec::quantity("Horizontal permanent", "Horizontal ständig", UnitId::Newton)),
        ("retainingWalls[].seismicKh", ranged(FieldSpec::new("Seismic coefficient k_h (0 = none)", "Seismischer Beiwert k_h (0 = keiner)"), 0.0, 1.0)),
        ("retainingWalls[].seismicKv", ranged(FieldSpec::new("Seismic coefficient k_v", "Seismischer Beiwert k_v"), -1.0, 1.0)),
        ("retainingWalls[].reinforcementSpacing", FieldSpec::quantity("Reinforcement spacing S_v (0 = none)", "Bewehrungsabstand S_v (0 = unbewehrt)", UnitId::Metre)),
        ("retainingWalls[].reinforcementWidth", FieldSpec::quantity("Reinforcement width b", "Bewehrungsbreite b", UnitId::Metre)),
        ("retainingWalls[].reinforcementFriction", ranged(FieldSpec::new("Reinforcement friction F*", "Reibungsbeiwert F* der Bewehrung"), 0.0, 5.0)),
        ("slopes", FieldSpec::new("Slopes", "Böschungen")),
        ("slopes[].id", FieldSpec::new("Slope ID", "Böschungs-ID")),
        ("slopes[].angleDeg", FieldSpec::quantity("Slope angle", "Böschungswinkel", UnitId::Degree)),
        ("slopes[].height", FieldSpec::quantity("Slope height", "Böschungshöhe", UnitId::Metre)),
        ("slopes[].length", FieldSpec::quantity("Slope length", "Böschungslänge", UnitId::Metre)),
        ("slopes[].governingLayerId", FieldSpec::new("Governing layer id", "Maßgebende Schicht-Id")),
        ("slopes[].circleCentreX", FieldSpec::quantity("Slip circle centre x from crest", "Gleitkreismittelpunkt x ab Krone", UnitId::Metre)),
        ("slopes[].circleCentreZ", FieldSpec::quantity("Slip circle centre height above toe", "Gleitkreismittelpunkt Höhe über Fuß", UnitId::Metre)),
        ("slopes[].circleRadius", FieldSpec::quantity("Slip circle radius (0 = search)", "Gleitkreisradius (0 = Suche)", UnitId::Metre)),
        ("slopes[].width", FieldSpec::quantity("Slope width along its axis (0 = plane strain)", "Böschungsbreite in Achsrichtung (0 = ebener Verformungszustand)", UnitId::Metre)),
        ("upliftCases", FieldSpec::new("Uplift / heave cases", "Aufschwimmen / HYD")),
        ("upliftCases[].id", FieldSpec::new("Uplift case ID", "Aufschwimmfall-ID")),
        ("upliftCases[].permanentStabilizing", FieldSpec::quantity("Permanent stabilizing", "Ständig stabilisierend", UnitId::Newton)),
        ("upliftCases[].permanentDestabilizing", FieldSpec::quantity("Permanent destabilizing", "Ständig destabilisierend", UnitId::Newton)),
        ("upliftCases[].variableActions", FieldSpec::new("Variable actions", "Veränderliche Einwirkungen")),
        ("upliftCases[].variableActions[].id", FieldSpec::new("Variable action ID", "ID der veränderlichen Einwirkung")),
        ("upliftCases[].variableActions[].category", FieldSpec::choice("Action category (sets ψ0)", "Einwirkungskategorie (bestimmt ψ0)", ACTION_CATEGORY)),
        ("upliftCases[].variableActions[].destabilizing", FieldSpec::quantity("Variable destabilizing Q_dst,k", "Veränderlich destabilisierend Q_dst,k", UnitId::Newton)),
        ("upliftCases[].porePressure", FieldSpec::quantity("Pore pressure u", "Porenwasserdruck u", UnitId::Pascal)),
        ("upliftCases[].totalStress", FieldSpec::quantity("Total stress σ", "Totalspannung σ", UnitId::Pascal)),
        ("anchors", FieldSpec::new("Ground anchors", "Verpressanker")),
        ("anchors[].id", FieldSpec::new("Anchor ID", "Anker-ID")),
        ("anchors[].wallId", FieldSpec::new("Supported wall ID", "Gestützte Wand-ID")),
        ("anchors[].tendon", FieldSpec::choice("Tendon type", "Ankerart", TENDON)),
        ("anchors[].headDepth", ranged(FieldSpec::quantity("Anchor head depth", "Ankerkopftiefe", UnitId::Metre), 0.0, 100.0)),
        ("anchors[].inclinationDeg", ranged(FieldSpec::quantity("Anchor inclination", "Ankerneigung", UnitId::Degree), 0.0, 90.0)),
        ("anchors[].freeLength", ranged(FieldSpec::quantity("Free length", "Freie Länge", UnitId::Metre), 0.0, 100.0)),
        ("anchors[].fixedLength", ranged(FieldSpec::quantity("Fixed (bond) length", "Verankerungslänge", UnitId::Metre), 0.0, 100.0)),
        ("anchors[].fixedDiameter", ranged(FieldSpec::quantity("Grout body diameter", "Verpresskörperdurchmesser", UnitId::Metre), 0.0, 2.0)),
        ("anchors[].bondStress", ranged(FieldSpec::quantity("Ultimate skin friction τ_f", "Grenzmantelreibung τ_f", UnitId::Pascal), 0.0, 5.0e6)),
        ("anchors[].designForce", FieldSpec::quantity("Design anchor force A_d", "Bemessungsankerkraft A_d", UnitId::Newton)),
        ("anchors[].tendonYieldForce", FieldSpec::quantity("Characteristic tendon force P_t,k", "Charakteristische Zuggliedkraft P_t,k", UnitId::Newton)),
        ("anchors[].minFreeLength", ranged(FieldSpec::quantity("Minimum free length", "Mindestfreispiellänge", UnitId::Metre), 0.0, 100.0)),
        ("anchors[].testFactor", ranged(FieldSpec::new("Correlation factor ξ_a", "Korrelationsfaktor ξ_a"), 0.5, 2.0)),
        ("anchors[].tests", FieldSpec::new("Suitability tests", "Eignungsprüfungen")),
        ("anchors[].tests[].id", FieldSpec::new("Test ID", "Prüf-ID")),
        ("anchors[].tests[].pullOutResistance", FieldSpec::quantity("Pull-out resistance", "Herausziehwiderstand", UnitId::Newton)),
        ("embeddedWalls", FieldSpec::new("Embedded walls", "Eingebettete Wände")),
        ("embeddedWalls[].id", FieldSpec::new("Embedded wall ID", "Verbauwand-ID")),
        ("embeddedWalls[].kind", FieldSpec::choice("Support condition", "Auflagerbedingung", EMBEDDED_WALL_KIND)),
        ("embeddedWalls[].retainedHeight", ranged(FieldSpec::quantity("Retained height", "Geländesprung", UnitId::Metre), 0.0, 100.0)),
        ("embeddedWalls[].embedment", ranged(FieldSpec::quantity("Provided embedment", "Vorhandene Einbindetiefe", UnitId::Metre), 0.0, 100.0)),
        ("embeddedWalls[].propDepth", ranged(FieldSpec::quantity("Prop depth", "Stützentiefe", UnitId::Metre), 0.0, 100.0)),
        ("embeddedWalls[].thickness", ranged(FieldSpec::quantity("Wall thickness", "Wanddicke", UnitId::Metre), 0.0, 5.0)),
        ("embeddedWalls[].backfillGamma", FieldSpec::quantity("Backfill unit weight γ", "Wichte der Hinterfüllung γ", UnitId::NewtonPerCubicMetre)),
        ("embeddedWalls[].phiDeg", ranged(FieldSpec::quantity("Friction angle φ′", "Reibungswinkel φ′", UnitId::Degree), 0.0, 60.0)),
        ("embeddedWalls[].deltaActiveDeg", ranged(FieldSpec::quantity("Active wall friction δ_a", "Aktive Wandreibung δ_a", UnitId::Degree), -60.0, 60.0)),
        ("embeddedWalls[].deltaPassiveDeg", ranged(FieldSpec::quantity("Passive wall friction δ_p", "Passive Wandreibung δ_p", UnitId::Degree), -60.0, 60.0)),
        ("embeddedWalls[].surcharge", FieldSpec::quantity("Surcharge", "Auflast", UnitId::Pascal)),
        ("embeddedWalls[].undrainedStrength", FieldSpec::quantity("Undrained strength c_u (0 = drained)", "Undränierte Scherfestigkeit c_u (0 = dräniert)", UnitId::Pascal)),
        ("pileGroups", FieldSpec::new("Pile groups", "Pfahlgruppen")),
        ("pileGroups[].id", FieldSpec::new("Pile group ID", "Pfahlgruppen-ID")),
        ("pileGroups[].pileId", FieldSpec::new("Pile ID", "Pfahl-ID")),
        ("pileGroups[].rows", ranged(FieldSpec::new("Rows", "Reihen"), 1.0, 100.0)),
        ("pileGroups[].columns", ranged(FieldSpec::new("Columns", "Spalten"), 1.0, 100.0)),
        ("pileGroups[].spacing", ranged(FieldSpec::quantity("Pile spacing", "Pfahlabstand", UnitId::Metre), 0.0, 20.0)),
        ("pileGroups[].capVertical", FieldSpec::quantity("Design vertical cap load V_d", "Bemessungswert der Vertikallast auf der Kopfplatte V_d", UnitId::Newton)),
        ("pileGroups[].capMomentX", FieldSpec::quantity("Design cap moment M_x,d", "Bemessungsmoment der Kopfplatte M_x,d", UnitId::NewtonMetre)),
        ("pileGroups[].capMomentY", FieldSpec::quantity("Design cap moment M_y,d", "Bemessungsmoment der Kopfplatte M_y,d", UnitId::NewtonMetre)),
        ("pileGroups[].singleResistance", FieldSpec::quantity("Single pile resistance R_c,d", "Einzelpfahlwiderstand R_c,d", UnitId::Newton)),
        ("pileGroups[].shaftCohesionSum", FieldSpec::quantity("Perimeter cohesion sum Σ c_u·h", "Mantel-Kohäsionssumme Σ c_u·h", UnitId::Pascal)),
        ("pileGroups[].baseCohesion", FieldSpec::quantity("Base cohesion c_u", "Kohäsion am Fuß c_u", UnitId::Pascal)),
        ("labTests", FieldSpec::new("Laboratory tests", "Laborversuche")),
        ("labTests[].id", FieldSpec::new("Test series ID", "Versuchsreihen-ID")),
        ("labTests[].layerId", FieldSpec::new("Tested layer ID", "Geprüfte Schicht-ID")),
        ("labTests[].kind", FieldSpec::choice("Test kind", "Versuchsart", LAB_TEST_KIND)),
        ("labTests[].voidRatio", ranged(FieldSpec::new("Void ratio e", "Porenzahl e"), 0.0, 5.0)),
        ("labTests[].preloadStress", FieldSpec::quantity("Preload stress", "Vorbelastungsspannung", UnitId::Pascal)),
        ("labTests[].drainageHeight", ranged(FieldSpec::quantity("Drainage height", "Dränagehöhe", UnitId::Metre), 0.0, 1.0)),
        ("labTests[].consolidationTime", FieldSpec::quantity("Consolidation time", "Konsolidationszeit", UnitId::Second)),
        ("labTests[].compressionIndex", ranged(FieldSpec::new("Compression index C_c", "Kompressionsbeiwert C_c"), 0.0, 10.0)),
        ("labTests[].swellingIndex", ranged(FieldSpec::new("Swelling index C_s (0 = 0.1 C_c)", "Schwellbeiwert C_s (0 = 0,1 C_c)"), 0.0, 10.0)),
        ("labTests[].stressIncrement", FieldSpec::quantity("Stress increment Δσ", "Spannungszuwachs Δσ", UnitId::Pascal)),
        ("labTests[].secondaryCompressionIndex", ranged(FieldSpec::new("Secondary compression index C_α", "Sekundärkompressionsbeiwert C_α"), 0.0, 1.0)),
        ("labTests[].designLife", FieldSpec::quantity("Design life t₂", "Nutzungsdauer t₂", UnitId::Second)),
        ("labTests[].points", FieldSpec::new("Test points", "Versuchspunkte")),
        ("labTests[].points[].id", FieldSpec::new("Point ID", "Punkt-ID")),
        ("labTests[].points[].normalStress", FieldSpec::quantity("Normal stress σ", "Normalspannung σ", UnitId::Pascal)),
        ("labTests[].points[].shearStress", FieldSpec::quantity("Shear stress τ", "Schubspannung τ", UnitId::Pascal)),
        ("layerWaters", FieldSpec::new("Layer water regimes", "Schichtwasserverhältnisse")),
        ("layerWaters[].id", FieldSpec::new("Water regime ID", "Wasserregime-ID")),
        ("layerWaters[].layerId", FieldSpec::new("Layer ID", "Schicht-ID")),
        ("layerWaters[].piezometricDepth", FieldSpec::quantity("Piezometric depth", "Piezometrische Tiefe", UnitId::Metre)),
        ("layerWaters[].permeability", FieldSpec::quantity("Permeability k", "Durchlässigkeit k", UnitId::MetrePerSecond)),
        ("layerWaters[].headDifference", FieldSpec::quantity("Head difference Δh", "Potenzialdifferenz Δh", UnitId::Metre)),
        ("layerWaters[].flowLength", ranged(FieldSpec::quantity("Flow length", "Fließweglänge", UnitId::Metre), 0.0, 1000.0)),
        ("layerWaters[].wellRadius", FieldSpec::quantity("Well radius r_w (0 = no well)", "Brunnenradius r_w (0 = kein Brunnen)", UnitId::Metre)),
        ("layerWaters[].wellWaterDepth", FieldSpec::quantity("Water level in the well below ground", "Wasserspiegel im Brunnen unter Gelände", UnitId::Metre)),
        ("layerWaters[].influenceRadius", FieldSpec::quantity("Radius of influence R (0 = Sichardt)", "Reichweite R (0 = Sichardt)", UnitId::Metre)),
        ("layerWaters[].wellCapacity", FieldSpec::quantity("Well capacity", "Brunnenleistung", UnitId::CubicMetrePerSecond)),
        ("characteristicBases", FieldSpec::new("Characteristic value bases", "Grundlagen der charakteristischen Werte")),
        ("characteristicBases[].id", FieldSpec::new("Basis ID", "Grundlagen-ID")),
        ("characteristicBases[].layerId", FieldSpec::new("Layer", "Schicht")),
        ("characteristicBases[].parameter", FieldSpec::choice("Parameter", "Parameter", CHARACTERISTIC_PARAMETER)),
        ("characteristicBases[].basis", FieldSpec::choice("Basis", "Grundlage", PARAMETER_BASIS)),
        ("investigations", FieldSpec::new("Ground investigations", "Baugrunderkundungen")),
        ("investigations[].id", FieldSpec::new("Investigation ID", "Erkundungs-ID")),
        ("investigations[].positionX", FieldSpec::quantity("Position x", "Position x", UnitId::Metre)),
        ("investigations[].positionY", FieldSpec::quantity("Position y", "Position y", UnitId::Metre)),
        ("investigations[].groundLevel", FieldSpec::quantity("Ground level", "Geländehöhe", UnitId::Metre)),
        ("investigations[].depth", FieldSpec::quantity("Investigation depth", "Erkundungstiefe", UnitId::Metre)),
        ("investigations[].kind", FieldSpec::choice("Kind (borehole | cpt | spt)", "Art (borehole | cpt | spt)", INVESTIGATION_KIND)),
        ("investigations[].readings", FieldSpec::new("Readings", "Messwerte")),
        ("investigations[].readings[].id", FieldSpec::new("Reading ID", "Messwert-ID")),
        ("investigations[].readings[].depth", FieldSpec::quantity("Reading depth", "Tiefe des Messwerts", UnitId::Metre)),
        ("investigations[].readings[].measurement", FieldSpec::new("Measurement", "Messgröße")),
        ("placements", FieldSpec::new("Placements", "Platzierungen")),
        ("placements[].id", FieldSpec::new("Placed entity id", "Platzierte Element-Id")),
        ("placements[].x", FieldSpec::quantity("Placement x", "Platzierung x", UnitId::Metre)),
        ("placements[].y", FieldSpec::quantity("Placement y", "Platzierung y", UnitId::Metre)),
        ("placements[].z", FieldSpec::quantity("Placement z", "Platzierung z", UnitId::Metre)),
        ("placements[].yaw", FieldSpec::quantity("Placement yaw about Z", "Platzierung Gierwinkel um Z", UnitId::Radian)),
        ("cases", FieldSpec::new("Design cases", "Bemessungsfälle")),
        ("cases[].id", FieldSpec::new("Case id", "Fall-Id")),
        ("cases[].labelEn", FieldSpec::new("Case label (English)", "Fallbezeichnung (Englisch)")),
        ("cases[].labelDe", FieldSpec::new("Case label (German)", "Fallbezeichnung (Deutsch)")),
        ("cases[].entryId", FieldSpec::new("Catalogue entry", "Katalogeintrag")),
        ("cases[].numbers", FieldSpec::new("Case numbers", "Fallzahlen")),
        ("cases[].numbers[].id", FieldSpec::new("Number id", "Zahlen-Id")),
        ("cases[].numbers[].value", FieldSpec::new("Number value", "Zahlenwert")),
        ("cases[].texts", FieldSpec::new("Case texts", "Falltexte")),
        ("cases[].texts[].id", FieldSpec::new("Text id", "Text-Id")),
        ("cases[].texts[].value", FieldSpec::new("Text value", "Textwert")),
    ];
    TABLE
}

/// 🔎️ The row of `table` for a choice, or the value itself as its label where the table has none. The key of a design approach is written in lower case (`da1str`), its stored value is not (`da1Str`).
fn row(table: &[NormFieldChoice], value: &'static str) -> NormFieldChoice {
    table.iter().find(|row| row.value.eq_ignore_ascii_case(value)).copied().unwrap_or(choice(value, value, value))
}

/// 🗣️ An answer to a yes/no question inside a sentence, in English and German.
pub const fn yes_no(yes: bool) -> (&'static str, &'static str) {
    if yes { ("yes", "ja") } else { ("no", "nein") }
}

macro_rules! labelled {
    ($($choice:ident => $table:ident),+ $(,)?) => {
        $(impl $choice {
            /// 🏷️ The labels of the properties window for this value.
            pub fn labels(self) -> NormFieldChoice {
                row($table, self.as_str())
            }
        })+
    };
}

labelled! {
    TendonType => TENDON,
    EmbeddedWallKind => EMBEDDED_WALL_KIND,
    LabTestKind => LAB_TEST_KIND,
    SituationChoice => SITUATION,
    VariableActionCategory => ACTION_CATEGORY,
    ApproachChoice => APPROACH,
    PileType => PILE_TYPE,
    EarthPressureMode => EP_MODE,
    PrecautionConclusion => PRECAUTION_CONCLUSION,
    WallMovement => WALL_MOVE,
    SoilType => SOIL,
    InvestigationKind => INVESTIGATION_KIND,
    CharacteristicParameter => CHARACTERISTIC_PARAMETER,
    ParameterBasis => PARAMETER_BASIS,
}
