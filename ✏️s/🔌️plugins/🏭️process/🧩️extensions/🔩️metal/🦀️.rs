//! 🧩️ Process metal machine catalog extension — contributes metal-shop machines to `process3d-play`.

use semio_plugin::ExtensionBundle;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, MachineCatalog, MeasureRecipe, ParameterUnit, PlacementQuantity, ProfileProcess, RuleOperand, RuleSeverity, StockMaterial, StockQuantity, WorkshopMachine};
use Comparison::{AtLeast, AtMost};
use StockQuantity::{Depth, Height, MaxDimension, MinDimension, Width};

//#region 🔖️Catalog
pub struct MetalCatalog;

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
const TOO_THIN: Text = ("The stock is too thin for this operation.", "Das Werkstück ist für diesen Vorgang zu dünn.");
const SMALL_PART: Text = ("The stock is too small to be clamped securely.", "Das Werkstück ist zu klein, um sicher gespannt zu werden.");
const WEB: Text = ("The remaining thickness below the tool is too small.", "Die verbleibende Restdicke unter dem Werkzeug ist zu gering.");

fn table_limits() -> Vec<CapabilityRule> {
    vec![error("tableWidth", stock(Width), AtMost, param("tableWidth"), 1.0, TOO_WIDE), error("tableDepth", stock(Depth), AtMost, param("tableDepth"), 1.0, TOO_DEEP)]
}

fn table_parameters() -> Vec<CapabilityParameter> {
    vec![length("tableWidth", ("Table Width", "Tischbreite"), 0.7, 0.2, 1.5, 0.05), length("tableDepth", ("Table Depth", "Tischtiefe"), 0.3, 0.1, 0.8, 0.05)]
}

fn bed_parameters() -> Vec<CapabilityParameter> {
    vec![length("bedWidth", ("Bed Width", "Tischbreite"), 1.5, 0.5, 2.5, 0.1), length("bedDepth", ("Bed Depth", "Tischlänge"), 3.0, 1.0, 6.0, 0.5)]
}

fn bed_limits() -> Vec<CapabilityRule> {
    vec![error("bedWidth", stock(Width), AtMost, param("bedWidth"), 1.0, TOO_WIDE), error("bedDepth", stock(Depth), AtMost, param("bedDepth"), 1.0, TOO_DEEP)]
}

fn machines() -> Vec<WorkshopMachine> {
    vec![
        machine("metalBandSaw", ("Metal Band Saw", "Metallbandsäge"), ("Horizontal band saw for cutting bar, tube and profile stock to length.", "Horizontale Bandsäge zum Ablängen von Stangen, Rohren und Profilen."), "scissors", vec![capability(
            "bandCut", ("Band Cut", "Bandsägeschnitt"), ("A vertical straight-band crosscut of a clamped, aligned metal bar.", "Senkrechter Geradschnitt eines eingespannten, ausgerichteten Metallstabs mit dem Sägeband."),
            MeasureRecipe::HorizontalBandCrosscut { kerf: s("kerf"), blade_width: s("bladeWidth"), throat_depth: s("throatDepth"), max_cut_height: s("maxCutHeight"), minimum_clamp_length: s("minimumClampLength"), minimum_offcut_length: s("minimumOffcutLength"), approach_clearance: s("approachClearance") },
            vec![length("kerf", ("Kerf", "Schnittfuge"), 0.002, 0.0008, 0.003, 0.0001), length("bladeWidth", ("Blade Width", "Sägebandhöhe"), 0.013, 0.006, 0.05, 0.001), length("throatDepth", ("Throat Depth", "Ausladung"), 0.1, 0.05, 0.6, 0.01), length("maxCutHeight", ("Max Cut Height", "Maximale Schnitthöhe"), 0.06, 0.025, 0.4, 0.005), length("minimumClampLength", ("Minimum Clamp Length", "Minimale Spannlänge"), 0.08, 0.01, 0.2, 0.005), length("minimumOffcutLength", ("Minimum Offcut Length", "Minimale Restlänge"), 0.04, 0.005, 0.2, 0.005), length("approachClearance", ("Approach Clearance", "Anfahrabstand"), 0.01, 0.001, 0.05, 0.001)],
            vec![error("stockHeight", stock(Height), AtMost, param("maxCutHeight"), 1.0, TOO_TALL), error("stockWidth", stock(Depth), AtMost, param("throatDepth"), 1.0, TOO_WIDE), warning("thinStock", stock(MinDimension), AtLeast, constant(0.01), 1.0, ("Very thin stock chatters in the band blade.", "Sehr dünnes Material flattert im Sägeband."))],
            (60.0, 2.0e5))]),
        machine("coldSaw", ("Cold Saw", "Kaltkreissäge"), ("Slow-running circular saw with a carbide or HSS blade for burr-free cuts in steel.", "Langsam laufende Kreissäge mit HM- oder HSS-Blatt für gratfreie Stahlschnitte."), "scissors", vec![capability(
            "coldCut", ("Cold Cut", "Kaltschnitt"), ("Makes a square crosscut with a pivoting cold saw and a supported vise.", "Führt einen rechtwinkligen Trennschnitt mit schwenkbarer Kaltkreissäge und Schraubstock aus."),
            MeasureRecipe::ColdSawCrosscut { blade_radius: s("bladeRadius"), kerf: s("kerf"), arm_length: s("armLength"), spindle_radius: s("spindleRadius"), spindle_width: s("spindleWidth"), guard_width: s("guardWidth"), guard_height: s("guardHeight"), arm_width: s("armWidth"), max_width: s("maxWidth"), max_height: s("maxHeight"), min_clamp_length: s("minClampLength"), min_offcut_length: s("minOffcutLength"), vise_clearance: s("viseClearance"), jaw_thickness: s("jawThickness"), jaw_length: s("jawLength"), slot_width: s("slotWidth"), slot_clearance: s("slotClearance"), pivot_height: s("pivotHeight"), pivot_offset_x: s("pivotOffsetX"), start_angle: s("startAngle"), end_angle: s("endAngle"), pivot_size: [s("pivotSizeX"), s("pivotSizeY"), s("pivotSizeZ")], slot_x: [s("slotStartX"), s("slotEndX")] },
            vec![length("bladeRadius", ("Blade Radius", "Sägeblattradius"), 0.1425, 0.1, 0.25, 0.0025), length("kerf", ("Kerf", "Schnittfuge"), 0.0025, 0.0015, 0.005, 0.0005), length("armLength", ("Arm Length", "Armlänge"), 0.25, 0.1, 0.8, 0.01), length("spindleRadius", ("Spindle Radius", "Spindelradius"), 0.025, 0.005, 0.1, 0.001), length("spindleWidth", ("Spindle Width", "Spindelbreite"), 0.03, 0.005, 0.2, 0.001), length("guardWidth", ("Guard Width", "Schutzbreite"), 0.03, 0.005, 0.2, 0.001), length("guardHeight", ("Guard Height", "Schutzhöhe"), 0.04, 0.005, 0.2, 0.001), length("armWidth", ("Arm Width", "Armbreite"), 0.03, 0.005, 0.2, 0.001), length("maxWidth", ("Maximum Width", "Maximale Breite"), 0.095, 0.03, 0.2, 0.005), length("maxHeight", ("Maximum Height", "Maximale Höhe"), 0.095, 0.03, 0.2, 0.005), length("minClampLength", ("Minimum Clamp Length", "Minimale Spannlänge"), 0.04, 0.005, 0.2, 0.005), length("minOffcutLength", ("Minimum Offcut Length", "Minimale Abschnittlänge"), 0.04, 0.005, 0.2, 0.005), length("viseClearance", ("Vise Clearance", "Schraubstockfreiraum"), 0.01, 0.001, 0.1, 0.001), length("jawThickness", ("Jaw Thickness", "Backendicke"), 0.015, 0.005, 0.1, 0.001), length("jawLength", ("Jaw Length", "Backenlänge"), 0.12, 0.04, 0.5, 0.005), length("slotWidth", ("Table Slot Width", "Tischnutbreite"), 0.012, 0.003, 0.1, 0.001), length("slotClearance", ("Table Slot Clearance", "Tischnutfreiraum"), 0.001, 0.0005, 0.02, 0.0005), length("pivotHeight", ("Pivot Height", "Drehpunkthöhe"), 0.38, 0.1, 1.0, 0.01), length("pivotOffsetX", ("Pivot Offset X", "Drehpunktversatz X"), 0.0, -0.5, 0.5, 0.01), parameter("startAngle", ("Start Angle", "Startwinkel"), -1.0, ParameterUnit::Angle, -1.57, 0.0, 0.01), parameter("endAngle", ("End Angle", "Endwinkel"), 0.0, ParameterUnit::Angle, -1.57, 0.0, 0.01), length("pivotSizeX", ("Pivot Size X", "Drehpunktgröße X"), 0.06, 0.01, 0.3, 0.005), length("pivotSizeY", ("Pivot Size Y", "Drehpunktgröße Y"), 0.06, 0.01, 0.3, 0.005), length("pivotSizeZ", ("Pivot Size Z", "Drehpunktgröße Z"), 0.06, 0.01, 0.3, 0.005), length("slotStartX", ("Table Slot Start X", "Tischnutanfang X"), -0.39, -1.0, 0.0, 0.01), length("slotEndX", ("Table Slot End X", "Tischnutende X"), 0.16, 0.0, 1.0, 0.01)],
            vec![error("stockHeight", stock(Height), AtMost, param("maxHeight"), 1.0, TOO_TALL), error("bladeReach", param("maxHeight"), AtMost, param("bladeRadius"), 0.8, ("The cutting depth exceeds what the blade diameter can reach.", "Die Schnitttiefe übersteigt, was der Sägeblattdurchmesser erreicht.")), warning("shortPart", stock(MinDimension), AtLeast, constant(0.02), 1.0, SMALL_PART)],
            (30.0, 1.5e5))]),
        machine("angleGrinder", ("Angle Grinder", "Winkelschleifer"), ("Handheld grinder for cutting off, grooving and weld preparation.", "Handwinkelschleifer zum Trennen, Nuten und Vorbereiten von Schweißnähten."), "scissors", vec![
            capability("grindCut", ("Cut-Off", "Trennschnitt"), ("Parts aligned mild-steel stock with an abrasive wheel and an authored clamp.", "Trennt ausgerichtetes Baustahlmaterial mit einer Trennscheibe und einer vorgegebenen Spannung."),
                MeasureRecipe::AngleGrinderParting { wheel_radius: s("wheelRadius"), kerf: s("kerf"), max_cut_depth: s("maxCutDepth"), exposure: s("exposure"), max_travel: s("maxTravel"), min_clamp: s("minClamp"), min_offcut: s("minOffcut"), approach_clearance: s("approachClearance"), guard_thickness: s("guardThickness"), guard_half_width: s("guardHalfWidth"), spindle_radius: s("spindleRadius"), spindle_reach: s("spindleReach"), body_size: [s("bodySizeX"), s("bodySizeY"), s("bodySizeZ")], body_offset: [s("bodyOffsetX"), s("bodyOffsetY"), s("bodyOffsetZ")], handle_size: [s("handleSizeX"), s("handleSizeY"), s("handleSizeZ")], handle_offset: [s("handleOffsetX"), s("handleOffsetY"), s("handleOffsetZ")], clamp_length: s("clampLength"), clamp_height: s("clampHeight"), clamp_overhang: s("clampOverhang") },
                vec![length("wheelRadius", ("Wheel Radius", "Scheibenradius"), 0.0625, 0.0015, 0.25, 0.001), length("kerf", ("Kerf", "Schnittfuge"), 0.0025, 0.00075, 0.02, 0.00025), length("maxCutDepth", ("Maximum Cut Depth", "Maximale Schnitttiefe"), 0.038, 0.001, 0.152, 0.001), length("exposure", ("Wheel Exposure", "Scheibenüberstand"), 0.03, 0.001, 0.12, 0.001), length("maxTravel", ("Maximum Travel", "Maximaler Verfahrweg"), 0.25, 0.001, 1.0, 0.001), length("minClamp", ("Minimum Clamped Length", "Minimale Spannlänge"), 0.05, 0.001, 0.2, 0.001), length("minOffcut", ("Minimum Offcut Length", "Minimale Reststücklänge"), 0.05, 0.001, 0.2, 0.001), length("approachClearance", ("Approach Clearance", "Anfahrabstand"), 0.005, 0.001, 0.02, 0.0005), length("guardThickness", ("Guard Thickness", "Schutzhaubendicke"), 0.004, 0.0012, 0.02, 0.0004), length("guardHalfWidth", ("Guard Half Width", "Schutzhaubenhalbbreite"), 0.012, 0.001, 0.048, 0.001), length("spindleRadius", ("Spindle Radius", "Spindelradius"), 0.012, 0.001, 0.048, 0.001), length("spindleReach", ("Spindle Reach", "Spindelreichweite"), 0.05, 0.001, 0.2, 0.001), length("bodySizeX", ("Body Size X", "Gehäusegröße X"), 0.08, 0.001, 0.32, 0.001), length("bodySizeY", ("Body Size Y", "Gehäusegröße Y"), 0.06, 0.001, 0.24, 0.001), length("bodySizeZ", ("Body Size Z", "Gehäusegröße Z"), 0.06, 0.001, 0.24, 0.001), length("bodyOffsetX", ("Body Offset X", "Gehäuseversatz X"), 0.085, -0.5, 0.5, 0.001), length("bodyOffsetY", ("Body Offset Y", "Gehäuseversatz Y"), 0.0, -0.5, 0.5, 0.001), length("bodyOffsetZ", ("Body Offset Z", "Gehäuseversatz Z"), 0.04, -0.5, 0.5, 0.001), length("handleSizeX", ("Handle Size X", "Griffgröße X"), 0.06, 0.001, 0.24, 0.001), length("handleSizeY", ("Handle Size Y", "Griffgröße Y"), 0.025, 0.001, 0.1, 0.001), length("handleSizeZ", ("Handle Size Z", "Griffgröße Z"), 0.04, 0.001, 0.16, 0.001), length("handleOffsetX", ("Handle Offset X", "Griffversatz X"), 0.14, -0.5, 0.5, 0.001), length("handleOffsetY", ("Handle Offset Y", "Griffversatz Y"), 0.0, -0.5, 0.5, 0.001), length("handleOffsetZ", ("Handle Offset Z", "Griffversatz Z"), 0.04, -0.5, 0.5, 0.001), length("clampLength", ("Clamp Length", "Spannlänge"), 0.035, 0.001, 0.14, 0.001), length("clampHeight", ("Clamp Height", "Spannhöhe"), 0.025, 0.001, 0.1, 0.001), length("clampOverhang", ("Clamp Overhang", "Spannüberstand"), 0.01, 0.001, 0.04, 0.001)],
                vec![error("stockHeight", stock(Height), AtMost, param("maxCutDepth"), 1.0, TOO_TALL)],
                (20.0, 2.5e5)),
            capability("grindSlot", ("Groove", "Nut schleifen"), ("Grinds a shallow groove, e.g. for weld preparation or a flush cut.", "Schleift eine flache Nut, z. B. zur Nahtvorbereitung."),
                MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") },
                vec![length("slotWidth", ("Groove Width", "Nutbreite"), 0.006, 0.002, 0.012, 0.001), length("slotLength", ("Groove Length", "Nutlänge"), 0.1, 0.02, 0.3, 0.01), length("slotDepth", ("Groove Depth", "Nuttiefe"), 0.004, 0.001, 0.01, 0.0005)],
                [vec![error("remainingThickness", stock(Height), AtLeast, param("slotDepth"), 2.0, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("slotDepth"), 3.0, WEB)], edge_clearance("slotLength", 0.5, 0.75)].concat(),
                (25.0, 4.0e6)),
        ]),
        machine("pillarDrill", ("Pillar Drill", "Säulenbohrmaschine"), ("Bench or floor drill press with machine vice for precise holes in metal.", "Tisch- oder Standbohrmaschine mit Maschinenschraubstock für präzise Bohrungen in Metall."), "circle-dot", vec![
            capability("bore", ("Through Pilot", "Durchgangsbohrung"), ("Feeds the twist drill until the full diameter clears the far face.", "Führt den Spiralbohrer bis zum vollständigen Durchbruch."),
                MeasureRecipe::TwistDrill { radius: s("bitRadius"), point_angle: s("pointAngle"), fluted_depth: s("flutedDepth"), stroke: s("strokeDepth"), bore_depth: s("blindDepth"), remaining_web: s("remainingWeb"), clearance: s("clearance"), through: true, required_material: StockMaterial::MildSteel },
                vec![length("bitRadius", ("Bit Radius", "Bohrerradius"), 0.008, 0.001, 0.0125, 0.0005), length("strokeDepth", ("Spindle Stroke", "Spindelhub"), 0.08, 0.01, 0.12, 0.005), parameter("pointAngle", ("Included Point Angle", "Spitzenwinkel"), 2.0594885173533086, ParameterUnit::Angle, 1.7453292519943295, 2.792526803190927, 0.017453292519943295), length("flutedDepth", ("Usable Flute Depth", "Nutzbare Spannutlänge"), 0.055, 0.005, 0.12, 0.001), length("blindDepth", ("Full-Diameter Depth", "Bohrtiefe bei vollem Durchmesser"), 0.012, 0.001, 0.08, 0.001), length("remainingWeb", ("Remaining Web", "Restwandstärke"), 0.002, 0.0005, 0.03, 0.0005), length("clearance", ("Breakthrough Clearance", "Durchbruchfreiraum"), 0.0005, 0.0001, 0.004, 0.0001)],
                [vec![error("stockHeight", stock(Height), AtMost, param("strokeDepth"), 1.0, TOO_TALL)], slenderness("flutedDepth", "bitRadius", 20.0, 40.0), edge_clearance("bitRadius", 1.0, 3.0)].concat(),
                (40.0, 1.2e6)),
            capability("blindBore", ("Blind Bore", "Sackloch"), ("Drills to full diameter above a conical floor and preserves the remaining web.", "Bohrt bis zum vollen Durchmesser über einer kegelförmigen Spitze mit verbleibender Restwand."),
                MeasureRecipe::TwistDrill { radius: s("bitRadius"), point_angle: s("pointAngle"), fluted_depth: s("flutedDepth"), stroke: s("strokeDepth"), bore_depth: s("blindDepth"), remaining_web: s("remainingWeb"), clearance: s("clearance"), through: false, required_material: StockMaterial::MildSteel },
                vec![length("bitRadius", ("Bit Radius", "Bohrerradius"), 0.008, 0.001, 0.0125, 0.0005), length("strokeDepth", ("Spindle Stroke", "Spindelhub"), 0.08, 0.01, 0.12, 0.005), parameter("pointAngle", ("Included Point Angle", "Spitzenwinkel"), 2.0594885173533086, ParameterUnit::Angle, 1.7453292519943295, 2.792526803190927, 0.017453292519943295), length("flutedDepth", ("Usable Flute Depth", "Nutzbare Spannutlänge"), 0.055, 0.005, 0.12, 0.001), length("blindDepth", ("Full-Diameter Depth", "Bohrtiefe bei vollem Durchmesser"), 0.012, 0.001, 0.08, 0.001), length("remainingWeb", ("Remaining Web", "Restwandstärke"), 0.002, 0.0005, 0.03, 0.0005), length("clearance", ("Breakthrough Clearance", "Durchbruchfreiraum"), 0.0005, 0.0001, 0.004, 0.0001)],
                [slenderness("blindDepth", "bitRadius", 20.0, 40.0), edge_clearance("bitRadius", 1.0, 3.0)].concat(),
                (40.0, 1.2e6)),
            capability("counterbore", ("Counterbore", "Senken"), ("Flat-bottomed counterbore for screw heads.", "Flacher Zylindersenker für Schraubenköpfe."),
                MeasureRecipe::PillarCounterbore { diameter: s("counterboreDiameter"), depth: s("counterboreDepth"), pilot_radius: s("pilotRadius"), pilot_length: s("pilotLength"), usable_flute: s("usableFlute"), stroke: s("stroke"), approach: s("approach"), head_radius: s("headRadius"), head_height: s("headHeight"), head_bottom_offset: s("headBottomOffset"), min_web: s("minWeb"), min_edge: s("minEdge") },
                vec![length("counterboreDiameter", ("Counterbore Diameter", "Senkdurchmesser"), 0.02, 0.008, 0.05, 0.001), length("counterboreDepth", ("Counterbore Depth", "Senktiefe"), 0.01, 0.002, 0.03, 0.001), length("pilotRadius", ("Pilot Radius", "Führungszapfenradius"), 0.0038, 0.001, 0.01, 0.0001), length("pilotLength", ("Pilot Length", "Führungszapfenlänge"), 0.02, 0.005, 0.05, 0.001), length("usableFlute", ("Usable Flute Length", "Nutzbare Spannutlänge"), 0.03, 0.005, 0.08, 0.001), length("stroke", ("Spindle Stroke", "Spindelhub"), 0.04, 0.01, 0.12, 0.001), length("approach", ("Approach Clearance", "Anfahrabstand"), 0.01, 0.001, 0.03, 0.001), length("headRadius", ("Head Radius", "Kopfradius"), 0.025, 0.01, 0.08, 0.001), length("headHeight", ("Head Height", "Kopfhöhe"), 0.05, 0.01, 0.12, 0.001), length("headBottomOffset", ("Head Clearance Offset", "Kopfabstand"), 0.03, 0.01, 0.08, 0.001), length("minWeb", ("Minimum Bottom Web", "Mindestbodenstärke"), 0.01, 0.001, 0.04, 0.001), length("minEdge", ("Minimum Edge Web", "Mindestrandstärke"), 0.02, 0.001, 0.04, 0.001)],
                [vec![error("remainingThickness", stock(Height), AtLeast, param("counterboreDepth"), 1.5, WEB), warning("depthRatio", param("counterboreDepth"), AtMost, param("counterboreDiameter"), 0.75, ("The counterbore is deep relative to its diameter; chatter is likely.", "Die Senkung ist im Verhältnis zum Durchmesser tief; Rattern ist wahrscheinlich."))], edge_clearance("counterboreDiameter", 0.5, 1.0)].concat(),
                (30.0, 3.0e6)),
        ]),
        machine("tappingMachine", ("Tapping Machine", "Gewindebohrmaschine"), ("Torque-limited tapping arm for internal threads.", "Gewindebohrmaschine mit Drehmomentbegrenzung für Innengewinde."), "circle-dot", vec![capability(
            "tap", ("Tap Thread", "Gewinde schneiden"), ("Cuts an internal thread into a pre-drilled hole.", "Schneidet ein Innengewinde in eine vorgebohrte Bohrung."),
            MeasureRecipe::BoreDrill { radius: s("tapRadius"), depth: s("tapDepth") },
            vec![length("tapRadius", ("Thread Radius", "Gewinderadius"), 0.004, 0.0015, 0.012, 0.0005), length("tapDepth", ("Thread Depth", "Gewindetiefe"), 0.012, 0.004, 0.06, 0.002)],
            [vec![error("remainingThickness", stock(Height), AtLeast, param("tapDepth"), 1.0, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("tapDepth"), 1.25, WEB)], slenderness("tapDepth", "tapRadius", 4.0, 6.0), edge_clearance("tapRadius", 2.0, 4.0)].concat(),
            (35.0, 5.0e6))]),
        machine("magDrill", ("Magnetic Drill", "Magnetbohrmaschine"), ("Portable magnetic-base drill for annular cutters on steel structures.", "Mobile Magnetkernbohrmaschine für Kernbohrer an Stahlkonstruktionen."), "magnet", vec![capability(
            "annularCut", ("Annular Cut", "Kernbohren"), ("Cuts a hole with a hollow annular cutter, leaving a slug.", "Schneidet ein Loch mit einem Kernbohrer und lässt einen Butzen zurück."),
            MeasureRecipe::AnnularDrill { diameter: s("cutterDiameter"), wall_thickness: s("wallThickness"), stroke_depth: s("cutterLength"), required_material: StockMaterial::MildSteel },
            vec![length("cutterDiameter", ("Cutter Diameter", "Kernbohrerdurchmesser"), 0.034, 0.012, 0.075, 0.001), length("wallThickness", ("Cutter Wall", "Schneidenwand"), 0.002, 0.001, 0.005, 0.0005), length("cutterLength", ("Cutter Length", "Schneidenlänge"), 0.05, 0.025, 0.1, 0.005)],
            [vec![error("cutterWall", param("wallThickness"), AtMost, param("cutterDiameter"), 0.49, ("The cutter wall must leave room for a retained core.", "Die Schneidenwand muss Platz für einen Kern lassen.")), error("stockHeight", stock(Height), AtMost, param("cutterLength"), 1.0, TOO_TALL), error("magnetHold", stock(Height), AtLeast, constant(0.006), 1.0, ("The plate is too thin for a secure magnetic hold.", "Das Blech ist für einen sicheren Magnethalt zu dünn.")), warning("baseFootprint", stock(Width), AtLeast, constant(0.1), 1.0, ("The stock is narrower than the magnetic base.", "Das Werkstück ist schmaler als der Magnetfuß."))], slenderness("cutterLength", "cutterDiameter", 3.0, 6.0), edge_clearance("cutterDiameter", 0.75, 1.5)].concat(),
            (90.0, 1.0e6))]),
        machine("plasmaCutter", ("Plasma Cutter", "Plasmaschneider"), ("CNC or handheld plasma torch for fast cuts in conductive sheet and plate.", "CNC- oder Handplasmabrenner für schnelle Schnitte in leitfähigen Blechen und Platten."), "sparkles", vec![capability(
            "plasmaCut", ("Plasma Cut", "Plasmaschnitt"), ("A straight edge-start pass with an ionised gas arc.", "Gerader Kantenstartschnitt mit ionisiertem Gasbogen."),
            MeasureRecipe::ThroughProfile { process: ProfileProcess::Plasma, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
            vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0015, 0.001, 0.004, 0.0005), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.0012, 0.0007, 0.003, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.003, 0.001, 0.012, 0.0005), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.008, 0.004, 0.012, 0.0005), length("cutLength", ("Cut Length", "Schnittlänge"), 1.5, 0.1, 3.0, 0.1), length("maxCutThickness", ("Severance Thickness", "Trenndicke"), 0.02, 0.002, 0.05, 0.001)],
            vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), warning("qualityThickness", stock(Height), AtMost, param("maxCutThickness"), 0.5, ("The plate exceeds the quality-cut thickness; expect dross and a bevelled edge.", "Das Blech überschreitet die Qualitätsschnittdicke; Schlacke und schräge Kanten sind zu erwarten."))],
            (60.0, 3.0e5))]),
        machine("fiberLaser", ("Fiber Laser", "Faserlaserschneidanlage"), ("Flat-bed fiber laser for precise sheet-metal contours.", "Flachbett-Faserlaser für präzise Blechkonturen."), "scan-line", vec![capability(
            "laserCut", ("Laser Cut", "Laserschnitt"), ("A straight edge-start pass with a focused fiber laser.", "Gerader Kantenstartschnitt mit fokussiertem Faserlaser."),
            MeasureRecipe::ThroughProfile { process: ProfileProcess::FiberLaser, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
            [vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0002, 0.0001, 0.001, 0.0001), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.0015, 0.0005, 0.004, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.001, 0.0003, 0.004, 0.0001), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.0025, 0.001, 0.004, 0.0001), length("cutLength", ("Cut Length", "Schnittlänge"), 1.5, 0.1, 3.0, 0.1), length("maxCutThickness", ("Max Cut Thickness", "Maximale Schnittdicke"), 0.025, 0.0005, 0.04, 0.0005)], bed_parameters()].concat(),
            [vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), warning("qualityThickness", stock(Height), AtMost, param("maxCutThickness"), 0.6, ("The sheet exceeds the thickness for a clean, oxide-free edge.", "Das Blech überschreitet die Dicke für eine saubere, oxidfreie Kante.")), error("minimumThickness", stock(Height), AtLeast, constant(0.0005), 1.0, TOO_THIN)], bed_limits()].concat(),
            (45.0, 4.0e6))]),
        machine("oxyFuelTorch", ("Oxy-Fuel Torch", "Brennschneider"), ("Gas cutting torch for thick structural steel.", "Autogenbrenner für dicken Baustahl."), "sparkles", vec![capability(
            "flameCut", ("Flame Cut", "Brennschnitt"), ("A straight edge-start pass through mild steel with preheat and oxygen.", "Gerader Kantenstartschnitt durch Baustahl mit Vorwärmflamme und Sauerstoff."),
            MeasureRecipe::ThroughProfile { process: ProfileProcess::OxyFuel, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
            vec![length("kerf", ("Kerf", "Schnittfuge"), 0.002, 0.001, 0.005, 0.0005), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.0015, 0.0008, 0.004, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.005, 0.002, 0.02, 0.001), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.012, 0.005, 0.02, 0.001), length("cutLength", ("Cut Length", "Schnittlänge"), 1.0, 0.1, 3.0, 0.1), length("maxCutThickness", ("Max Cut Thickness", "Maximale Schnittdicke"), 0.3, 0.01, 0.5, 0.01)],
            vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), error("minimumThickness", stock(Height), AtLeast, constant(0.005), 1.0, TOO_THIN), warning("recommendedThickness", stock(Height), AtLeast, constant(0.01), 1.0, ("Plate below 10 mm warps under the preheat flame.", "Blech unter 10 mm verzieht sich unter der Heizflamme."))],
            (90.0, 5.0e5))]),
        machine("migWelder", ("MIG/MAG Welder", "MIG/MAG-Schweißgerät"), ("Wire-feed gas-shielded welder for tacks, beads and welded-on plates.", "Schutzgas-Drahtschweißgerät für Heftpunkte, Raupen und angeschweißte Platten."), "combine", vec![
            capability("weldBead", ("Weld Bead", "Schweißraupe"), ("Continuous fillet or butt weld bead.", "Durchgehende Kehl- oder Stumpfnahtraupe."),
                MeasureRecipe::CylinderAttach { radius: s("beadRadius"), length: s("beadLength") },
                vec![length("beadRadius", ("Bead Radius", "Raupenradius"), 0.004, 0.001, 0.008, 0.0005), length("beadLength", ("Bead Length", "Raupenlänge"), 0.05, 0.01, 0.5, 0.01)],
                [vec![error("burnThrough", stock(Height), AtLeast, constant(0.0008), 1.0, ("The stock is thinner than 0.8 mm and would burn through.", "Das Werkstück ist dünner als 0,8 mm und würde durchbrennen.")), warning("heatInput", stock(Height), AtLeast, param("beadRadius"), 0.75, ("The bead is large for this thickness; distortion is likely.", "Die Raupe ist für diese Dicke groß; Verzug ist wahrscheinlich."))], edge_clearance("beadRadius", 1.0, 2.0)].concat(),
                (25.0, 6.0e6)),
            capability("weldPlate", ("Weld Plate", "Platte anschweißen"), ("Welds a flat plate onto the stock, e.g. a base or gusset plate.", "Schweißt eine Platte auf, z. B. eine Fuß- oder Knotenplatte."),
                MeasureRecipe::BoxAttach { width: s("plateWidth"), depth: s("plateDepth"), height: s("plateThickness") },
                vec![length("plateWidth", ("Plate Width", "Plattenbreite"), 0.1, 0.02, 0.5, 0.01), length("plateDepth", ("Plate Depth", "Plattentiefe"), 0.1, 0.02, 0.5, 0.01), length("plateThickness", ("Plate Thickness", "Plattendicke"), 0.008, 0.003, 0.03, 0.001)],
                vec![error("burnThrough", stock(Height), AtLeast, constant(0.0008), 1.0, ("The stock is thinner than 0.8 mm and would burn through.", "Das Werkstück ist dünner als 0,8 mm und würde durchbrennen.")), warning("thicknessRatio", stock(Height), AtLeast, param("plateThickness"), 0.5, ("The base is less than half as thick as the plate; the weld will distort it.", "Das Grundmaterial ist weniger als halb so dick wie die Platte; die Naht verzieht es.")), error("edgeWidth", edge(), AtLeast, param("plateWidth"), 0.5, ("The plate would overhang the stock edge.", "Die Platte würde über den Werkstückrand ragen.")), error("edgeDepth", edge(), AtLeast, param("plateDepth"), 0.5, ("The plate would overhang the stock edge.", "Die Platte würde über den Werkstückrand ragen."))],
                (60.0, 3.0e5)),
            capability("tackWeld", ("Tack Weld", "Heftpunkt"), ("Small spot weld to hold parts in position.", "Kleiner Heftpunkt zum Fixieren von Teilen."),
                MeasureRecipe::SphereAttach { radius: s("tackRadius") },
                vec![length("tackRadius", ("Tack Radius", "Heftpunktradius"), 0.003, 0.001, 0.008, 0.0005)],
                [vec![error("burnThrough", stock(Height), AtLeast, constant(0.0008), 1.0, ("The stock is thinner than 0.8 mm and would burn through.", "Das Werkstück ist dünner als 0,8 mm und würde durchbrennen.")), warning("heatInput", stock(Height), AtLeast, param("tackRadius"), 0.75, ("The tack is large for this thickness; distortion is likely.", "Der Heftpunkt ist für diese Dicke groß; Verzug ist wahrscheinlich."))], edge_clearance("tackRadius", 1.0, 3.0)].concat(),
                (15.0, 3.0e7)),
        ]),
        machine("tigWelder", ("TIG Welder", "WIG-Schweißgerät"), ("Tungsten inert-gas welder for thin stock and stainless steel.", "Wolfram-Inertgas-Schweißgerät für dünnes Material und Edelstahl."), "combine", vec![
            capability("tigBead", ("TIG Bead", "WIG-Naht"), ("Fine, clean weld bead without spatter.", "Feine, saubere Schweißnaht ohne Spritzer."),
                MeasureRecipe::CylinderAttach { radius: s("beadRadius"), length: s("beadLength") },
                vec![length("beadRadius", ("Bead Radius", "Raupenradius"), 0.0015, 0.0005, 0.004, 0.0005), length("beadLength", ("Bead Length", "Raupenlänge"), 0.03, 0.005, 0.3, 0.005)],
                [vec![error("burnThrough", stock(Height), AtLeast, constant(0.0005), 1.0, ("The stock is thinner than 0.5 mm and would burn through.", "Das Werkstück ist dünner als 0,5 mm und würde durchbrennen.")), warning("heatSink", stock(Width), AtLeast, constant(0.02), 1.0, ("Small parts overheat; add a heat sink or clamp.", "Kleine Teile überhitzen; Kühlkörper oder Spannmittel verwenden."))], edge_clearance("beadRadius", 2.0, 4.0)].concat(),
                (45.0, 1.5e7)),
            capability("tigTack", ("TIG Tack", "WIG-Heftpunkt"), ("Precise tack to align thin parts before welding.", "Präziser Heftpunkt zum Ausrichten dünner Teile vor dem Schweißen."),
                MeasureRecipe::SphereAttach { radius: s("tackRadius") },
                vec![length("tackRadius", ("Tack Radius", "Heftpunktradius"), 0.0015, 0.0005, 0.004, 0.0005)],
                [vec![error("burnThrough", stock(Height), AtLeast, constant(0.0005), 1.0, ("The stock is thinner than 0.5 mm and would burn through.", "Das Werkstück ist dünner als 0,5 mm und würde durchbrennen."))], edge_clearance("tackRadius", 2.0, 4.0)].concat(),
                (30.0, 6.0e7)),
        ]),
        machine("studWelder", ("Stud Welder", "Bolzenschweißgerät"), ("Drawn-arc stud welding gun for threaded studs and shear connectors.", "Bolzenschweißpistole für Gewindebolzen und Kopfbolzendübel."), "plug", vec![capability(
            "stud", ("Weld Stud", "Bolzen schweißen"), ("Welds a stud onto one side; the back face stays unmarked if the base is thick enough.", "Schweißt einen Bolzen einseitig auf; die Rückseite bleibt bei ausreichender Grundmaterialdicke unmarkiert."),
            MeasureRecipe::CylinderAttach { radius: s("studRadius"), length: s("studLength") },
            vec![length("studRadius", ("Stud Radius", "Bolzenradius"), 0.005, 0.0015, 0.0125, 0.0005), length("studLength", ("Stud Length", "Bolzenlänge"), 0.025, 0.01, 0.2, 0.005)],
            [vec![error("baseThickness", stock(MinDimension), AtLeast, param("studRadius"), 0.5, ("The base material is thinner than a quarter of the stud diameter.", "Das Grundmaterial ist dünner als ein Viertel des Bolzendurchmessers.")), warning("baseThicknessRecommended", stock(MinDimension), AtLeast, param("studRadius"), 1.0, ("The base material is thinner than half the stud diameter; the back face may mark.", "Das Grundmaterial ist dünner als der halbe Bolzendurchmesser; die Rückseite kann Anlauffarben zeigen."))], edge_clearance("studRadius", 2.0, 3.0)].concat(),
            (20.0, 5.0e6))]),
        machine("millingMachine", ("Milling Machine", "Fräsmaschine"), ("Knee or bed mill for faces, slots and pockets in metal parts.", "Konsol- oder Bettfräsmaschine für Planflächen, Nuten und Taschen in Metallteilen."), "cpu", vec![
            capability("faceMill", ("Face Mill", "Planfräsen"), ("Skims a flat face with a face-mill cutter.", "Fräst eine ebene Fläche mit einem Planfräser."),
                MeasureRecipe::PocketCut { diameter: s("cutterDiameter"), depth: s("cutDepth") },
                [vec![length("cutterDiameter", ("Cutter Diameter", "Fräserdurchmesser"), 0.08, 0.02, 0.2, 0.005), length("cutDepth", ("Cut Depth", "Schnitttiefe"), 0.003, 0.0005, 0.01, 0.0005)], table_parameters()].concat(),
                [vec![error("clampable", stock(MinDimension), AtLeast, constant(0.02), 1.0, SMALL_PART), warning("clampableRecommended", stock(MinDimension), AtLeast, constant(0.04), 1.0, SMALL_PART), warning("depthRatio", param("cutDepth"), AtMost, param("cutterDiameter"), 0.1, ("The depth of cut is heavy for this cutter.", "Die Schnitttiefe ist für diesen Fräser hoch."))], table_limits(), edge_clearance("cutterDiameter", 0.5, 0.75)].concat(),
                (120.0, 4.0e6)),
            capability("slotMill", ("Slot Mill", "Nutenfräsen"), ("Mills a straight keyway or T-slot groove.", "Fräst eine gerade Passfeder- oder T-Nut."),
                MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") },
                [vec![length("slotWidth", ("Slot Width", "Nutbreite"), 0.012, 0.003, 0.04, 0.001), length("slotLength", ("Slot Length", "Nutlänge"), 0.08, 0.02, 0.4, 0.01), length("slotDepth", ("Slot Depth", "Nuttiefe"), 0.01, 0.001, 0.05, 0.001)], table_parameters()].concat(),
                [vec![error("remainingThickness", stock(Height), AtLeast, param("slotDepth"), 1.5, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("slotDepth"), 2.0, WEB), warning("depthRatio", param("slotDepth"), AtMost, param("slotWidth"), 1.5, ("The slot is deep for its width; the cutter may deflect.", "Die Nut ist für ihre Breite tief; der Fräser kann ausweichen.")), error("depthRatioLimit", param("slotDepth"), AtMost, param("slotWidth"), 3.0, ("The slot depth exceeds three times its width.", "Die Nuttiefe überschreitet das Dreifache der Nutbreite."))], table_limits(), edge_clearance("slotLength", 0.5, 0.75)].concat(),
                (150.0, 6.0e6)),
            capability("pocketMill", ("Pocket Mill", "Taschenfräsen"), ("Mills a round pocket or recess with an end mill.", "Fräst eine runde Tasche oder Vertiefung mit einem Schaftfräser."),
                MeasureRecipe::PocketCut { diameter: s("endmillDiameter"), depth: s("pocketDepth") },
                [vec![length("endmillDiameter", ("End Mill Diameter", "Schaftfräserdurchmesser"), 0.016, 0.003, 0.05, 0.001), length("pocketDepth", ("Pocket Depth", "Taschentiefe"), 0.016, 0.001, 0.08, 0.001)], table_parameters()].concat(),
                [vec![error("remainingThickness", stock(Height), AtLeast, param("pocketDepth"), 1.5, WEB), warning("depthRatio", param("pocketDepth"), AtMost, param("endmillDiameter"), 2.0, ("The pocket is deeper than twice the cutter diameter.", "Die Tasche ist tiefer als der doppelte Fräserdurchmesser.")), error("depthRatioLimit", param("pocketDepth"), AtMost, param("endmillDiameter"), 4.0, ("The pocket is deeper than four times the cutter diameter.", "Die Tasche ist tiefer als der vierfache Fräserdurchmesser."))], table_limits(), edge_clearance("endmillDiameter", 0.5, 1.0)].concat(),
                (120.0, 2.0e7)),
            capability("ballMill", ("Ball Mill", "Kugelfräsen"), ("Mills a spherical dimple with a ball-nose cutter.", "Fräst eine kugelförmige Mulde mit einem Kugelfräser."),
                MeasureRecipe::SphereCut { radius: s("ballRadius") },
                [vec![length("ballRadius", ("Ball Radius", "Kugelradius"), 0.008, 0.001, 0.025, 0.001)], table_parameters()].concat(),
                [vec![error("remainingThickness", stock(Height), AtLeast, param("ballRadius"), 2.0, WEB), warning("remainingThicknessRecommended", stock(Height), AtLeast, param("ballRadius"), 3.0, WEB)], table_limits(), edge_clearance("ballRadius", 1.0, 2.0)].concat(),
                (120.0, 2.0e7)),
        ]),
        machine("rivetGun", ("Blind Rivet Gun", "Blindnietgerät"), ("Pneumatic or battery blind-rivet tool for sheet assemblies.", "Pneumatisches oder Akku-Blindnietgerät für Blechverbindungen."), "plus", vec![capability(
            "blindRivet", ("Blind Rivet", "Blindniet setzen"), ("Sets a blind rivet that joins sheet from one side.", "Setzt einen Blindniet, der Bleche einseitig verbindet."),
            MeasureRecipe::BlindRivet { shank_radius: s("rivetRadius"), body_length: s("rivetLength"), mandrel_radius: s("mandrelRadius"), min_grip: s("minGrip"), max_grip: s("maxGrip"), min_radial_clearance: s("minRadialClearance"), max_radial_clearance: s("maxRadialClearance"), head_radius: s("headRadius"), head_height: s("headHeight"), upset_radius: s("upsetRadius"), upset_height: s("upsetHeight"), nose_radius: s("noseRadius"), nose_length: s("noseLength") },
            vec![length("rivetRadius", ("Rivet Radius", "Nietradius"), 0.0024, 0.0012, 0.005, 0.0001), length("rivetLength", ("Rivet Length", "Nietlänge"), 0.012, 0.006, 0.03, 0.001), length("mandrelRadius", ("Mandrel Radius", "Dornradius"), 0.00125, 0.0005, 0.003, 0.00005), length("minGrip", ("Minimum Grip", "Mindestklemmlänge"), 0.001, 0.0005, 0.01, 0.0005), length("maxGrip", ("Maximum Grip", "Maximale Klemmlänge"), 0.0096, 0.001, 0.025, 0.0001), length("minRadialClearance", ("Minimum Radial Clearance", "Minimales Radialspiel"), 0.00005, 0.00002, 0.0005, 0.00001), length("maxRadialClearance", ("Maximum Radial Clearance", "Maximales Radialspiel"), 0.0002, 0.00005, 0.001, 0.00001), length("headRadius", ("Factory Head Radius", "Setzkopfradius"), 0.00475, 0.002, 0.015, 0.00005), length("headHeight", ("Factory Head Height", "Setzkopfhöhe"), 0.001, 0.0005, 0.004, 0.0001), length("upsetRadius", ("Blind Head Radius", "Schließkopfradius"), 0.0038, 0.0015, 0.012, 0.0001), length("upsetHeight", ("Blind Head Height", "Schließkopfhöhe"), 0.002, 0.0005, 0.01, 0.0005), length("noseRadius", ("Nose Radius", "Mundstückradius"), 0.005, 0.0025, 0.02, 0.0005), length("noseLength", ("Nose Length", "Mundstücklänge"), 0.018, 0.005, 0.05, 0.001)],
            [vec![error("minimumThickness", stock(Height), AtLeast, constant(0.0005), 1.0, TOO_THIN)], edge_clearance("rivetRadius", 3.0, 4.0)].concat(),
            (15.0, 1.0e6))]),
        machine("abrasiveWaterjet", ("Abrasive Waterjet", "Abrasiv-Wasserstrahlanlage"), ("Garnet-laden high-pressure jet that cuts any metal cold, without a heat-affected zone.", "Granatbeladener Hochdruckstrahl, der jedes Metall kalt und ohne Wärmeeinflusszone trennt."), "sparkles", vec![capability(
            "waterjetCut", ("Waterjet Cut", "Wasserstrahlschnitt"), ("A straight edge-start pass with a cold abrasive jet.", "Gerader Kantenstartschnitt mit kaltem Abrasivstrahl."),
            MeasureRecipe::ThroughProfile { process: ProfileProcess::AbrasiveWaterjet, edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },
            [vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0012, 0.0008, 0.002, 0.0001), length("nozzleDiameter", ("Nozzle Diameter", "Düsendurchmesser"), 0.001, 0.0005, 0.002, 0.0001), length("standoff", ("Working Standoff", "Arbeitsabstand"), 0.002, 0.0005, 0.006, 0.0005), length("maxStandoff", ("Max Standoff", "Maximaler Arbeitsabstand"), 0.004, 0.002, 0.006, 0.0005), length("cutLength", ("Cut Length", "Schnittlänge"), 1.5, 0.1, 3.0, 0.1), length("maxCutThickness", ("Max Cut Thickness", "Maximale Schnittdicke"), 0.15, 0.002, 0.2, 0.002)], bed_parameters()].concat(),
            [vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight", stock(Height), AtMost, param("maxCutThickness"), 1.0, TOO_TALL), warning("qualityThickness", stock(Height), AtMost, param("maxCutThickness"), 0.5, ("The plate exceeds the thickness for a taper-free edge; reduce the feed rate.", "Das Blech überschreitet die Dicke für eine konusfreie Kante; Vorschub reduzieren.")), warning("thinFoil", stock(Height), AtLeast, constant(0.001), 1.0, ("Foil below 1 mm flutters in the jet; support it on a slat-free bed.", "Folie unter 1 mm flattert im Strahl; auf einer lamellenfreien Auflage abstützen."))], bed_limits()].concat(),
            (75.0, 3.0e6))]),
        machine("guillotineShear", ("Guillotine Shear", "Tafelschere"), ("Straight-blade shear that cuts sheet and thin plate in one stroke without chips.", "Geradmesser-Schere, die Blech und dünne Platten spanlos in einem Hub trennt."), "scissors", vec![capability(
            "shear", ("Shear Cut", "Scherschnitt"), ("Straight cut by a rake-angled blade; the blade gap must match the sheet thickness.", "Gerader Schnitt mit einem Messer mit Neigungswinkel; der Schneidspalt muss zur Blechdicke passen."),
            MeasureRecipe::ShearSheet { gap: s("shearGap"), length: s("bladeLength"), max_thickness: s("maxThickness"), rake: s("rakeAngle") },
            vec![length("shearGap", ("Shear Gap", "Schneidspalt"), 0.0005, 0.0002, 0.002, 0.0001), length("bladeLength", ("Blade Length", "Messerlänge"), 2.5, 1.0, 4.0, 0.25), length("maxThickness", ("Rated Mild-Steel Thickness", "Nenndicke Baustahl"), 0.006, 0.001, 0.025, 0.001), parameter("rakeAngle", ("Blade Rake", "Messerneigung"), 0.03490658503988659, ParameterUnit::Angle, 0.0, 0.08726646259971647, 0.008726646259971648)],
            vec![error("stockHeight", stock(Height), AtMost, param("maxThickness"), 1.0, TOO_TALL), warning("stainlessDerate", stock(Height), AtMost, param("maxThickness"), 0.7, ("The rating applies to mild steel; stainless steel and high-strength grades need about 70 % of it.", "Die Nennleistung gilt für Baustahl; Edelstahl und hochfeste Güten erlauben etwa 70 % davon.")), error("stockWidth", stock(Width), AtMost, param("bladeLength"), 1.0, TOO_WIDE), error("minimumThickness", stock(Height), AtLeast, constant(0.0005), 1.0, TOO_THIN), warning("gapTight", param("shearGap"), AtLeast, stock(Height), 0.05, ("The blade gap is below 5 % of the thickness; the blades wear fast and the edge burnishes.", "Der Schneidspalt liegt unter 5 % der Dicke; die Messer verschleißen schnell und die Kante glänzt ab.")), warning("gapWide", param("shearGap"), AtMost, stock(Height), 0.12, ("The blade gap exceeds 12 % of the thickness; expect a heavy burr and rollover.", "Der Schneidspalt überschreitet 12 % der Dicke; starker Grat und Kanteneinzug sind zu erwarten."))],
            (40.0, 1.0e6))]),
        machine("spotWelder", ("Resistance Spot Welder", "Widerstandspunktschweißgerät"), ("Stationary or gun-type welder that joins overlapping sheet with a weld nugget between two copper electrodes.", "Stationäres oder Zangen-Schweißgerät, das überlappende Bleche mit einem Schweißpunkt zwischen zwei Kupferelektroden verbindet."), "combine", vec![capability(
            "spotWeld", ("Spot Weld", "Punktschweißen"), ("Fuses a nugget through the sheet stack; the sheet must fit between the electrode arms.", "Verschmilzt einen Schweißpunkt durch das Blechpaket; das Blech muss zwischen die Elektrodenarme passen."),
            MeasureRecipe::SpotWeld { electrode_radius: s("electrodeRadius"), nugget_radius: s("nuggetRadius"), lower_penetration: s("lowerPenetration"), upper_penetration: s("upperPenetration"), stroke: s("stroke"), max_stack: s("maxStack"), throat_reach: s("throatDepth") },
            vec![length("nuggetRadius", ("Nugget Radius", "Schweißpunktradius"), 0.0025, 0.001, 0.0075, 0.0005), length("throatDepth", ("Throat Depth", "Ausladung"), 0.5, 0.1, 1.0, 0.05), length("electrodeRadius", ("Electrode Radius", "Elektrodenradius"), 0.006, 0.002, 0.012, 0.0005), length("lowerPenetration", ("Lower Penetration", "Untere Einbrandtiefe"), 0.0006, 0.0001, 0.003, 0.0001), length("upperPenetration", ("Upper Penetration", "Obere Einbrandtiefe"), 0.0008, 0.0001, 0.003, 0.0001), length("stroke", ("Electrode Stroke", "Elektrodenhub"), 0.01, 0.001, 0.06, 0.001), length("maxStack", ("Rated Stack", "Nennpaketdicke"), 0.004, 0.001, 0.006, 0.0005)],
            [vec![error("minimumThickness", stock(Height), AtLeast, constant(0.0005), 1.0, TOO_THIN), error("maximumThickness", stock(Height), AtMost, constant(0.003), 1.0, ("Resistance spot welding is limited to about 3 mm per sheet.", "Das Widerstandspunktschweißen ist auf etwa 3 mm pro Blech begrenzt.")), error("nuggetSize", param("nuggetRadius"), AtLeast, stock(Height), 0.75, ("The nugget diameter is below 1.5 times the sheet thickness; the joint would shear off.", "Der Punktdurchmesser liegt unter dem 1,5-fachen der Blechdicke; die Verbindung würde abscheren.")), warning("nuggetSizeRecommended", param("nuggetRadius"), AtLeast, stock(Height), 1.25, ("The nugget diameter is below 2.5 times the sheet thickness; the joint is weak.", "Der Punktdurchmesser liegt unter dem 2,5-fachen der Blechdicke; die Verbindung ist schwach."))], edge_clearance("nuggetRadius", 3.0, 5.0)].concat(),
            (20.0, 1.0e6))]),
        machine("pressBrake", ("Press Brake", "Abkantpresse"), ("Hydraulic press brake that bends sheet and plate along a straight line between punch and V-die.", "Hydraulische Abkantpresse, die Blech und Platten zwischen Stempel und V-Gesenk entlang einer Geraden biegt."), "layers", vec![capability(
            "airBend", ("Air Bend", "Freibiegen"), ("Forms a sheet at the specified inside radius and final angle; the ideal stroke follows the die opening and sheet thickness.", "Formt ein Blech mit angegebenem Innenradius und Endwinkel; der ideale Hub folgt aus Gesenköffnung und Blechdicke."),
            MeasureRecipe::AirBend { die_opening: s("dieOpening"), bend_length: s("bendLength"), max_stroke: s("maxStroke"), bend_radius: s("bendRadius"), bend_angle: s("bendAngle"), max_thickness: s("maxThickness"), table_length: s("tableLength") },
            vec![length("dieOpening", ("V-Die Opening", "Gesenköffnung"), 0.032, 0.004, 0.2, 0.002), length("bendLength", ("Bend Length", "Biegelänge"), 1.0, 0.05, 4.0, 0.05), length("maxStroke", ("Maximum Stroke", "Maximalhub"), 0.03, 0.0005, 0.1, 0.0005), length("bendRadius", ("Inside Bend Radius", "Biegeinnenradius"), 0.008, 0.0005, 0.05, 0.0005), parameter("bendAngle", ("Bend Angle", "Biegewinkel"), 1.5707963267948966, ParameterUnit::Angle, 0.0, 2.792526803190927, 0.017453292519943295), length("maxThickness", ("Rated Sheet Thickness", "Nenn-Blechdicke"), 0.01, 0.001, 0.03, 0.001), length("tableLength", ("Table Length", "Tischlänge"), 3.0, 1.0, 4.0, 0.1)],
            vec![error("stockHeight", stock(Height), AtMost, param("maxThickness"), 1.0, TOO_TALL), error("stockWidth", stock(Width), AtMost, param("tableLength"), 1.0, TOO_WIDE), error("bendLengthWithinTable", param("bendLength"), AtMost, param("tableLength"), 1.0, ("The bend line is longer than the press table.", "Die Biegelinie ist länger als der Pressentisch.")), error("minimumThickness", stock(Height), AtLeast, constant(0.0005), 1.0, TOO_THIN),
                error("minBendRadius", param("bendRadius"), AtLeast, stock(Height), 1.0, ("The inside bend radius is below the sheet thickness; the outer fibre would crack.", "Der Biegeinnenradius liegt unter der Blechdicke; die Außenfaser würde reißen.")),
                warning("minBendRadiusRecommended", param("bendRadius"), AtLeast, stock(Height), 1.5, ("The inside bend radius is below 1.5 times the thickness; hard or stainless grades may crack.", "Der Biegeinnenradius liegt unter dem 1,5-fachen der Dicke; harte oder rostfreie Güten können reißen.")),
                error("dieOpening", param("dieOpening"), AtLeast, stock(Height), 6.0, ("The V-die opening is below 6 times the thickness; the press force becomes excessive.", "Die Gesenköffnung liegt unter dem 6-fachen der Dicke; die Presskraft wird unzulässig hoch.")),
                warning("dieOpeningRecommended", param("dieOpening"), AtLeast, stock(Height), 8.0, ("The V-die opening is below 8 times the thickness; the bend line is marked.", "Die Gesenköffnung liegt unter dem 8-fachen der Dicke; die Biegelinie zeichnet sich ab.")),
                warning("dieOpeningWide", param("dieOpening"), AtMost, stock(Height), 12.0, ("The V-die opening exceeds 12 times the thickness; the radius grows and short flanges slip in.", "Die Gesenköffnung überschreitet das 12-fache der Dicke; der Radius wächst und kurze Schenkel rutschen ein.")),
                error("flangeLength", edge(), AtLeast, param("dieOpening"), 0.7, ("The flange is shorter than 0.7 times the die opening; the sheet would slip into the die.", "Der Schenkel ist kürzer als das 0,7-fache der Gesenköffnung; das Blech würde ins Gesenk rutschen.")),
                warning("flangeLengthRecommended", edge(), AtLeast, param("dieOpening"), 1.0, ("The flange is shorter than the die opening; the bend is hard to hold accurately.", "Der Schenkel ist kürzer als die Gesenköffnung; die Biegung ist schwer maßhaltig zu halten."))],
            (90.0, 1.0e6))]),
        machine("deburringMachine", ("Deburring Machine", "Entgratmaschine"), ("Brush, belt and cutter station that breaks sharp edges and removes burrs after cutting.", "Bürsten-, Band- und Fräsestation, die scharfe Kanten bricht und Grate nach dem Schneiden entfernt."), "layers", vec![
            capability("chamferEdge", ("Break Edge", "Kante brechen"), ("Chamfers the sheet edge along its length; the pass must sit on an edge.", "Fast die Blechkante auf ganzer Länge an; der Durchgang muss an einer Kante liegen."),
                MeasureRecipe::SlotCut { width: s("chamferWidth"), length: s("edgeLength"), depth: s("chamferDepth") },
                vec![length("chamferWidth", ("Chamfer Width", "Fasenbreite"), 0.0015, 0.0005, 0.005, 0.0005), length("edgeLength", ("Edge Length", "Kantenlänge"), 0.1, 0.02, 1.0, 0.01), length("chamferDepth", ("Chamfer Depth", "Fasentiefe"), 0.001, 0.0005, 0.005, 0.0005)],
                vec![error("minimumThickness", stock(Height), AtLeast, constant(0.001), 1.0, TOO_THIN), error("remainingThickness", stock(Height), AtLeast, param("chamferDepth"), 4.0, WEB), error("chamferGeometry", param("chamferDepth"), AtMost, param("chamferWidth"), 1.0, ("The chamfer is deeper than it is wide; it would undercut the edge.", "Die Fase ist tiefer als breit; sie würde die Kante unterschneiden.")), warning("smallPart", stock(MinDimension), AtLeast, constant(0.01), 1.0, SMALL_PART), warning("atEdge", edge(), AtMost, param("chamferWidth"), 4.0, ("The pass is not on an edge; it would score the flat face.", "Der Durchgang liegt nicht an einer Kante; er würde die ebene Fläche anritzen."))],
                (20.0, 6.0e7)),
            capability("holeDeburr", ("Deburr Hole", "Bohrung entgraten"), ("Countersinks the rim of a drilled hole to remove the exit burr.", "Senkt den Rand einer Bohrung an, um den Austrittsgrat zu entfernen."),
                MeasureRecipe::CountersinkCut { bore: s("holeDiameter"), cutter: s("cutterDiameter"), depth: s("chamferDepth"), angle: s("includedAngle") },
                vec![length("holeDiameter", ("Hole Diameter", "Bohrungsdurchmesser"), 0.006, 0.001, 0.03, 0.001), length("cutterDiameter", ("Cutter Diameter", "Senkerdurchmesser"), 0.012, 0.004, 0.04, 0.001), length("chamferDepth", ("Chamfer Depth", "Fasentiefe"), 0.001, 0.0005, 0.005, 0.0005), parameter("includedAngle", ("Included Angle", "Spitzenwinkel"), std::f64::consts::FRAC_PI_2, ParameterUnit::Angle, std::f64::consts::PI / 18.0, 3.0, std::f64::consts::PI / 360.0)],
                [vec![error("minimumThickness", stock(Height), AtLeast, constant(0.001), 1.0, TOO_THIN), error("remainingThickness", stock(Height), AtLeast, param("chamferDepth"), 4.0, WEB), warning("depthRatio", param("chamferDepth"), AtMost, param("cutterDiameter"), 0.25, ("The countersink is deep relative to its diameter; it would chatter and enlarge the hole.", "Die Senkung ist im Verhältnis zum Durchmesser tief; sie würde rattern und die Bohrung aufweiten."))], edge_clearance("cutterDiameter", 0.5, 1.0)].concat(),
                (20.0, 4.0e7)),
        ]),
        machine("powderCoater", ("Powder Coating Line", "Pulverbeschichtungsanlage"), ("Electrostatic spray booth with a cure oven for a durable, solvent-free paint film.", "Elektrostatische Spritzkabine mit Einbrennofen für einen robusten, lösemittelfreien Lackfilm."), "layers", vec![capability(
            "powderCoat", ("Powder Coat", "Pulverbeschichten"), ("Sprays and cures a powder film; the part must fit the oven and survive about 200 °C.", "Sprüht und härtet einen Pulverfilm; das Teil muss in den Ofen passen und etwa 200 °C überstehen."),
            MeasureRecipe::BoxAttach { width: s("coatWidth"), depth: s("coatDepth"), height: s("filmThickness") },
            vec![length("coatWidth", ("Coated Width", "Beschichtete Breite"), 0.2, 0.05, 2.0, 0.05), length("coatDepth", ("Coated Depth", "Beschichtete Tiefe"), 0.2, 0.05, 2.0, 0.05), length("filmThickness", ("Film Thickness", "Schichtdicke"), 0.0001, 0.00004, 0.0003, 0.00002), parameter("cureTime", ("Cure Time", "Einbrennzeit"), 1200.0, ParameterUnit::Duration, 300.0, 7200.0, 60.0), length("ovenWidth", ("Oven Width", "Ofenbreite"), 1.2, 0.5, 2.5, 0.1), length("ovenDepth", ("Oven Depth", "Ofentiefe"), 3.0, 1.0, 6.0, 0.5), length("ovenHeight", ("Oven Height", "Ofenhöhe"), 1.5, 0.5, 3.0, 0.1)],
            vec![error("ovenWidth", stock(Width), AtMost, param("ovenWidth"), 1.0, TOO_WIDE), error("ovenDepth", stock(Depth), AtMost, param("ovenDepth"), 1.0, TOO_DEEP), error("ovenHeight", stock(Height), AtMost, param("ovenHeight"), 1.0, TOO_TALL), error("thinPartWarp", stock(MinDimension), AtLeast, constant(0.0008), 1.0, ("Parts thinner than 0.8 mm warp in the 200 °C cure oven.", "Teile unter 0,8 mm verziehen sich im 200-°C-Einbrennofen.")),
                error("underCured", param("cureTime"), AtLeast, constant(600.0), 1.0, ("The cure time is below 10 minutes; the film stays soft and does not cross-link.", "Die Einbrennzeit liegt unter 10 Minuten; der Film bleibt weich und vernetzt nicht.")), warning("cureTimeRecommended", param("cureTime"), AtLeast, constant(900.0), 1.0, ("The cure time is below 15 minutes; heavy parts may stay under-cured.", "Die Einbrennzeit liegt unter 15 Minuten; schwere Teile können untergehärtet bleiben.")), warning("overBaked", param("cureTime"), AtMost, constant(2400.0), 1.0, ("The cure time exceeds 40 minutes; light colours yellow.", "Die Einbrennzeit überschreitet 40 Minuten; helle Farbtöne vergilben.")),
                warning("filmThin", param("filmThickness"), AtLeast, constant(0.00006), 1.0, ("The film is thinner than 60 µm; corrosion protection is poor.", "Der Film ist dünner als 60 µm; der Korrosionsschutz ist gering.")), warning("filmThick", param("filmThickness"), AtMost, constant(0.00015), 1.0, ("The film is thicker than 150 µm; expect orange peel.", "Der Film ist dicker als 150 µm; Orangenhaut ist zu erwarten.")), error("filmCracks", param("filmThickness"), AtMost, constant(0.00025), 1.0, ("The film is thicker than 250 µm; it would crack and flake.", "Der Film ist dicker als 250 µm; er würde reißen und abplatzen."))],
            (180.0, 3.0e7))]),
        machine("galvanizingKettle", ("Galvanizing Kettle", "Verzinkungskessel"), ("Molten zinc bath at about 450 °C for hot-dip galvanizing of fabricated steel; closed hollow sections need vent holes.", "Zinkschmelzbad bei etwa 450 °C zum Feuerverzinken gefertigter Stahlteile; geschlossene Hohlprofile benötigen Entlüftungsbohrungen."), "layers", vec![capability(
            "hotDipGalvanize", ("Hot-Dip Galvanize", "Feuerverzinken"), ("Dips the steel into the zinc bath; the zinc layer grows with the steel thickness.", "Taucht den Stahl in das Zinkbad; die Zinkschicht wächst mit der Stahldicke."),
            MeasureRecipe::BoxAttach { width: s("coatWidth"), depth: s("coatDepth"), height: s("zincThickness") },
            vec![length("coatWidth", ("Coated Width", "Beschichtete Breite"), 0.2, 0.05, 2.0, 0.05), length("coatDepth", ("Coated Depth", "Beschichtete Tiefe"), 0.2, 0.05, 2.0, 0.05), length("zincThickness", ("Zinc Thickness", "Zinkschichtdicke"), 0.000085, 0.000045, 0.0002, 0.000005), parameter("immersionTime", ("Immersion Time", "Tauchzeit"), 300.0, ParameterUnit::Duration, 60.0, 1200.0, 30.0), length("kettleLength", ("Kettle Length", "Kessellänge"), 6.0, 2.0, 16.0, 0.5), length("kettleWidth", ("Kettle Width", "Kesselbreite"), 1.2, 0.5, 2.0, 0.1), length("kettleDepth", ("Kettle Depth", "Kesseltiefe"), 2.0, 1.0, 4.0, 0.5)],
            vec![error("kettleLength", stock(MaxDimension), AtMost, param("kettleLength"), 1.0, ("The part is longer than the zinc kettle.", "Das Teil ist länger als der Zinkkessel.")), error("kettleWidth", stock(Width), AtMost, param("kettleWidth"), 1.0, TOO_WIDE), error("kettleDepth", stock(Height), AtMost, param("kettleDepth"), 1.0, TOO_TALL), error("thinSheet", stock(Height), AtLeast, constant(0.001), 1.0, ("Sheet below 1 mm warps in the 450 °C zinc bath.", "Blech unter 1 mm verzieht sich im 450-°C-Zinkbad.")), warning("thinSheetRecommended", stock(Height), AtLeast, constant(0.003), 1.0, ("Steel below 3 mm distorts when dipped; stiffen it or choose powder coating.", "Stahl unter 3 mm verzieht sich beim Tauchen; versteifen oder Pulverbeschichtung wählen.")),
                error("underImmersed", param("immersionTime"), AtLeast, constant(120.0), 1.0, ("The immersion time is below 2 minutes; the alloy layer does not form.", "Die Tauchzeit liegt unter 2 Minuten; die Legierungsschicht bildet sich nicht.")), warning("overImmersed", param("immersionTime"), AtMost, constant(900.0), 1.0, ("The immersion time exceeds 15 minutes; the zinc layer turns brittle and grey.", "Die Tauchzeit überschreitet 15 Minuten; die Zinkschicht wird spröde und grau.")),
                warning("isoThickness", param("zincThickness"), AtLeast, stock(Height), 0.014, ("The zinc layer is below the ISO 1461 minimum for this steel thickness.", "Die Zinkschicht liegt unter dem Mindestwert nach ISO 1461 für diese Stahldicke."))],
            (240.0, 2.0e7))]),
    ]
}

impl MachineCatalog for MetalCatalog {
    fn catalog_id(&self) -> &str {
        "metal"
    }

    fn label(&self) -> &CatalogText {
        static LABEL: std::sync::OnceLock<CatalogText> = std::sync::OnceLock::new();
        LABEL.get_or_init(|| text(("Metal", "Metall")))
    }

    fn icon_id(&self) -> &str {
        "wrench"
    }

    fn machines(&self) -> Vec<WorkshopMachine> {
        machines()
    }
}

pub fn catalog() -> MetalCatalog {
    MetalCatalog
}
//#endregion 🔖️Catalog

//#region 🔖️Bundle
const EXTENSION_ID: &str = "process-extension-metal";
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
    let catalog = MetalCatalog;
    let bundle = ExtensionBundle::new(EXTENSION_ID, semio_plugin::LocalizedLabel::native("Process Metal Machines", "Prozess Metallmaschinen"), env!("CARGO_PKG_VERSION")).extends("process").depends_on("process", semio_framework::tree_pin!());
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
