//! 🧩️ Process robotic machine catalog extension — contributes robotic-cell machines to `process3d-play`.

use semio_plugin::ExtensionBundle;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, MachineCatalog, MeasureRecipe, StockMaterial, ParameterUnit, PlacementQuantity, ProfileProcess, RuleOperand, RuleSeverity, StockQuantity, WorkshopMachine};
use Comparison::{AtLeast, AtMost};
use StockQuantity::{Depth, Height, MaxDimension, MinDimension, Width};

//#region 🔖️Catalog
pub struct RoboticCatalog;

type Text = (&'static str, &'static str);

/// 🔤️ Builds the bilingual catalog text from an `(en, de)` pair.
fn text(label: Text) -> CatalogText {
    CatalogText { en: label.0.into(), de: label.1.into() }
}

/// 📏️ Builds a catalog parameter with unit, range and step.
fn parameter(id: &str, label: Text, value: f64, unit: ParameterUnit, min: f64, max: f64, step: f64) -> CapabilityParameter {
    CapabilityParameter { id: id.into(), label: text(label), value, unit, min, max, step }
}

/// 📐️ Builds a length parameter in metres.
fn length(id: &str, label: Text, value: f64, min: f64, max: f64, step: f64) -> CapabilityParameter {
    parameter(id, label, value, ParameterUnit::Length, min, max, step)
}

/// 🧱️ Rule operand reading a stock dimension.
fn stock(quantity: StockQuantity) -> RuleOperand {
    RuleOperand::Stock { quantity }
}

/// 🎛️ Rule operand reading a capability parameter.
fn param(id: &str) -> RuleOperand {
    RuleOperand::Parameter { id: id.into() }
}

/// 📍️ Rule operand reading the placement edge distance.
fn edge() -> RuleOperand {
    RuleOperand::Placement { quantity: PlacementQuantity::EdgeDistance }
}

/// 🔢️ Rule operand holding a constant in SI units.
fn constant(value: f64) -> RuleOperand {
    RuleOperand::Constant { value }
}

/// ⚖️ Builds a rule holding when `left ⋚ factor·right` (margin zero).
fn rule(id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, factor: f64, severity: RuleSeverity, message: Text) -> CapabilityRule {
    CapabilityRule { id: id.into(), left, comparison, right, factor, margin: 0.0, severity, message: text(message) }
}

/// 🛑️ Blocking rule.
fn error(id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, factor: f64, message: Text) -> CapabilityRule {
    rule(id, left, comparison, right, factor, RuleSeverity::Error, message)
}

/// ⚠️ Advisory rule.
fn warning(id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, factor: f64, message: Text) -> CapabilityRule {
    rule(id, left, comparison, right, factor, RuleSeverity::Warning, message)
}

/// 🪡️ Drill slenderness: depth ≤ `warn`·radius advises, depth ≤ `fail`·radius blocks (10 and 20 diameters ⇒ 20 and 40).
fn slenderness(depth: &str, radius: &str, warn: f64, fail: f64) -> Vec<CapabilityRule> {
    vec![
        warning("slenderness", param(depth), AtMost, param(radius), warn, ("Hole depth exceeds the recommended diameter ratio; the tool may wander.", "Die Bohrtiefe überschreitet das empfohlene Durchmesserverhältnis; das Werkzeug kann verlaufen.")),
        error("slendernessLimit", param(depth), AtMost, param(radius), fail, ("Hole depth exceeds the maximum diameter ratio; the tool would deflect or break.", "Die Bohrtiefe überschreitet das maximale Durchmesserverhältnis; das Werkzeug würde ablenken oder brechen.")),
    ]
}

/// 📍️ Edge clearance of a placement relative to a parameter: blocking below `fail`·parameter, advisory below `warn`·parameter.
fn edge_clearance(reference: &str, fail: f64, warn: f64) -> Vec<CapabilityRule> {
    vec![
        error("edgeDistance", edge(), AtLeast, param(reference), fail, ("The position is too close to the stock edge and would break out.", "Die Position liegt zu nah am Werkstückrand und würde ausbrechen.")),
        warning("edgeDistanceRecommended", edge(), AtLeast, param(reference), warn, ("The position is closer to the edge than recommended.", "Die Position liegt näher am Rand als empfohlen.")),
    ]
}

/// 🛠️ Builds a capability; the machine assigns its icon.
fn capability(id: &str, label: Text, description: Text, recipe: MeasureRecipe, parameters: Vec<CapabilityParameter>, rules: Vec<CapabilityRule>, duration: (f64, f64)) -> Capability {
    Capability { id: id.into(), label: text(label), description: text(description), icon_id: String::new(), recipe, parameters, rules, duration: CapabilityDuration { setup_seconds: duration.0, seconds_per_cubic_meter: duration.1 } }
}

/// 🏭️ Builds a machine and propagates its icon to every capability.
fn machine(id: &str, label: Text, description: Text, icon: &str, capabilities: Vec<Capability>) -> WorkshopMachine {
    let capabilities = capabilities.into_iter().map(|capability| Capability { icon_id: icon.into(), ..capability }).collect();
    WorkshopMachine { id: id.into(), label: text(label), description: text(description), icon_id: icon.into(), catalog_id: None, capabilities }
}

fn s(id: &str) -> String {
    id.into()
}


const TOO_TALL: Text = ("The stock is taller than the maximum cutting depth.", "Das Werkstück ist höher als die maximale Schnitttiefe.");
const TOO_WIDE: Text = ("The stock is wider than the machine capacity.", "Das Werkstück ist breiter als die Maschinenkapazität.");
const TOO_DEEP: Text = ("The stock is deeper than the machine capacity.", "Das Werkstück ist tiefer als die Maschinenkapazität.");
const WEB: Text = ("The remaining thickness below the tool is too small.", "Die verbleibende Restdicke unter dem Werkzeug ist zu gering.");
const BLIND: Text = ("The tool would break through the underside of the stock.", "Das Werkzeug würde die Unterseite des Werkstücks durchbrechen.");
const TOO_THIN: Text = ("The stock is too thin for this operation.", "Das Werkstück ist für diesen Vorgang zu dünn.");
const BURN_THROUGH: Text = ("The stock is thinner than 1 mm and would burn through.", "Das Werkstück ist dünner als 1 mm und würde durchbrennen.");

fn reach_parameter(default: f64) -> CapabilityParameter {
    length("reach", ("Reach", "Reichweite"), default, 0.5, 3.5, 0.1)
}

fn reach_rules(cell_envelope: f64) -> Vec<CapabilityRule> {
    vec![
        error("reach", stock(MaxDimension), AtMost, param("reach"), 1.0, ("The stock is larger than the robot reach envelope.", "Das Werkstück ist größer als der Arbeitsbereich des Roboters.")),
        warning("reachRecommended", stock(MaxDimension), AtMost, param("reach"), 0.7, ("The stock extends beyond the dexterous zone of the robot; joint limits and singularities are likely.", "Das Werkstück reicht über den beweglichen Kernbereich des Roboters hinaus; Gelenkgrenzen und Singularitäten sind wahrscheinlich.")),
        error("cellEnvelope", stock(MaxDimension), AtMost, constant(cell_envelope), 1.0, ("The stock does not fit the safety fence of the robot cell.", "Das Werkstück passt nicht in die Schutzumhausung der Roboterzelle.")),
    ]
}

fn bed_parameters(width: f64, depth: f64) -> Vec<CapabilityParameter> {
    vec![length("bedWidth", ("Bed Width", "Tischbreite"), width, 0.5, 4.0, 0.1), length("bedDepth", ("Bed Depth", "Tischlänge"), depth, 0.5, 20.0, 0.5)]
}

fn bed_limits() -> Vec<CapabilityRule> {
    vec![error("bedWidth", stock(Width), AtMost, param("bedWidth"), 1.0, TOO_WIDE), error("bedDepth", stock(Depth), AtMost, param("bedDepth"), 1.0, TOO_DEEP)]
}

fn pocket_ratio(depth: &str, diameter: &str, warn: f64, fail: f64) -> Vec<CapabilityRule> {
    vec![
        warning("depthRatio", param(depth), AtMost, param(diameter), warn, ("The cut is deep relative to the cutter diameter; the tool will deflect.", "Der Schnitt ist im Verhältnis zum Fräserdurchmesser tief; das Werkzeug lenkt aus.")),
        error("depthRatioLimit", param(depth), AtMost, param(diameter), fail, ("The cut depth exceeds the maximum ratio to the cutter diameter.", "Die Schnitttiefe überschreitet das maximale Verhältnis zum Fräserdurchmesser.")),
    ]
}

/// 🦾️ Payload, tool-orientation and collision parameters every robot-carried capability shares.
fn path_parameters() -> Vec<CapabilityParameter> {
    vec![
        parameter("payloadUtilisation", ("Payload Utilization", "Nutzlastauslastung"), 0.5, ParameterUnit::Ratio, 0.05, 1.5, 0.05),
        parameter("toolTilt", ("Tool Tilt to Surface Normal", "Werkzeugneigung zur Flächennormalen"), 0.2617993877991494, ParameterUnit::Angle, 0.0, 1.5707963267948966, 0.017453292519943295),
        length("approachClearance", ("Approach Clearance", "Anfahrabstand"), 0.04, 0.01, 0.3, 0.01),
    ]
}

/// 🛤️ Path constraints: payload within the rating, wrist away from singularity and joint limits, tool clear of fixtures.
fn path_rules() -> Vec<CapabilityRule> {
    vec![
        error("payload", param("payloadUtilisation"), AtMost, constant(1.0), 1.0, ("Tool and part exceed the rated payload of the robot.", "Werkzeug und Teil überschreiten die Nennnutzlast des Roboters.")),
        warning("payloadRecommended", param("payloadUtilisation"), AtMost, constant(0.8), 1.0, ("Tool and part use more than 80 % of the rated payload; accuracy and speed drop.", "Werkzeug und Teil nutzen mehr als 80 % der Nennnutzlast; Genauigkeit und Geschwindigkeit sinken.")),
        warning("wristSingularity", param("toolTilt"), AtLeast, constant(0.08726646259971647), 1.0, ("The tool is nearly perpendicular to the wrist axis; the wrist passes through a singularity and the path jerks.", "Das Werkzeug steht fast in Richtung der Handachse; das Handgelenk durchläuft eine Singularität und die Bahn ruckelt.")),
        warning("toolTiltRecommended", param("toolTilt"), AtMost, constant(1.0471975511965976), 1.0, ("The tool tilt exceeds 60 degrees; joint limits are likely.", "Die Werkzeugneigung überschreitet 60 Grad; Gelenkgrenzen sind wahrscheinlich.")),
        error("toolTiltLimit", param("toolTilt"), AtMost, constant(1.2217304763960306), 1.0, ("The tool tilt exceeds 70 degrees; the wrist cannot reach the orientation.", "Die Werkzeugneigung überschreitet 70 Grad; das Handgelenk erreicht die Orientierung nicht.")),
        warning("approachClearanceRecommended", param("approachClearance"), AtLeast, constant(0.03), 1.0, ("The approach clearance is below 30 mm; run a collision check against the fixtures.", "Der Anfahrabstand liegt unter 30 mm; eine Kollisionsprüfung gegen die Vorrichtungen durchführen.")),
        warning("fixtureCollision", edge(), AtLeast, param("approachClearance"), 1.0, ("The position is closer to the stock edge than the approach clearance; clamps may collide with the tool.", "Die Position liegt näher am Werkstückrand als der Anfahrabstand; Spannmittel können mit dem Werkzeug kollidieren.")),
    ]
}

/// 🧷️ Adds the shared path constraints to every capability of a machine.
fn with_path_constraints(machine: WorkshopMachine) -> WorkshopMachine {
    let capabilities = machine.capabilities.into_iter().map(|capability| {
        let mut parameters = path_parameters();
        let mut rules = path_rules();
        if matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. } | MeasureRecipe::TwistDrill { .. }) {
            parameters.retain(|parameter| parameter.id != "toolTilt");
            rules.retain(|rule| !matches!(rule.id.as_str(), "wristSingularity" | "toolTiltRecommended" | "toolTiltLimit"));
        }
        Capability { parameters: [capability.parameters, parameters].concat(), rules: [capability.rules, rules].concat(), ..capability }
    }).collect();
    WorkshopMachine { capabilities, ..machine }
}

/// 🏭️ Every robotic machine with its capabilities constrained by payload, tool orientation and collision clearance.
fn machines() -> Vec<WorkshopMachine> {
    catalog_machines().into_iter().map(with_path_constraints).collect()
}

fn catalog_machines() -> Vec<WorkshopMachine> {
    vec![
        machine("sixAxisMill", ("6-Axis Robotic Mill", "6-Achs-Fräsroboter"), ("Heavy-payload industrial robot with a milling spindle for large freeform parts.", "Schwerlast-Industrieroboter mit Frässpindel für große Freiformteile."), "cpu", vec![
            capability("mill", ("Mill Pocket", "Tasche fräsen"), ("Clears a round pocket with an end mill.", "Fräst eine runde Tasche mit einem Schaftfräser aus."),
                MeasureRecipe::PocketCut { diameter: s("endmillDiameter"), depth: s("millDepth") },
                vec![length("endmillDiameter", ("End Mill Diameter", "Fräserdurchmesser"), 0.02, 0.003, 0.05, 0.001), length("millDepth", ("Mill Depth", "Frästiefe"), 0.02, 0.002, 0.1, 0.002), reach_parameter(2.8)],
                [reach_rules(4.0), vec![error("remainingThickness", stock(Height), AtLeast, param("millDepth"), 1.5, WEB)], pocket_ratio("millDepth", "endmillDiameter", 1.5, 3.0), edge_clearance("endmillDiameter", 0.5, 1.0)].concat(),
                (90.0, 8.0e6)),
            capability("bore", ("Bore", "Bohren"), ("Drills a hole at any approach angle within the reach.", "Bohrt ein Loch in beliebiger Anfahrrichtung innerhalb der Reichweite."),
                MeasureRecipe::BoreDrill { radius: s("bitRadius"), depth: s("boreDepth") },
                vec![length("bitRadius", ("Bit Radius", "Bohrerradius"), 0.01, 0.002, 0.025, 0.0005), length("boreDepth", ("Bore Depth", "Bohrtiefe"), 0.15, 0.01, 0.3, 0.01), reach_parameter(2.8)],
                [reach_rules(4.0), vec![warning("breakThrough", stock(Height), AtLeast, param("boreDepth"), 1.0, BLIND)], slenderness("boreDepth", "bitRadius", 20.0, 40.0), edge_clearance("bitRadius", 1.0, 2.5)].concat(),
                (60.0, 1.0e6)),
            capability("contourSlot", ("Contour Slot", "Konturnut"), ("Mills a slot along a straight path.", "Fräst eine Nut entlang einer geraden Bahn."),
                MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") },
                vec![length("slotWidth", ("Slot Width", "Nutbreite"), 0.012, 0.003, 0.04, 0.001), length("slotLength", ("Slot Length", "Nutlänge"), 0.4, 0.05, 1.5, 0.05), length("slotDepth", ("Slot Depth", "Nuttiefe"), 0.016, 0.002, 0.08, 0.002), reach_parameter(2.8)],
                [reach_rules(4.0), vec![error("remainingThickness", stock(Height), AtLeast, param("slotDepth"), 1.5, WEB)], pocket_ratio("slotDepth", "slotWidth", 1.5, 3.0), edge_clearance("slotLength", 0.5, 0.75)].concat(),
                (90.0, 5.0e5)),
            capability("ballMill", ("Ball Mill", "Kugelfräsen"), ("Cuts a spherical dimple with a ball-nose cutter.", "Fräst eine kugelförmige Mulde mit einem Kugelfräser."),
                MeasureRecipe::SphereCut { radius: s("ballRadius") },
                vec![length("ballRadius", ("Ball Radius", "Kugelradius"), 0.008, 0.001, 0.025, 0.001), reach_parameter(2.8)],
                [reach_rules(4.0), vec![error("remainingThickness", stock(Height), AtLeast, param("ballRadius"), 2.0, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("ballRadius"), 3.0, WEB)], edge_clearance("ballRadius", 1.0, 2.0)].concat(),
                (90.0, 2.0e7)),
        ]),
        machine("gantryCnc", ("5-Axis Gantry CNC", "5-Achs-Portalfräsmaschine"), ("Large-format gantry machine for long beams, panels and moulds.", "Großformatige Portalfräsmaschine für lange Balken, Platten und Formen."), "grid-3x3", vec![
            capability("mill", ("Mill Pocket", "Tasche fräsen"), ("Clears a pocket with an end mill.", "Fräst eine Tasche mit einem Schaftfräser aus."),
                MeasureRecipe::PocketCut { diameter: s("endmillDiameter"), depth: s("millDepth") },
                [vec![length("endmillDiameter", ("End Mill Diameter", "Fräserdurchmesser"), 0.025, 0.004, 0.063, 0.001), length("millDepth", ("Mill Depth", "Frästiefe"), 0.04, 0.002, 0.2, 0.002)], bed_parameters(3.5, 12.0)].concat(),
                [vec![error("remainingThickness", stock(Height), AtLeast, param("millDepth"), 1.5, WEB)], pocket_ratio("millDepth", "endmillDiameter", 2.0, 4.0), bed_limits(), edge_clearance("endmillDiameter", 0.5, 1.0)].concat(),
                (120.0, 3.0e6)),
            capability("saw", ("Saw Cut", "Sägeschnitt"), ("Cuts through the stock with an interpolating saw blade.", "Trennt das Werkstück mit einem interpolierenden Sägeblatt."),
                MeasureRecipe::DiscCut { diameter: s("bladeDiameter"), kerf: s("kerf"), orientation: semio_s_artifact_process_process3d_model::snapshot::DiscOrientation::EdgeOn {} },
                [vec![length("bladeDiameter", ("Blade Diameter", "Sägeblattdurchmesser"), 0.5, 0.2, 0.8, 0.01), length("kerf", ("Kerf", "Schnittfuge"), 0.005, 0.003, 0.008, 0.0005), length("sawDepth", ("Saw Depth", "Sägetiefe"), 0.19, 0.05, 0.35, 0.01)], bed_parameters(3.5, 12.0)].concat(),
                [vec![error("stockHeight", stock(Height), AtMost, param("sawDepth"), 1.0, TOO_TALL), warning("deepCut", stock(Height), AtMost, param("sawDepth"), 0.8, ("A cut near the full blade depth is slow and loads the blade heavily.", "Ein Schnitt nahe der vollen Blatttiefe ist langsam und belastet das Blatt stark.")), error("bladeReach", param("sawDepth"), AtMost, param("bladeDiameter"), 0.4, ("The cutting depth exceeds what the blade diameter can reach.", "Die Schnitttiefe übersteigt, was der Sägeblattdurchmesser erreicht."))], bed_limits()].concat(),
                (150.0, 1.0e5)),
            capability("slot", ("Slot", "Nut fräsen"), ("Mills a groove or dado along a straight path.", "Fräst eine Nut entlang einer geraden Bahn."),
                MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") },
                [vec![length("slotWidth", ("Slot Width", "Nutbreite"), 0.02, 0.005, 0.06, 0.001), length("slotLength", ("Slot Length", "Nutlänge"), 0.6, 0.05, 3.0, 0.05), length("slotDepth", ("Slot Depth", "Nuttiefe"), 0.03, 0.002, 0.15, 0.002)], bed_parameters(3.5, 12.0)].concat(),
                [vec![error("remainingThickness", stock(Height), AtLeast, param("slotDepth"), 1.5, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("slotDepth"), 2.0, WEB)], pocket_ratio("slotDepth", "slotWidth", 2.0, 4.0), bed_limits(), edge_clearance("slotLength", 0.5, 0.75)].concat(),
                (120.0, 2.0e5)),
        ]),
        machine("waterjet", ("Waterjet", "Wasserstrahlschneidanlage"), ("Abrasive waterjet that cuts any material without heat.", "Abrasiv-Wasserstrahl, der jedes Material ohne Wärmeeintrag schneidet."), "pen-tool", vec![
            capability("jetCut", ("Jet Cut", "Strahlschnitt"), ("A straight edge-start pass with the vertical abrasive mixing tube.", "Gerader Kantenstartschnitt mit senkrechtem abrasivem Mischrohr."),
                MeasureRecipe::ThroughProfile { process: ProfileProcess::AbrasiveWaterjet, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
                [vec![length("kerf", ("Kerf", "Schnittfuge"), 0.001, 0.0006, 0.002, 0.0001), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.001, 0.0005, 0.002, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.002, 0.0005, 0.006, 0.0005), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.004, 0.002, 0.006, 0.0005), length("cutLength", ("Cut Length", "Schnittlänge"), 1.5, 0.1, 3.0, 0.1), length("maxCutThickness", ("Max Cut Thickness", "Maximale Schnittdicke"), 0.2, 0.005, 0.3, 0.005)], bed_parameters(3.0, 1.5)].concat(),
                [vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), warning("qualityThickness", stock(Height), AtMost, param("maxCutThickness"), 0.5, ("Thick cuts taper and lag; reduce the feed rate.", "Dicke Schnitte werden konisch und eilen nach; den Vorschub reduzieren."))], bed_limits()].concat(),
                (60.0, 2.0e5)),
            capability("pierce", ("Pierce Hole", "Einstechloch"), ("Pierces a small hole with a low-pressure jet.", "Sticht ein kleines Loch mit niedrigem Druck ein."),
                MeasureRecipe::BoreDrill { radius: s("pierceRadius"), depth: s("pierceDepth") },
                [vec![length("pierceRadius", ("Pierce Radius", "Einstechradius"), 0.0015, 0.0005, 0.005, 0.0005), length("pierceDepth", ("Pierce Depth", "Einstechtiefe"), 0.02, 0.005, 0.2, 0.005)], bed_parameters(3.0, 1.5)].concat(),
                [vec![error("stockHeight", stock(Height), AtMost, param("pierceDepth"), 1.0, TOO_TALL)], slenderness("pierceDepth", "pierceRadius", 20.0, 40.0), bed_limits(), edge_clearance("pierceRadius", 3.0, 6.0)].concat(),
                (30.0, 4.0e6)),
        ]),
        machine("laserCutter", ("Laser Cutter", "Laserschneidanlage"), ("Flat-bed CO2 or fiber laser for sheet and thin plate.", "Flachbett-CO2- oder Faserlaser für Bleche und dünne Platten."), "scan-line", vec![
            capability("laserCut", ("Laser Cut", "Laserschnitt"), ("A straight edge-start pass with the installed vertical fiber-laser head.", "Gerader Kantenstartschnitt mit montiertem senkrechtem Faserlaserkopf."),
                MeasureRecipe::ThroughProfile { process: ProfileProcess::FiberLaser, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
                [vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0002, 0.0001, 0.001, 0.0001), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.0015, 0.0005, 0.004, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.001, 0.0003, 0.004, 0.0001), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.0025, 0.001, 0.004, 0.0001), length("cutLength", ("Cut Length", "Schnittlänge"), 1.5, 0.1, 3.0, 0.1), length("maxCutThickness", ("Max Cut Thickness", "Maximale Schnittdicke"), 0.025, 0.0005, 0.04, 0.0005)], bed_parameters(1.5, 3.0)].concat(),
                [vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), warning("qualityThickness", stock(Height), AtMost, param("maxCutThickness"), 0.6, ("The sheet exceeds the thickness for a clean, oxide-free edge.", "Das Blech überschreitet die Dicke für eine saubere, oxidfreie Kante."))], bed_limits()].concat(),
                (45.0, 4.0e6)),
            capability("laserPierce", ("Laser Pierce", "Laserlochung"), ("Burns a small round hole through thin sheet.", "Brennt ein kleines rundes Loch durch dünnes Blech."),
                MeasureRecipe::BoreDrill { radius: s("pierceRadius"), depth: s("pierceDepth") },
                [vec![length("pierceRadius", ("Pierce Radius", "Lochradius"), 0.0005, 0.0002, 0.003, 0.0001), length("pierceDepth", ("Pierce Depth", "Lochtiefe"), 0.003, 0.0005, 0.03, 0.0005)], bed_parameters(1.5, 3.0)].concat(),
                [vec![error("stockHeight", stock(Height), AtMost, param("pierceDepth"), 1.0, TOO_TALL)], slenderness("pierceDepth", "pierceRadius", 8.0, 12.0), bed_limits(), edge_clearance("pierceRadius", 5.0, 10.0)].concat(),
                (20.0, 5.0e8)),
        ]),
        machine("assembler", ("Robotic Assembler", "Montageroboter"), ("SCARA or six-axis cell that picks and places components with a parallel gripper.", "SCARA- oder Sechsachszelle, die Bauteile mit einem Parallelgreifer aufnimmt und setzt."), "component", vec![
            capability("place", ("Place Component", "Bauteil setzen"), ("Places a rectangular component onto the stock.", "Setzt ein rechteckiges Bauteil auf das Werkstück."),
                MeasureRecipe::BoxAttach { width: s("componentWidth"), depth: s("componentDepth"), height: s("componentHeight") },
                vec![length("componentWidth", ("Component Width", "Bauteilbreite"), 0.1, 0.01, 0.5, 0.01), length("componentDepth", ("Component Depth", "Bauteiltiefe"), 0.1, 0.01, 0.5, 0.01), length("componentHeight", ("Component Height", "Bauteilhöhe"), 0.1, 0.005, 0.5, 0.005), length("gripperOpening", ("Gripper Opening", "Greiferöffnung"), 0.15, 0.05, 0.4, 0.01), reach_parameter(1.3)],
                [reach_rules(3.0), vec![error("gripperWidth", param("componentWidth"), AtMost, param("gripperOpening"), 1.0, ("The component is wider than the gripper opening.", "Das Bauteil ist breiter als die Greiferöffnung.")), error("gripperDepth", param("componentDepth"), AtMost, param("gripperOpening"), 1.0, ("The component is deeper than the gripper opening.", "Das Bauteil ist tiefer als die Greiferöffnung.")), error("edgeWidth", edge(), AtLeast, param("componentWidth"), 0.5, ("The component would overhang the stock edge.", "Das Bauteil würde über den Werkstückrand ragen.")), error("edgeDepth", edge(), AtLeast, param("componentDepth"), 0.5, ("The component would overhang the stock edge.", "Das Bauteil würde über den Werkstückrand ragen.")), warning("baseSize", stock(MinDimension), AtLeast, param("componentWidth"), 1.0, ("The base is smaller than the component; it may not be supported.", "Die Basis ist kleiner als das Bauteil; es wird möglicherweise nicht gestützt."))]].concat(),
                (20.0, 1.0e4)),
            capability("placeBall", ("Place Ball", "Kugel setzen"), ("Places a bearing ball or dome plug.", "Setzt eine Lagerkugel oder einen Kuppelstopfen."),
                MeasureRecipe::SphereAttach { radius: s("ballRadius") },
                vec![length("ballRadius", ("Ball Radius", "Kugelradius"), 0.01, 0.002, 0.05, 0.001), length("gripperOpening", ("Gripper Opening", "Greiferöffnung"), 0.15, 0.05, 0.4, 0.01), reach_parameter(1.3)],
                [reach_rules(3.0), vec![error("gripperWidth", param("ballRadius"), AtMost, param("gripperOpening"), 0.5, ("The ball is larger than the gripper opening.", "Die Kugel ist größer als die Greiferöffnung."))], edge_clearance("ballRadius", 1.0, 2.0)].concat(),
                (15.0, 2.0e6)),
        ]),
        machine("screwdrivingRobot", ("Screwdriving Robot", "Schraubroboter"), ("Cobot with a torque-controlled nutrunner and screw feeder.", "Cobot mit drehmomentgesteuertem Schrauber und Schraubenzuführung."), "wrench", vec![capability(
            "driveScrew", ("Drive Screw", "Schraube eindrehen"), ("Feeds and tightens a screw to the specified torque.", "Führt eine Schraube zu und zieht sie mit dem vorgegebenen Drehmoment an."),
            MeasureRecipe::CylinderAttach { radius: s("screwRadius"), length: s("screwLength") },
            vec![length("screwRadius", ("Screw Radius", "Schraubenradius"), 0.002, 0.001, 0.006, 0.0005), length("screwLength", ("Screw Length", "Schraubenlänge"), 0.03, 0.01, 0.1, 0.002), reach_parameter(1.3)],
            [reach_rules(3.0), vec![error("tipExit", stock(Height), AtLeast, param("screwLength"), 1.0, ("The screw tip would exit the underside of the stock.", "Die Schraubenspitze würde an der Unterseite austreten.")), warning("tipExitRecommended", stock(Height), AtLeast, param("screwLength"), 1.2, ("Leave at least 20 % of reserve beyond the screw tip.", "Mindestens 20 % Reserve hinter der Schraubenspitze lassen."))], edge_clearance("screwRadius", 6.0, 10.0)].concat(),
            (10.0, 3.0e7))]),
        machine("weldingRobot", ("Welding Robot", "Schweißroboter"), ("Arc welding robot with wire feeder and seam tracking.", "Lichtbogenschweißroboter mit Drahtvorschub und Nahtverfolgung."), "combine", vec![
            capability("weldBead", ("Weld Bead", "Schweißraupe"), ("Lays a continuous weld bead along a seam.", "Legt eine durchgehende Schweißraupe entlang einer Naht."),
                MeasureRecipe::CylinderAttach { radius: s("beadRadius"), length: s("beadLength") },
                vec![length("beadRadius", ("Bead Radius", "Raupenradius"), 0.003, 0.001, 0.008, 0.0005), length("beadLength", ("Bead Length", "Raupenlänge"), 0.3, 0.02, 2.0, 0.02), reach_parameter(2.0)],
                [reach_rules(4.0), vec![error("burnThrough", stock(Height), AtLeast, constant(0.001), 1.0, BURN_THROUGH), warning("heatInput", stock(Height), AtLeast, param("beadRadius"), 0.75, ("The bead is large for this thickness; distortion is likely.", "Die Raupe ist für diese Dicke groß; Verzug ist wahrscheinlich."))], edge_clearance("beadRadius", 1.0, 2.0)].concat(),
                (60.0, 2.5e6)),
            capability("spotWeld", ("Tack Weld", "Heftpunkt"), ("Sets a small tack weld to fixture parts.", "Setzt einen kleinen Heftpunkt zum Fixieren von Teilen."),
                MeasureRecipe::SphereAttach { radius: s("spotRadius") },
                vec![length("spotRadius", ("Tack Radius", "Heftpunktradius"), 0.003, 0.001, 0.008, 0.0005), reach_parameter(2.0)],
                [reach_rules(4.0), vec![error("burnThrough", stock(Height), AtLeast, constant(0.001), 1.0, BURN_THROUGH)], edge_clearance("spotRadius", 1.0, 3.0)].concat(),
                (30.0, 2.0e8)),
        ]),
        machine("dispensingRobot", ("Dispensing Robot", "Dosierroboter"), ("Robot with a metering unit for adhesive beads and sealant dots.", "Roboter mit Dosiereinheit für Klebstoffraupen und Dichtstoffpunkte."), "pen-tool", vec![
            capability("glueBead", ("Adhesive Bead", "Klebstoffraupe"), ("Applies a continuous adhesive bead; the parts must be joined within the open time.", "Trägt eine durchgehende Klebstoffraupe auf; die Teile müssen innerhalb der offenen Zeit gefügt werden."),
                MeasureRecipe::CylinderAttach { radius: s("beadRadius"), length: s("beadLength") },
                vec![length("beadRadius", ("Bead Radius", "Raupenradius"), 0.002, 0.0005, 0.008, 0.0005), length("beadLength", ("Bead Length", "Raupenlänge"), 0.2, 0.02, 2.0, 0.02), parameter("openTime", ("Open Time", "Offene Zeit"), 900.0, ParameterUnit::Duration, 60.0, 3600.0, 30.0), reach_parameter(1.8)],
                [reach_rules(3.0), vec![error("surface", stock(Width), AtLeast, param("beadRadius"), 2.0, ("The surface is too narrow for the bead.", "Die Fläche ist für die Raupe zu schmal.")), warning("edgeDistanceRecommended", edge(), AtLeast, constant(0.01), 1.0, ("The bead starts closer than 10 mm to the edge and may squeeze out.", "Die Raupe beginnt weniger als 10 mm vom Rand entfernt und kann herausquellen."))]].concat(),
                (30.0, 6.0e6)),
            capability("glueDrop", ("Adhesive Dot", "Klebepunkt"), ("Dispenses a single dot of adhesive or sealant.", "Dosiert einen einzelnen Punkt Klebstoff oder Dichtstoff."),
                MeasureRecipe::SphereAttach { radius: s("dropRadius") },
                vec![length("dropRadius", ("Dot Radius", "Punktradius"), 0.003, 0.0005, 0.01, 0.0005), reach_parameter(1.8)],
                [reach_rules(3.0), edge_clearance("dropRadius", 1.0, 3.0)].concat(),
                (20.0, 1.0e8)),
        ]),
        machine("drillingRobot", ("Drilling Robot", "Bohrroboter"), ("Robot with a pressure-foot drilling end effector for aerospace and timber frames.", "Roboter mit Bohrendeffektor und Druckfuß für Luftfahrt und Holzrahmenbau."), "circle-dot", vec![
            capability("drill", ("Through Pilot", "Durchgangsbohrung"), ("Feeds the twist drill until the full diameter clears the far face.", "Führt den Spiralbohrer bis zum vollständigen Durchbruch."),
                MeasureRecipe::TwistDrill { radius: s("bitRadius"), point_angle: s("pointAngle"), fluted_depth: s("flutedDepth"), stroke: s("strokeDepth"), bore_depth: s("blindDepth"), remaining_web: s("remainingWeb"), clearance: s("clearance"), through: true, required_material: StockMaterial::MildSteel },
                vec![length("bitRadius", ("Bit Radius", "Bohrerradius"), 0.004, 0.001, 0.0125, 0.0005), length("strokeDepth", ("Spindle Stroke", "Spindelhub"), 0.05, 0.005, 0.15, 0.005), parameter("pointAngle", ("Included Point Angle", "Spitzenwinkel"), 2.356194490192345, ParameterUnit::Angle, 1.7453292519943295, 2.792526803190927, 0.017453292519943295), length("flutedDepth", ("Usable Flute Depth", "Nutzbare Spannutlänge"), 0.035, 0.005, 0.12, 0.001), length("blindDepth", ("Full-Diameter Depth", "Bohrtiefe bei vollem Durchmesser"), 0.012, 0.001, 0.08, 0.001), length("remainingWeb", ("Remaining Web", "Restwandstärke"), 0.002, 0.0005, 0.03, 0.0005), length("clearance", ("Breakthrough Clearance", "Durchbruchfreiraum"), 0.0005, 0.0001, 0.004, 0.0001), reach_parameter(2.2)],
                [reach_rules(4.0), vec![error("stockHeight", stock(Height), AtMost, param("strokeDepth"), 1.0, TOO_TALL)], slenderness("flutedDepth", "bitRadius", 20.0, 40.0), edge_clearance("bitRadius", 1.0, 3.0)].concat(),
                (45.0, 8.0e6)),
            capability("blindBore", ("Blind Bore", "Sackloch"), ("Drills to full diameter above a conical floor and preserves the remaining web.", "Bohrt bis zum vollen Durchmesser über einer kegelförmigen Spitze mit verbleibender Restwand."),
                MeasureRecipe::TwistDrill { radius: s("bitRadius"), point_angle: s("pointAngle"), fluted_depth: s("flutedDepth"), stroke: s("strokeDepth"), bore_depth: s("blindDepth"), remaining_web: s("remainingWeb"), clearance: s("clearance"), through: false, required_material: StockMaterial::MildSteel },
                vec![length("bitRadius", ("Bit Radius", "Bohrerradius"), 0.004, 0.001, 0.0125, 0.0005), length("strokeDepth", ("Spindle Stroke", "Spindelhub"), 0.05, 0.005, 0.15, 0.005), parameter("pointAngle", ("Included Point Angle", "Spitzenwinkel"), 2.356194490192345, ParameterUnit::Angle, 1.7453292519943295, 2.792526803190927, 0.017453292519943295), length("flutedDepth", ("Usable Flute Depth", "Nutzbare Spannutlänge"), 0.035, 0.005, 0.12, 0.001), length("blindDepth", ("Full-Diameter Depth", "Bohrtiefe bei vollem Durchmesser"), 0.012, 0.001, 0.08, 0.001), length("remainingWeb", ("Remaining Web", "Restwandstärke"), 0.002, 0.0005, 0.03, 0.0005), length("clearance", ("Breakthrough Clearance", "Durchbruchfreiraum"), 0.0005, 0.0001, 0.004, 0.0001), reach_parameter(2.2)],
                [reach_rules(4.0), slenderness("blindDepth", "bitRadius", 20.0, 40.0), edge_clearance("bitRadius", 1.0, 3.0)].concat(),
                (45.0, 8.0e6)),
            capability("countersink", ("Countersink", "Senken"), ("Cuts a flat counterbore for a screw or rivet head.", "Schneidet eine ebene Senkung für Schrauben- oder Nietköpfe."),
                MeasureRecipe::PocketCut { diameter: s("countersinkDiameter"), depth: s("countersinkDepth") },
                vec![length("countersinkDiameter", ("Countersink Diameter", "Senkdurchmesser"), 0.016, 0.006, 0.04, 0.001), length("countersinkDepth", ("Countersink Depth", "Senktiefe"), 0.004, 0.001, 0.02, 0.001), reach_parameter(2.2)],
                [reach_rules(4.0), vec![error("remainingThickness", stock(Height), AtLeast, param("countersinkDepth"), 1.5, WEB)], edge_clearance("countersinkDiameter", 0.5, 1.0)].concat(),
                (45.0, 1.0e7)),
        ]),
        machine("printingRobot", ("Additive Printing Robot", "Additiver Druckroboter"), ("Robot arm with an extruder head for large-format additive manufacturing in clay or concrete.", "Roboterarm mit Extruderkopf für großformatigen 3D-Druck in Ton oder Beton."), "layers", vec![
            capability("extrudeBead", ("Extrude Bead", "Strang extrudieren"), ("Extrudes a continuous layer bead onto the stock.", "Extrudiert einen durchgehenden Schichtstrang auf das Werkstück."),
                MeasureRecipe::CylinderAttach { radius: s("beadRadius"), length: s("beadLength") },
                vec![length("beadRadius", ("Bead Radius", "Strangradius"), 0.02, 0.005, 0.05, 0.001), length("beadLength", ("Bead Length", "Stranglänge"), 0.5, 0.05, 3.0, 0.05), reach_parameter(2.8)],
                [reach_rules(4.0), vec![error("footprint", stock(Width), AtLeast, param("beadRadius"), 2.0, ("The base is narrower than the bead.", "Die Basis ist schmaler als der Strang.")), warning("footprintRecommended", stock(Width), AtLeast, param("beadRadius"), 4.0, ("The base is narrower than two bead widths; the layer may slump.", "Die Basis ist schmaler als zwei Strangbreiten; die Schicht kann absacken."))], edge_clearance("beadRadius", 1.0, 2.0)].concat(),
                (120.0, 1.0e5)),
            capability("printBlob", ("Deposit Blob", "Materialklecks ablegen"), ("Deposits a single rounded blob, e.g. as a support node.", "Legt einen einzelnen runden Klecks ab, z. B. als Stützknoten."),
                MeasureRecipe::SphereAttach { radius: s("blobRadius") },
                vec![length("blobRadius", ("Blob Radius", "Kleckradius"), 0.02, 0.005, 0.06, 0.001), reach_parameter(2.8)],
                [reach_rules(4.0), edge_clearance("blobRadius", 1.0, 2.0)].concat(),
                (60.0, 1.0e6)),
        ]),
        machine("toolChanger", ("Automatic Tool Changer", "Automatischer Werkzeugwechsler"), ("Quick-change flange and tool rack that swaps end effectors and re-measures the tool length.", "Schnellwechselflansch und Werkzeugablage, die Endeffektoren wechseln und die Werkzeuglänge neu vermessen."), "wrench", vec![capability(
            "toolChange", ("Change Tool and Probe", "Werkzeug wechseln und antasten"), ("Docks the old tool, picks the next one and touches the stock to calibrate the tool length.", "Legt das alte Werkzeug ab, nimmt das nächste auf und tastet das Werkstück zur Kalibrierung der Werkzeuglänge an."),
            MeasureRecipe::ToolChange { tool_index: s("toolIndex"), probe_radius: s("probeRadius"), flange_offset: s("flangeOffset"), change_time: s("changeTime"), reach: s("reach") },
            vec![parameter("toolIndex", ("Rack Tool", "Ablagewerkzeug"), 2.0, ParameterUnit::Count, 1.0, 3.0, 1.0), length("probeRadius", ("Probe Tip Radius", "Tastspitzenradius"), 0.002, 0.0005, 0.005, 0.0005), length("flangeOffset", ("Flange to Probe Center", "Flansch bis Tastkugelmitte"), 0.2, 0.01, 1.0, 0.01), parameter("changeTime", ("Change Time", "Wechselzeit"), 12.0, ParameterUnit::Duration, 3.0, 60.0, 1.0), length("toolRadius", ("Tool Radius", "Werkzeugradius"), 0.05, 0.01, 0.3, 0.005), reach_parameter(2.0)],
            [reach_rules(4.0), vec![error("changeTimeLimit", param("changeTime"), AtMost, constant(30.0), 1.0, ("The coupling or lock sensor did not complete the change within 30 seconds.", "Die Kupplung oder der Verriegelungssensor hat den Wechsel nicht in 30 Sekunden abgeschlossen.")), warning("changeTimeRecommended", param("changeTime"), AtMost, constant(20.0), 1.0, ("Check rack alignment; the change is slow.", "Ausrichtung der Ablage prüfen; der Wechsel ist langsam.")), error("probeClearance", edge(), AtLeast, param("probeRadius"), 1.0, ("The probe ball overhangs the workpiece face.", "Die Tastkugel ragt über die Werkstückfläche hinaus.")), error("toolEnvelope", param("toolRadius"), AtMost, param("flangeOffset"), 0.5, ("The tool does not fit the flange envelope around the probe center.", "Das Werkzeug passt nicht in die Flanschhüllkurve um die Tastkugelmitte."))]].concat(),
            (10.0, 1.0e6))]),
        machine("palletisingRobot", ("Palletizing Robot", "Palettierroboter"), ("Robot with a layer gripper that picks parts and stacks them on a pallet.", "Roboter mit Lagengreifer, der Teile aufnimmt und auf einer Palette stapelt."), "component", vec![capability(
            "stackLayer", ("Stack Layer", "Lage stapeln"), ("Models a supported layer transfer in an assumed Cartesian cell; calibrate all fixture and payload values.", "Modelliert den Transport einer aufliegenden Lage in einer angenommenen kartesischen Zelle; Vorrichtung und Nutzlast kalibrieren."),
            MeasureRecipe::PalletizeLayer { workcell_width:s("workcellWidth"),workcell_depth:s("workcellDepth"),workcell_height:s("workcellHeight"),minimum_lift:s("minimumLift"),maximum_opening:s("maximumOpening"),jaw_thickness:s("jawThickness"),jaw_length:s("jawLength"),jaw_elevation:s("jawElevation"),jaw_height:s("jawHeight"),release_gap:s("releaseGap"),head_half_width:s("headHalfWidth"),head_half_depth:s("headHalfDepth"),head_height:s("headHeight"),head_clearance:s("headClearance"),maximum_mass:s("maximumMass"),maximum_stack:s("maximumStack"),clearance:s("clearance") },
            vec![length("workcellWidth", ("Modeled Cell Width", "Modellierte Zellenbreite"), 2.45, 1.225, 4.9, 0.0245), length("workcellDepth", ("Modeled Cell Depth", "Modellierte Zellentiefe"), 2.35, 1.175, 4.7, 0.0235), length("workcellHeight", ("Modeled Cell Height", "Modellierte Zellenhöhe"), 1.5, 0.75, 3.0, 0.015), length("minimumLift", ("Minimum Lift", "Mindesthub"), 0.1, 0.05, 0.2, 0.001), length("maximumOpening", ("Maximum Gripper Opening", "Maximale Greiferöffnung"), 0.6, 0.3, 1.2, 0.006), length("jawThickness", ("Jaw Thickness", "Backendicke"), 0.04, 0.02, 0.08, 0.0004), length("jawLength", ("Jaw Length", "Backenlänge"), 0.3, 0.15, 0.6, 0.003), length("jawElevation", ("Jaw Elevation", "Backenhöhe über Lage"), 0.03, 0.015, 0.06, 0.0003), length("jawHeight", ("Jaw Height", "Backenhöhe"), 0.11, 0.055, 0.22, 0.0011), length("releaseGap", ("Release Gap", "Freigabespalt"), 0.03, 0.015, 0.06, 0.0003), length("headHalfWidth", ("Head Half Width", "Halbe Kopfbreite"), 0.28, 0.14, 0.56, 0.0028000000000000004), length("headHalfDepth", ("Head Half Depth", "Halbe Kopftiefe"), 0.26, 0.13, 0.52, 0.0026), length("headHeight", ("Head Height", "Kopfhöhe"), 0.12, 0.06, 0.24, 0.0012), length("headClearance", ("Head Clearance", "Kopfabstand"), 0.08, 0.04, 0.16, 0.0008), parameter("maximumMass", ("Assumed Payload Rating", "Angenommene Nutzlast"), 28.0, ParameterUnit::Mass, 14.0, 56.0, 0.28), length("maximumStack", ("Maximum Stack Height", "Maximale Stapelhöhe"), 1.2, 0.6, 2.4, 0.012), length("clearance", ("Route Clearance", "Fahrwegabstand"), 0.01, 0.005, 0.02, 0.0001)],
            vec![],
            (45.0, 1.0e4))]),
        machine("finishingRobot", ("Robotic Finishing Cell", "Roboter-Finishzelle"), ("Compliant-force end effector for sanding and deburring of freeform surfaces and edges.", "Kraftgeregelter Endeffektor zum Schleifen und Entgraten von Freiformflächen und Kanten."), "circle-dot", vec![
            capability("robotSand", ("Robotic Sanding", "Roboterschleifen"), ("Sands a patch with constant contact force; the stock must have material to spare.", "Schleift eine Fläche mit konstanter Anpresskraft; das Werkstück muss Materialreserve haben."),
                MeasureRecipe::PocketCut { diameter: s("padDiameter"), depth: s("sandDepth") },
                vec![length("padDiameter", ("Pad Diameter", "Tellerdurchmesser"), 0.15, 0.05, 0.3, 0.01), length("sandDepth", ("Sanding Depth", "Schleiftiefe"), 0.0003, 0.0001, 0.001, 0.0001), reach_parameter(2.0)],
                [reach_rules(4.0), vec![error("minimumThickness", stock(Height), AtLeast, constant(0.002), 1.0, TOO_THIN), error("surfaceReserve", stock(Height), AtLeast, param("sandDepth"), 6.0, WEB), warning("surfaceReserveRecommended", stock(Height), AtLeast, param("sandDepth"), 12.0, ("The surface layer is thin for this sanding depth; reduce the contact force.", "Die Deckschicht ist für diese Schleiftiefe dünn; die Anpresskraft verringern.")), warning("padOverhang", stock(MinDimension), AtLeast, param("padDiameter"), 0.25, ("The part is small for this pad; edges will be rounded over.", "Das Teil ist für diesen Teller klein; die Kanten werden verrundet."))], edge_clearance("padDiameter", 0.25, 0.5)].concat(),
                (45.0, 6.0e6)),
            capability("robotDeburr", ("Robotic Deburring", "Roboterentgraten"), ("Follows an edge with a floating deburring tool; the pass must sit on an edge.", "Folgt einer Kante mit einem schwimmend gelagerten Entgratwerkzeug; der Durchgang muss an einer Kante liegen."),
                MeasureRecipe::SlotCut { width: s("chamferWidth"), length: s("edgeLength"), depth: s("chamferDepth") },
                vec![length("chamferWidth", ("Chamfer Width", "Fasenbreite"), 0.0015, 0.0005, 0.005, 0.0005), length("edgeLength", ("Edge Length", "Kantenlänge"), 0.4, 0.05, 2.0, 0.05), length("chamferDepth", ("Chamfer Depth", "Fasentiefe"), 0.001, 0.0005, 0.005, 0.0005), reach_parameter(2.0)],
                [reach_rules(4.0), vec![error("minimumThickness", stock(Height), AtLeast, constant(0.001), 1.0, TOO_THIN), error("remainingThickness", stock(Height), AtLeast, param("chamferDepth"), 4.0, WEB), error("chamferGeometry", param("chamferDepth"), AtMost, param("chamferWidth"), 1.0, ("The chamfer is deeper than it is wide; it would undercut the edge.", "Die Fase ist tiefer als breit; sie würde die Kante unterschneiden.")), warning("atEdge", edge(), AtMost, param("chamferWidth"), 4.0, ("The pass is not on an edge; it would score the flat face.", "Der Durchgang liegt nicht an einer Kante; er würde die ebene Fläche anritzen."))]].concat(),
                (30.0, 5.0e7)),
        ]),
    ]
}

impl MachineCatalog for RoboticCatalog {
    fn catalog_id(&self) -> &str {
        "robotic"
    }

    fn label(&self) -> &CatalogText {
        static LABEL: std::sync::OnceLock<CatalogText> = std::sync::OnceLock::new();
        LABEL.get_or_init(|| text(("Robotic", "Robotik")))
    }

    fn icon_id(&self) -> &str {
        "cpu"
    }

    fn machines(&self) -> Vec<WorkshopMachine> {
        machines()
    }
}

pub fn catalog() -> RoboticCatalog {
    RoboticCatalog
}
//#endregion 🔖️Catalog

//#region 🔖️Bundle
const EXTENSION_ID: &str = "process-extension-robotic";
const HOST_APP_ID: &str = "process3d-play";

fn catalog_text_value(label: &CatalogText) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([
        ("en".to_string(), semio_framework_value::DslValue::String(label.en.clone())),
        ("de".to_string(), semio_framework_value::DslValue::String(label.de.clone())),
    ])
}

// 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires a
// plain sync fn). `.mode`/`.contributes_topic` are still `fn` in
// `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's path_scope);
// bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request asking the SDK
// owner to revert those two (plus `TopicContribution::new`) to sync directly, matching the sibling
// reversion already applied to `ExtensionBundle::new`/`.extends`/`.depends_on` in that same impl block.
pub fn bundle() -> ExtensionBundle {
    let catalog = RoboticCatalog;
    let bundle = ExtensionBundle::new(EXTENSION_ID, semio_plugin::LocalizedLabel::native("Process Robotic Machines", "Prozess Robotermaschinen"), env!("CARGO_PKG_VERSION")).extends("process").depends_on("process", semio_framework::tree_pin!());
    let bundle = bundle.mode(semio_plugin::ExecutionMode::Declarative);
    bundle.contributes_topic(
        "process.machines",
        semio_framework_value::DslValue::object([
            ("appId".to_string(), semio_framework_value::DslValue::String(HOST_APP_ID.to_string())),
            ("moduleId".to_string(), semio_framework_value::DslValue::String(catalog.catalog_id().to_string())),
            ("label".to_string(), catalog_text_value(catalog.label())),
            ("iconId".to_string(), semio_framework_value::DslValue::String(catalog.icon_id().to_string())),
            ("machinesJson".to_string(), semio_framework_value::DslValue::String(semio_framework_pack_json::to_json_string(&catalog.machines()))),
        ]),
    )
}

//#endregion 🔖️Bundle

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
