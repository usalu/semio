//! 🏠️ Authored DIN 4108-3 roof evidence under Figures 8 and 11 through 14 and the inverted-roof criterion.

use semio_s_artifact_norm_din4108_construction_rules::{
    FoamRafterRoof, InvertedRoofResistance, above_structure_roof_limits, above_structure_waterproofing, fibre_rafter_roof_limits, foam_rafter_roof_limits, foam_roof_diffusion_limits, inverted_roof_resistance, joist_roof_diffusion, joist_roof_limits, retrofit_roof_layers, under_rafter_roof_limits, variable_roof_limits,
};
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, CaseValues, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId, ndp_common, record_ndp_reads};

const STANDARD: &str = "DIN 4108-3:2024-03";
const ROOF_VARIABLE_ENTRY: &str = "DINA-12";

const INVERTED_ROOF_ENTRY: &str = "DINA-13";

const JOIST_ROOF_ENTRY: &str = "DINA-14";

const UNDER_RAFTER_ROOF_ENTRY: &str = "DINA-15";

const RETROFIT_ROOF_ENTRY: &str = "DINA-16";

const ABOVE_STRUCTURE_ROOF_ENTRY: &str = "DINA-17";

const FIBRE_RAFTER_ROOF_ENTRY: &str = "DINA-18";

const FOAM_RAFTER_ROOF_ENTRY: &str = "DINA-19";

const FOAM_ROOF_DIFFUSION_ENTRY: &str = "DINA-20";

const AAC_ROOF_ENTRY: &str = "DINA-25";
const ROOF_EVIDENCE_CHOICES: &[InputChoice] = &[
    InputChoice::new("yes", "Confirmed", "Bestätigt"),
    InputChoice::new("no", "Condition not met", "Bedingung nicht erfüllt"),
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
];

const ENTRIES: &[CaseEntry] = &[
    CaseEntry {
        id: FIBRE_RAFTER_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.3–5.3.4.2.4 / Figures 6 and 7",
        en: "Above-rafter fibre insulation under Figures 6 and 7", de: "Aufsparrendämmung aus Faserdämmplatten nach Bild 6 und 7",
        inputs: &["fibre_roof_figure", "fibre_roof_basis", "fibre_roof_record", "fibre_roof_underlay", "fibre_roof_underlay_sd", "fibre_roof_above_r", "fibre_roof_airtight_sd", "fibre_roof_cavity", "fibre_roof_inside_r", "fibre_roof_inside_sd", "fibre_roof_cover"], geometry: None,
    },
    CaseEntry {
        id: FOAM_RAFTER_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.5–5.3.4.2.7 / Figures 8–10",
        en: "Above-rafter rigid foam under Figures 8 through 10", de: "Aufsparrendämmung aus Hartschaum nach Bild 8 bis 10",
        inputs: &["foam_roof_figure", "foam_roof_basis", "foam_roof_record", "foam_roof_cavity_material", "foam_roof_exterior_sd", "foam_roof_foam_sd", "foam_roof_thickness", "foam_roof_cavity_r", "foam_roof_cavity_share", "foam_roof_cover", "foam_roof_rafter_visibility"], geometry: None,
    },
    CaseEntry {
        id: FOAM_ROOF_DIFFUSION_ENTRY, part: STANDARD, clause: "5.3.4.2.1 and 5.3.4.2.5–5.3.4.2.7",
        en: "Airtight and room-side layers for Figures 8 through 10", de: "Luftdichtheits- und raumseitige Schichten nach Bild 8 bis 10",
        inputs: &["foam_diffusion_figure", "foam_diffusion_basis", "foam_diffusion_record", "foam_diffusion_mode", "foam_diffusion_air_sd", "foam_diffusion_lining_sd", "foam_diffusion_room_share"], geometry: None,
    },
    CaseEntry {
        id: ROOF_VARIABLE_ENTRY, part: STANDARD, clause: "5.3.4.2.1 / Table 4",
        en: "Variable vapour-control layer in Figures 8, 11 and 14", de: "Feuchtevariable Dampfbremse nach Bild 8, 11 und 14",
        inputs: &["variable_roof_figure", "variable_roof_basis", "variable_roof_report", "variable_roof_wet_rh", "variable_roof_wet_sd", "variable_roof_dry_rh", "variable_roof_dry_sd", "variable_roof_room_r", "variable_roof_total_r"], geometry: None,
    },
    CaseEntry {
        id: RETROFIT_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.8 / Figure 11",
        en: "Layer dimensions and roof covering for a Figure 11 retrofit", de: "Schichtabmessungen und Deckung bei einer Sanierung nach Bild 11",
        inputs: &["retrofit_roof_basis", "retrofit_roof_record", "retrofit_roof_underlay_sd", "retrofit_roof_boards", "retrofit_roof_wool", "retrofit_roof_rafters", "retrofit_roof_cover", "retrofit_roof_above_material", "retrofit_roof_above_thickness", "retrofit_roof_compression"], geometry: None,
    },
    CaseEntry {
        id: UNDER_RAFTER_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.1 / 5.3.4.2.9",
        en: "Diffusion and resistance limits for a Figure 12 roof", de: "Diffusions- und Widerstandsgrenzen für ein Dach nach Bild 12",
        inputs: &["under_rafter_basis", "under_rafter_record", "under_rafter_outboard_sd", "under_rafter_insulation_sd", "under_rafter_room_share"], geometry: None,
    },
    CaseEntry {
        id: ABOVE_STRUCTURE_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.10 / Figure 13",
        en: "Insulation above the supporting structure in Figure 13", de: "Dämmebene oberhalb der Tragkonstruktion nach Bild 13",
        inputs: &["above_roof_basis", "above_roof_record", "above_roof_route", "above_roof_sd", "above_roof_insulation_sd", "above_roof_timber", "above_roof_share", "above_roof_cover", "above_roof_waterproofing_sd"], geometry: None,
    },
    CaseEntry {
        id: JOIST_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.11 / Figure 14",
        en: "Building height and insulation share in a Figure 14 roof", de: "Gebäudehöhe und Dämmanteil beim Dach nach Bild 14",
        inputs: &["joist_roof_basis", "joist_roof_record", "joist_roof_height", "joist_roof_share", "joist_roof_cover", "joist_roof_absorptance", "joist_roof_layer2_sd", "joist_roof_layer4_sd", "joist_roof_layer3_sd", "joist_roof_layer3_record"], geometry: None,
    },
    CaseEntry {
        id: AAC_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.12",
        en: "Waterproofed aerated-concrete roof", de: "Abgedichtetes Porenbetondach",
        inputs: &["aac_roof_record", "aac_roof_build_up", "aac_roof_waterproofing", "aac_roof_no_vapour", "aac_roof_no_insulation"], geometry: None,
    },
    CaseEntry {
        id: INVERTED_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.13",
        en: "Inverted roof with a lightweight supporting construction", de: "Umkehrdach mit leichter Unterkonstruktion",
        inputs: &["inverted_roof_basis", "inverted_roof_record", "inverted_roof_mass", "inverted_roof_resistance"], geometry: None,
    },
];

const INPUTS: &[InputSpec] = &[
    InputSpec::choice("fibre_roof_figure", "Roof construction figure", "Bild des Dachaufbaus", &[
        InputChoice::new("6", "Figure 6, without the still air layer", "Bild 6, ohne ruhende Luftschicht"),
        InputChoice::new("7", "Figure 7, with the still air layer", "Bild 7, mit ruhender Luftschicht"),
    ]).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::choice("fibre_roof_basis", "Documented selected roof assembly", "Nachgewiesener gewählter Dachaufbau", &[
        InputChoice::new("confirmed", "Layer sequence, ventilation and EN 13162 or EN 13171 above-rafter insulation documented", "Schichtfolge, Belüftung und Aufsparrendämmung nach EN 13162 oder EN 13171 nachgewiesen"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::text("fibre_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::choice("fibre_roof_underlay", "Additional underlay", "Zusätzliche Unterdeckung", &[
        InputChoice::new("present", "Present", "Vorhanden"), InputChoice::new("absent", "Absent", "Nicht vorhanden"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_underlay_sd", "Additional underlay s_d when present", "s_d-Wert der zusätzlichen Unterdeckung, sofern vorhanden", UnitId::Metre).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_above_r", "Above-rafter insulation thermal resistance", "Wärmedurchlasswiderstand der Aufsparrendämmung", UnitId::SquareMetreKelvinPerWatt).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_airtight_sd", "Above-rafter airtight layer s_d", "s_d-Wert der Luftdichtheitsschicht oberhalb der Sparren", UnitId::Metre).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_cavity", "Still air layer thickness in Figure 7", "Dicke der ruhenden Luftschicht nach Bild 7", UnitId::Metre).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_inside_r", "Combined between-rafter insulation and room lining resistance", "Wärmedurchlasswiderstand von Zwischensparrendämmung und raumseitiger Bekleidung zusammen", UnitId::SquareMetreKelvinPerWatt).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::number("fibre_roof_inside_sd", "Combined room-side diffusion-control and lining s_d", "s_d-Wert der raumseitigen Diffusionsschutzschicht zusammen mit der Bekleidung", UnitId::Metre).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::choice("fibre_roof_cover", "Roof-covering colour under Table D.2", "Farbton der Dachdeckung oder Abdichtung nach Tabelle D.2", &[
        InputChoice::new("medium-dark", "Medium or darker", "Mittel oder dunkler"), InputChoice::new("light", "Light or lighter", "Hell oder heller"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FIBRE_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_roof_figure", "Roof construction figure", "Bild des Dachaufbaus", &[
        InputChoice::new("8", "Figure 8, airtightness layer below the rafters", "Bild 8, Luftdichtheitsschicht unter den Sparren"),
        InputChoice::new("9", "Figure 9, airtightness layer above and no sheathing", "Bild 9, Luftdichtheitsschicht oberhalb und ohne Schalung"),
        InputChoice::new("10", "Figure 10, airtightness layer above with sheathing", "Bild 10, Luftdichtheitsschicht oberhalb mit Schalung"),
    ]).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_roof_basis", "Documented selected roof assembly", "Nachgewiesener gewählter Dachaufbau", &[
        InputChoice::new("confirmed", "Layer sequence, ventilation and EN 13165 PU or EN 13166 PF above-rafter insulation documented", "Schichtfolge, Belüftung und Aufsparrendämmung aus PU nach EN 13165 oder PF nach EN 13166 nachgewiesen"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::text("foam_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_roof_cavity_material", "Between-rafter insulation material", "Dämmstoff zwischen den Sparren", &[
        InputChoice::new("mineral-wool", "Mineral wool, EN 13162", "Mineralwolle nach EN 13162"),
        InputChoice::new("wood-fibre", "Wood fibre, EN 13171", "Holzfaser nach EN 13171"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::number("foam_roof_exterior_sd", "Exterior underlay s_d", "Äußerer s_d-Wert der Unterdeckung", UnitId::Metre).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::number("foam_roof_foam_sd", "Above-rafter insulation s_d", "s_d-Wert der Aufsparrendämmung", UnitId::Metre).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::number("foam_roof_thickness", "Above-rafter insulation thickness", "Dicke der Aufsparrendämmung", UnitId::Metre).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::number("foam_roof_cavity_r", "Combined between-rafter insulation and room lining resistance", "Wärmedurchlasswiderstand von Zwischensparrendämmung und raumseitiger Bekleidung zusammen", UnitId::SquareMetreKelvinPerWatt).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::number("foam_roof_cavity_share", "Share of total resistance from between-rafter insulation and room lining", "Anteil von Zwischensparrendämmung und raumseitiger Bekleidung am Gesamtwiderstand", UnitId::Percent).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_roof_cover", "Roof-covering colour under Table D.2", "Farbton der Dachdeckung oder Abdichtung nach Tabelle D.2", &[
        InputChoice::new("medium-dark", "Medium or darker", "Mittel oder dunkler"), InputChoice::new("light", "Light or lighter", "Hell oder heller"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_roof_rafter_visibility", "Rafter visibility in Figure 10", "Sichtbarkeit der Sparren nach Bild 10", &[
        InputChoice::new("visible", "Exposed", "Sichtbar"), InputChoice::new("concealed", "Concealed", "Verdeckt"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FOAM_RAFTER_ROOF_ENTRY),
    InputSpec::choice("foam_diffusion_figure", "Roof construction figure", "Bild des Dachaufbaus", &[
        InputChoice::new("8", "Figure 8", "Bild 8"), InputChoice::new("9", "Figure 9", "Bild 9"), InputChoice::new("10", "Figure 10", "Bild 10"),
    ]).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("foam_diffusion_basis", "Documented selected roof assembly and layers", "Nachgewiesener gewählter Dachaufbau mit seinen Schichten", &[
        InputChoice::new("confirmed", "Selected figure and layer positions confirmed", "Gewähltes Bild und Schichtlagen bestätigt"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::text("foam_diffusion_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("foam_diffusion_mode", "Reference for the Figure 8 airtight layer", "Art des s_d-Werts der Luftdichtheitsschicht nach Bild 8", &[
        InputChoice::new("constant", "Constant s_d", "Konstanter s_d-Wert"),
        InputChoice::new("variable", "Variable s_d under Table 4", "Variabler s_d-Wert nach Tabelle 4"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::number("foam_diffusion_air_sd", "Diffusion thickness of the documented airtightness layer", "s_d-Wert der nachgewiesenen Luftdichtheitsschicht", UnitId::Metre).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::number("foam_diffusion_lining_sd", "Room lining s_d in Figures 9 and 10", "s_d-Wert der raumseitigen Bekleidung nach Bild 9 und 10", UnitId::Metre).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::number("foam_diffusion_room_share", "Figure 10 room-side resistance share in the bay with the lowest total", "Raumseitiger Widerstandsanteil im Gefach mit dem kleinsten Gesamtwiderstand nach Bild 10", UnitId::Percent).scope(FOAM_ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("variable_roof_figure", "Roof construction figure", "Bild des Dachaufbaus", &[
        InputChoice::new("8", "Figure 8", "Bild 8"), InputChoice::new("11", "Figure 11", "Bild 11"), InputChoice::new("14", "Figure 14", "Bild 14"),
    ]).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::choice("variable_roof_basis", "Documented applicability", "Nachgewiesene Anwendbarkeit", &[
        InputChoice::new("confirmed", "Selected figure and variable vapour-control layer verified", "Gewähltes Bild und feuchtevariable Dampfbremse nachgewiesen"),
        InputChoice::new("unconfirmed", "Application unconfirmed", "Anwendung unbestätigt"),
    ]).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::text("variable_roof_report", "Roof assessment and product test reference", "Dachbeurteilung und Produktprüfnachweis").scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_wet_rh", "Mean relative humidity of the wet test", "Mittlere relative Luftfeuchte der Feuchtprüfung", UnitId::Percent).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_wet_sd", "Wet-test s_d", "s_d der Feuchtprüfung", UnitId::Metre).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_dry_rh", "Mean relative humidity of the dry test", "Mittlere relative Luftfeuchte der Trockenprüfung", UnitId::Percent).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_dry_sd", "Dry-test s_d", "s_d der Trockenprüfung", UnitId::Metre).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_room_r", "Figure 11 room-side layer resistance in the bay with lowest total resistance", "Raumseitiger Schichtwiderstand im Gefach mit dem kleinsten Gesamtwiderstand nach Bild 11", UnitId::SquareMetreKelvinPerWatt).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::number("variable_roof_total_r", "Figure 11 total layer resistance in the same bay", "Gesamter Schichtwiderstand desselben Gefachs nach Bild 11", UnitId::SquareMetreKelvinPerWatt).scope(ROOF_VARIABLE_ENTRY),
    InputSpec::choice("retrofit_roof_basis", "Documented Figure 11 retrofit", "Nachgewiesene Dachsanierung nach Bild 11", &[
        InputChoice::new("confirmed", "Existing roof with layers identified and vapour-control layer installed from above the rafters", "Bestandsdach mit bezeichneten Schichten und von außen über die Sparren geführter Dampfbremse"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::text("retrofit_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(RETROFIT_ROOF_ENTRY),
    InputSpec::number("retrofit_roof_underlay_sd", "Underlay s_d", "s_d-Wert der Unterdeckung", UnitId::Metre).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::number("retrofit_roof_boards", "Nominal solid-wood board thickness", "Nenndicke der Vollholz-Brettschalung", UnitId::Metre).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::number("retrofit_roof_wool", "Between-rafter mineral wool thickness", "Dicke der Mineralwolle-Zwischensparrendämmung", UnitId::Metre).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::number("retrofit_roof_rafters", "Timber rafter height", "Höhe der Holzsparren", UnitId::Metre).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::choice("retrofit_roof_cover", "Roof-covering colour under Table D.2", "Farbton der Dachdeckung oder Abdichtung nach Tabelle D.2", &[
        InputChoice::new("medium-dark", "Medium or darker", "Mittel oder dunkler"),
        InputChoice::new("light", "Light or lighter", "Hell oder heller"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::choice("retrofit_roof_above_material", "Above-rafter insulation material", "Dämmstoff oberhalb der Sparren", &[
        InputChoice::new("fibre", "EN 13171 wood fibre or EN 13162 mineral wool", "Holzfaser nach EN 13171 oder Mineralwolle nach EN 13162"),
        InputChoice::new("foam", "EN 13165 mineral-fleece-faced PU or EN 13166 PF", "Mineralvlieskaschiertes PU nach EN 13165 oder PF nach EN 13166"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::number("retrofit_roof_above_thickness", "Thickness of the above-rafter foam insulation when used", "Dicke der Aufsparrendämmung aus Hartschaum, sofern verwendet", UnitId::Metre).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::choice("retrofit_roof_compression", "Continuous linear compression of the vapour-control layer documented", "Durchgehende lineare Anpressung der Dampfbremse nachgewiesen", ROOF_EVIDENCE_CHOICES).scope(RETROFIT_ROOF_ENTRY),
    InputSpec::choice("under_rafter_basis", "Documented Figure 12 assembly", "Nachgewiesener Aufbau nach Bild 12", &[
        InputChoice::new("confirmed", "Non-ventilated roof with EN 13165 PU under-rafter insulation and documented Figure 12 layers", "Nicht belüftetes Dach mit PU-Untersparrendämmung nach EN 13165 und nachgewiesenen Schichten nach Bild 12"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(UNDER_RAFTER_ROOF_ENTRY),
    InputSpec::text("under_rafter_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(UNDER_RAFTER_ROOF_ENTRY),
    InputSpec::number("under_rafter_outboard_sd", "Exterior s_d for the documented roof build-up", "Äußerer s_d-Wert des nachgewiesenen Dachaufbaus", UnitId::Metre).scope(UNDER_RAFTER_ROOF_ENTRY),
    InputSpec::number("under_rafter_insulation_sd", "PU under-rafter insulation s_d", "s_d-Wert der PU-Untersparrendämmung", UnitId::Metre).scope(UNDER_RAFTER_ROOF_ENTRY),
    InputSpec::number("under_rafter_room_share", "Room-side resistance share in the bay with the lowest total", "Raumseitiger Widerstandsanteil im Gefach mit dem kleinsten Gesamtwiderstand", UnitId::Percent).scope(UNDER_RAFTER_ROOF_ENTRY),
    InputSpec::choice("above_roof_basis", "Documented Figure 13 assembly", "Nachgewiesener Aufbau nach Bild 13", &[
        InputChoice::new("confirmed", "Waterproofed roof with insulation above the load-bearing structure", "Abgedichtetes Dach mit Dämmung oberhalb der Tragkonstruktion"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::text("above_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::choice("above_roof_route", "Room-side vapour-control construction", "Raumseitige Diffusionsschutzkonstruktion", &[
        InputChoice::new("layer", "Separate room-side vapour-control layer", "Gesonderte raumseitige Diffusionsschutzschicht"),
        InputChoice::new("fully-bonded", "Vapour-retarding or vapour-tight insulation fully bonded to a solid slab", "Diffusionssperrende oder diffusionsdichte Dämmung vollflächig auf Massivdecke verklebt"),
        InputChoice::new("tight-insulation", "Diffusion-tight above-structure insulation under the NABau interpretation", "Diffusionsdichte Aufdachdämmung nach NABau-Auslegung"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::number("above_roof_sd", "Separate vapour-control layer s_d", "s_d-Wert der gesonderten raumseitigen Schicht", UnitId::Metre).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::number("above_roof_insulation_sd", "Layer 3 insulation s_d", "s_d-Wert der Dämmung in Schicht 3", UnitId::Metre).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::choice("above_roof_timber", "Timber or wood products in the insulation plane", "Holz oder Holzwerkstoffe in der Dämmebene", &[
        InputChoice::new("none", "None", "Keine"),
        InputChoice::new("detailing", "Only details of secondary structural importance", "Nur statisch untergeordnete Konstruktionsdetails"),
        InputChoice::new("structural", "Present beyond secondary details", "Über untergeordnete Details hinaus vorhanden"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::number("above_roof_share", "Total thermal resistance share of supporting structure and ceiling lining", "Wärmedurchlasswiderstandsanteil von Tragkonstruktion und raumseitiger Bekleidung", UnitId::Percent).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::choice("above_roof_cover", "Cover above the roof waterproofing", "Dachbelag oberhalb der Dachabdichtung", &[
        InputChoice::new("green-or-bedded", "Vegetated roof or massive terrace finish on a bedding layer", "Dachbegrünung oder massiver Terrassenbelag in Bettungsschicht"),
        InputChoice::new("other", "Other cover or no cover", "Anderer Dachbelag oder kein Belag"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::number("above_roof_waterproofing_sd", "Roof waterproofing s_d", "s_d-Wert der Dachabdichtung", UnitId::Metre).scope(ABOVE_STRUCTURE_ROOF_ENTRY),
    InputSpec::choice("joist_roof_basis", "Documented Figure 14 assembly", "Nachgewiesener Aufbau nach Bild 14", &[
        InputChoice::new("confirmed", "Waterproofed timber roof with insulation in and above the joist plane", "Abgedichtetes Holzdach mit Dämmung in und auf der Tragebene"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(JOIST_ROOF_ENTRY),
    InputSpec::text("joist_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_height", "Building height", "Gebäudehöhe", UnitId::Metre).scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_share", "Share of total layer resistance from insulation in the joist cavity", "Anteil der Gefachdämmung am gesamten Schichtwiderstand", UnitId::Percent).scope(JOIST_ROOF_ENTRY),
    InputSpec::choice("joist_roof_cover", "Cover above the waterproofing", "Dachbelag oberhalb der Abdichtung", &[
        InputChoice::new("present", "Cover present", "Dachbelag vorhanden"),
        InputChoice::new("absent", "No cover", "Ohne Dachbelag"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_absorptance", "Short-wave absorptance of the waterproofing, from 0 to 1", "Kurzwellige Strahlungsabsorptionszahl der Abdichtung, 0 bis 1", UnitId::One).range(0.0, 1.0).scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_layer2_sd", "Layer 2 waterproofing diffusion thickness", "Diffusionsdicke der Dachabdichtung (Schicht 2)", UnitId::Metre).scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_layer4_sd", "Layer 4 diffusion barrier thickness", "Diffusionsdicke der diffusionssperrenden Schicht 4", UnitId::Metre).scope(JOIST_ROOF_ENTRY),
    InputSpec::number("joist_roof_layer3_sd", "Optional layer 3 insulation diffusion thickness for exception", "Optionale Diffusionsdicke der Dämmung (Schicht 3) für die Ausnahme", UnitId::Metre).scope(JOIST_ROOF_ENTRY),
    InputSpec::text("joist_roof_layer3_record", "Layer 3 diffusion-tight insulation evidence", "Nachweis der diffusionsdichten Dämmung (Schicht 3)").scope(JOIST_ROOF_ENTRY),
    InputSpec::text("aac_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(AAC_ROOF_ENTRY),
    InputSpec::choice("aac_roof_build_up", "Non-ventilated aerated-concrete roof to EN 12602", "Nicht belüftetes Porenbetondach nach EN 12602", ROOF_EVIDENCE_CHOICES).scope(AAC_ROOF_ENTRY),
    InputSpec::choice("aac_roof_waterproofing", "Roof waterproofing documented", "Dachabdichtung nachgewiesen", ROOF_EVIDENCE_CHOICES).scope(AAC_ROOF_ENTRY),
    InputSpec::choice("aac_roof_no_vapour", "Underside without a vapour-retarding layer", "Unterseite ohne diffusionshemmende Schicht", ROOF_EVIDENCE_CHOICES).scope(AAC_ROOF_ENTRY),
    InputSpec::choice("aac_roof_no_insulation", "Roof without additional thermal insulation", "Dach ohne zusätzliche Wärmedämmung", ROOF_EVIDENCE_CHOICES).scope(AAC_ROOF_ENTRY),
    InputSpec::choice("inverted_roof_basis", "Documented inverted roof assembly", "Nachgewiesener Umkehrdachaufbau", &[
        InputChoice::new("confirmed", "Waterproofing under the insulation, with DIN 4108-2 and DIN 4108-10 assembly evidence", "Abdichtung unter der Wärmedämmung, Aufbau nach DIN 4108-2 und DIN 4108-10 nachgewiesen"),
        InputChoice::new("unconfirmed", "Assembly evidence incomplete", "Aufbaunachweis unvollständig"),
    ]).scope(INVERTED_ROOF_ENTRY),
    InputSpec::text("inverted_roof_record", "Roof and assembly evidence reference", "Referenz zu Dach und Aufbaunachweis").scope(INVERTED_ROOF_ENTRY),
    InputSpec::number("inverted_roof_mass", "Supporting construction mass per area", "Flächenbezogene Masse der Unterkonstruktion", UnitId::KilogramPerSquareMetre).scope(INVERTED_ROOF_ENTRY),
    InputSpec::number("inverted_roof_resistance", "Thermal resistance below the waterproofing", "Wärmedurchlasswiderstand unter der Abdichtung", UnitId::SquareMetreKelvinPerWatt).scope(INVERTED_ROOF_ENTRY),
];

/// 🗣️ A limit sentence with every `{key}` replaced by the number of the registry row `ndp.din4108-3.key`, and `{key*factor}` by its multiple. The sentence only repeats limits, so its reads are not logged as the basis of a check.
pub fn hint(en: &str, de: &str) -> LocalizedCopy {
    let number = |place: &str| {
        let (key, factor) = place.split_once('*').map_or((place, 1.0), |(key, factor)| (key, factor.parse().unwrap_or(f64::NAN)));
        ((ndp_common(&format!("ndp.din4108-3.{key}")) * factor * 1e6).round() / 1e6).to_string()
    };
    let filled = |text: &str, mark: &str| {
        let mut parts = text.split('{');
        let head = parts.next().unwrap_or_default().to_owned();
        parts.fold(head, |done, part| match part.split_once('}') {
            Some((place, rest)) => format!("{done}{}{rest}", number(place).replace('.', mark)),
            None => format!("{done}{{{part}"),
        })
    };
    record_ndp_reads(|| LocalizedCopy::new(filled(en, "."), filled(de, ","))).0
}

/// 🏘️ The authored roof criteria and their evidence controls.
pub struct Din4108RoofCases;

impl Din4108RoofCases {
    /// 🔍 Whether the catalogue owns the case.
    pub fn contains(id: &str) -> bool {
        ENTRIES.iter().any(|entry| entry.id == id)
    }
}

impl CaseCatalogue for Din4108RoofCases {
    fn entries() -> Vec<CaseEntry> { ENTRIES.to_vec() }

    fn vocabulary() -> &'static [InputSpec] { INPUTS }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        let key = match entry.id {
            FOAM_ROOF_DIFFUSION_ENTRY => "foam_diffusion_basis",
            FOAM_RAFTER_ROOF_ENTRY => "foam_roof_basis",
            FIBRE_RAFTER_ROOF_ENTRY => "fibre_roof_basis",
            RETROFIT_ROOF_ENTRY => "retrofit_roof_basis",
            UNDER_RAFTER_ROOF_ENTRY => "under_rafter_basis",
            ABOVE_STRUCTURE_ROOF_ENTRY => "above_roof_basis",
            JOIST_ROOF_ENTRY => "joist_roof_basis",
            INVERTED_ROOF_ENTRY => "inverted_roof_basis",
            ROOF_VARIABLE_ENTRY => "variable_roof_basis",
            _ => return DesignCase { id: id.into(), label_en: entry.en.into(), label_de: entry.de.into(), entry_id: entry.id.into(), values: CaseValues::default() },
        };
        let values = CaseValues::default().with_text(key, "unconfirmed");
        DesignCase { id: id.into(), label_en: entry.en.into(), label_de: entry.de.into(), entry_id: entry.id.into(), values }
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        match entry.id {
            ROOF_VARIABLE_ENTRY => return variable_roof_report(annex, case),
            ABOVE_STRUCTURE_ROOF_ENTRY => return above_structure_roof_report(annex, case),
            FOAM_ROOF_DIFFUSION_ENTRY => return foam_roof_diffusion_report(annex, case),
            FOAM_RAFTER_ROOF_ENTRY => return foam_rafter_roof_report(annex, case),
            JOIST_ROOF_ENTRY => return joist_roof_report(annex, case),
            INVERTED_ROOF_ENTRY | UNDER_RAFTER_ROOF_ENTRY | RETROFIT_ROOF_ENTRY | FIBRE_RAFTER_ROOF_ENTRY | AAC_ROOF_ENTRY => {}
            _ => return vec![],
        }
        let (status, explanation) = roof_assembly_criterion(entry.id, &case.values);
        let title = LocalizedCopy::new(entry.en, entry.de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        vec![CheckResult::assess(format!("din4108-3.annex-a.basis.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", entry.clause), subject, title)
            .annex(annex).status(status).explanation(explanation).build()]
    }
}

fn above_structure_roof_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let number = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let documented = text("above_roof_basis") == "confirmed" && !text("above_roof_record").trim().is_empty();
    let insulation_sd = number("above_roof_insulation_sd");
    let requirements = above_structure_roof_limits(ndp_common, text("above_roof_route"), number("above_roof_sd"), insulation_sd, text("above_roof_timber"), number("above_roof_share")).map(|met| match met {
        Some(true) => CheckStatus::Pass,
        Some(false) => CheckStatus::Fail,
        None => CheckStatus::UnverifiedBasis,
    });
    let waterproofing = match text("above_roof_cover") {
        "green-or-bedded" => match above_structure_waterproofing(ndp_common, number("above_roof_waterproofing_sd"), insulation_sd) {
            Some(true) => CheckStatus::Pass,
            Some(false) => CheckStatus::Warning,
            None => CheckStatus::UnverifiedBasis,
        },
        "other" => CheckStatus::NotApplicable,
        _ => CheckStatus::UnverifiedBasis,
    };
    [
        ("vapour", "Room-side diffusion protection", "Raumseitiger Diffusionsschutz", "The separate layer needs s_d of at least {roof-above-structure.vapour.sd-min} m. Evidence may instead establish the fully bonded slab route or the NABau route with insulation s_d of at least {roof-above-structure.vapour.tight-insulation-sd} m.", "Die gesonderte Schicht benötigt mindestens {roof-above-structure.vapour.sd-min} m s_d. Alternativ sind die vollflächig verklebte Bauart oder der NABau-Ausnahmefall mit mindestens {roof-above-structure.vapour.tight-insulation-sd} m s_d der Dämmung nachzuweisen."),
        ("timber", "Timber in the insulation plane", "Holz in der Dämmebene", "The insulation plane may contain timber or wood products only for details of secondary structural importance.", "Die Dämmebene darf Holz und Holzwerkstoffe nur für statisch untergeordnete Details enthalten."),
        ("share", "Thermal resistance share of structure and lining", "Wärmedurchlasswiderstandsanteil von Tragkonstruktion und Bekleidung", "The supporting structure and ceiling lining together may contribute at most {roof-above-structure.share.max}% of the total resistance.", "Tragkonstruktion und raumseitige Bekleidung dürfen zusammen höchstens {roof-above-structure.share.max} % des gesamten Wärmedurchlasswiderstands beitragen."),
        ("waterproofing", "Diffusion resistance of roof waterproofing", "Diffusionswiderstand der Dachabdichtung", "Vegetation and massive bedded terrace finishes call for waterproofing s_d of at least {roof-above-structure.waterproofing.sd-min} m as a recommendation. Insulation elements with s_d of at least {roof-above-structure.waterproofing.tight-insulation-sd} m allow a lower value.", "Bei Dachbegrünung oder massiven Terrassenbelägen in Bettungsschicht werden mindestens {roof-above-structure.waterproofing.sd-min} m s_d für die Abdichtung empfohlen. Dämmelemente mit mindestens {roof-above-structure.waterproofing.tight-insulation-sd} m s_d erlauben einen niedrigeren Wert."),
    ].into_iter().zip(requirements.into_iter().chain([waterproofing])).map(|((key, en, de, hint_en, hint_de), status)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let status = if documented { status } else { CheckStatus::UnverifiedBasis };
        let explanation = if documented { hint(hint_en, hint_de) } else {
            LocalizedCopy::new("Document the roof assembly and its evidence reference.", "Dachaufbau und Nachweisreferenz erfassen.")
        };
        CheckResult::assess(format!("din4108-3.roof-above-structure.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", "5.3.4.2.10"), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn foam_rafter_roof_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let number = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let documented = text("foam_roof_basis") == "confirmed" && !text("foam_roof_record").trim().is_empty();
    let results = foam_rafter_roof_limits(ndp_common, FoamRafterRoof {
        figure: text("foam_roof_figure"), cavity_material: text("foam_roof_cavity_material"),
        exterior_sd: number("foam_roof_exterior_sd"), foam_sd: number("foam_roof_foam_sd"),
        foam_thickness: number("foam_roof_thickness"), cavity_r: number("foam_roof_cavity_r"), cavity_r_share: number("foam_roof_cavity_share"),
        medium_or_dark: match text("foam_roof_cover") { "medium-dark" => Some(true), "light" => Some(false), _ => None },
        rafters_exposed: match text("foam_roof_rafter_visibility") { "visible" => Some(true), "concealed" => Some(false), _ => None },
    });
    [
        ("exterior", "Exterior underlay diffusion thickness", "Diffusionsdicke der äußeren Unterdeckung", "The exterior s_d limit is {roof-foam-rafter.exterior.sd-max} m, or {roof-foam-rafter.exterior.sd-max-tight} m when the above-rafter insulation s_d is at least {roof-foam-rafter.exterior.tight-insulation-sd} m.", "Der äußere s_d-Grenzwert beträgt {roof-foam-rafter.exterior.sd-max} m oder {roof-foam-rafter.exterior.sd-max-tight} m bei mindestens {roof-foam-rafter.exterior.tight-insulation-sd} m s_d der Aufsparrendämmung."),
        ("thickness", "Above-rafter rigid foam thickness", "Dicke der Hartschaum-Aufsparrendämmung", "The PU or PF insulation must be at least {roof-foam-rafter.thickness.min*1000} mm thick.", "Die PU- oder PF-Dämmung muss mindestens {roof-foam-rafter.thickness.min*1000} mm dick sein."),
        ("cavity", "Combined cavity insulation and room lining resistance", "Wärmedurchlasswiderstand von Gefachdämmung und raumseitiger Bekleidung", "For mineral wool the limits are {roof-foam-rafter.cavity.r-max.figure-8.mineral-wool}, {roof-foam-rafter.cavity.r-max.figure-9.mineral-wool} and {roof-foam-rafter.cavity.r-max.figure-10.mineral-wool} m²·K/W in Figures 8, 9 and 10. For wood fibre they are {roof-foam-rafter.cavity.r-max.figure-8.wood-fibre}, {roof-foam-rafter.cavity.r-max.figure-9.wood-fibre} and {roof-foam-rafter.cavity.r-max.figure-10.wood-fibre} m²·K/W.", "Für Mineralwolle gelten in Bild 8, 9 und 10 höchstens {roof-foam-rafter.cavity.r-max.figure-8.mineral-wool}, {roof-foam-rafter.cavity.r-max.figure-9.mineral-wool} und {roof-foam-rafter.cavity.r-max.figure-10.mineral-wool} m²·K/W. Für Holzfaser gelten {roof-foam-rafter.cavity.r-max.figure-8.wood-fibre}, {roof-foam-rafter.cavity.r-max.figure-9.wood-fibre} und {roof-foam-rafter.cavity.r-max.figure-10.wood-fibre} m²·K/W."),
        ("colour", "Roof-covering colour", "Farbton der Dachdeckung oder Abdichtung", "Use medium or darker unless the cavity insulation and lining contribute at most {roof-foam-rafter.colour.free-share-max}% of the total resistance. Figure 10 also permits unrestricted colour with exposed rafters.", "Mittleren oder dunkleren Farbton wählen. Bei höchstens {roof-foam-rafter.colour.free-share-max} % Widerstandsanteil von Gefachdämmung und Bekleidung oder bei sichtbaren Sparren nach Bild 10 ist der Farbton frei wählbar."),
    ].into_iter().zip(results).map(|((key, en, de, hint_en, hint_de), met)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let status = match (documented, met) {
            (true, Some(true)) => CheckStatus::Pass,
            (true, Some(false)) => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        let explanation = if documented { hint(hint_en, hint_de) } else {
            LocalizedCopy::new("Document the roof assembly and its evidence reference.", "Dachaufbau und Nachweisreferenz erfassen.")
        };
        CheckResult::assess(format!("din4108-3.roof-foam-rafter.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", "5.3.4.2.5–5.3.4.2.7"), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn foam_roof_diffusion_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let number = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let figure = text("foam_diffusion_figure");
    let mode = text("foam_diffusion_mode");
    let documented = text("foam_diffusion_basis") == "confirmed" && !text("foam_diffusion_record").trim().is_empty();
    let results = foam_roof_diffusion_limits(ndp_common, figure, mode, number("foam_diffusion_air_sd"), number("foam_diffusion_lining_sd"), number("foam_diffusion_room_share"));
    let count = match figure { "10" => 3, "9" => 2, _ => 1 };
    [
        ("air", "Airtightness layer diffusion thickness", "Diffusionsdicke der Luftdichtheitsschicht", "Figure 8 permits a constant s_d from {roof-foam-diffusion.air.sd-min.figure-8} to {roof-foam-diffusion.air.sd-max.figure-8} m. Figures 9 and 10 require at least {roof-foam-diffusion.air.sd-min.figures-9-10} m.", "Bild 8 erlaubt einen konstanten s_d-Wert von {roof-foam-diffusion.air.sd-min.figure-8} bis {roof-foam-diffusion.air.sd-max.figure-8} m. Nach Bild 9 und 10 sind mindestens {roof-foam-diffusion.air.sd-min.figures-9-10} m erforderlich."),
        ("lining", "Room-side lining diffusion thickness", "Diffusionsdicke der raumseitigen Bekleidung", "Figures 9 and 10 require lining s_d from {roof-foam-diffusion.lining.sd-min} to {roof-foam-diffusion.lining.sd-max} m.", "Bild 9 und 10 fordern einen s_d-Wert der Bekleidung von {roof-foam-diffusion.lining.sd-min} bis {roof-foam-diffusion.lining.sd-max} m."),
        ("share", "Room-side thermal resistance share in Figure 10", "Raumseitiger Wärmedurchlasswiderstandsanteil nach Bild 10", "Use the bay with the lowest total resistance. The room-side layers may contribute at most {roof-foam-diffusion.share.max}%.", "Gefach mit dem kleinsten Gesamtwiderstand zugrunde legen. Die raumseitigen Schichten dürfen höchstens {roof-foam-diffusion.share.max} % beitragen."),
    ].into_iter().zip(results).take(count).map(|((key, en, de, hint_en, hint_de), met)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let (status, explanation) = match (documented, figure, mode, met) {
            (true, "8", "variable", _) => (CheckStatus::Info, LocalizedCopy::new(
                "Assess the variable layer's wet and dry measurements in the Table 4 case DINA-12.",
                "Feucht- und Trockenmessungen der variablen Schicht im Fall DINA-12 nach Tabelle 4 bewerten.",
            )),
            (true, _, _, Some(true)) => (CheckStatus::Pass, hint(hint_en, hint_de)),
            (true, _, _, Some(false)) => (CheckStatus::Fail, hint(hint_en, hint_de)),
            (true, _, _, None) => (CheckStatus::UnverifiedBasis, hint(hint_en, hint_de)),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Document the roof assembly and its evidence reference.", "Dachaufbau und Nachweisreferenz erfassen.")),
        };
        let clause = if key == "share" { "5.3.4.2.1" } else { "5.3.4.2.5–5.3.4.2.7" };
        CheckResult::assess(format!("din4108-3.roof-foam-diffusion.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", clause), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn joist_roof_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let number = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let documented = text("joist_roof_basis") == "confirmed" && !text("joist_roof_record").trim().is_empty();
    let cover = match text("joist_roof_cover") { "present" => Some(true), "absent" => Some(false), _ => None };
    let basic = joist_roof_limits(ndp_common, number("joist_roof_height"), number("joist_roof_share"), cover, number("joist_roof_absorptance"));
    let diffusion = joist_roof_diffusion(ndp_common, number("joist_roof_layer2_sd"), number("joist_roof_layer4_sd"), number("joist_roof_layer3_sd"), !text("joist_roof_layer3_record").trim().is_empty());
    let results = [basic[0], basic[1], diffusion[0], diffusion[1]];
    [
        ("height", "Building height under Figure 14", "Gebäudehöhe nach Bild 14", "Figure 14 applies to buildings at most {roof-joist.height.max} m high.", "Bild 14 gilt bis zu einer Gebäudehöhe von {roof-joist.height.max} m."),
        ("share", "Thermal resistance share of the joist cavity insulation", "Wärmedurchlasswiderstandsanteil der Gefachdämmung", "The share may be at most {roof-joist.share.max}%, or {roof-joist.share.raised-max}% on an uncovered roof at most {roof-joist.share.raised-height-max} m high with short-wave absorptance of at least {roof-joist.share.raised-absorptance-min}.", "Der Anteil darf höchstens {roof-joist.share.max} % betragen oder {roof-joist.share.raised-max} % bei einem Dach ohne Belag, einer Gebäudehöhe bis {roof-joist.share.raised-height-max} m und einer kurzwelligen Strahlungsabsorptionszahl von mindestens {roof-joist.share.raised-absorptance-min}."),
        ("layer2", "Figure 14 waterproofing diffusion thickness", "Diffusionsdicke der Dachabdichtung nach Bild 14", "Layer 2 requires sd ≥ {roof-joist.layer2.sd-min} m; a lower value is permitted with documented diffusion-tight layer 3 insulation, sd ≥ {roof-joist.layer2.tight-insulation-sd} m. Check variable layer 8 separately in DINA-12.", "Schicht 2 erfordert sd ≥ {roof-joist.layer2.sd-min} m; ein niedrigerer Wert ist bei nachgewiesener diffusionsdichter Dämmung der Schicht 3 mit sd ≥ {roof-joist.layer2.tight-insulation-sd} m zulässig. Die variable Schicht 8 gesondert in DINA-12 prüfen."),
        ("layer4", "Figure 14 barrier diffusion thickness", "Diffusionsdicke der Sperrschicht nach Bild 14", "Layer 4 requires sd ≥ {roof-joist.layer4.sd-min} m; a lower value is permitted with documented diffusion-tight layer 3 insulation, sd ≥ {roof-joist.layer4.tight-insulation-sd} m. Check variable layer 8 separately in DINA-12.", "Schicht 4 erfordert sd ≥ {roof-joist.layer4.sd-min} m; ein niedrigerer Wert ist bei nachgewiesener diffusionsdichter Dämmung der Schicht 3 mit sd ≥ {roof-joist.layer4.tight-insulation-sd} m zulässig. Die variable Schicht 8 gesondert in DINA-12 prüfen."),
    ].into_iter().zip(results).map(|((key, en, de, hint_en, hint_de), met)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let status = match (documented, met) {
            (true, Some(true)) => CheckStatus::Pass,
            (true, Some(false)) => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        let explanation = if documented { hint(hint_en, hint_de) } else {
            LocalizedCopy::new("Document the roof assembly and its evidence reference.", "Dachaufbau und Nachweisreferenz erfassen.")
        };
        CheckResult::assess(format!("din4108-3.roof-joist.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", "5.3.4.2.11"), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn variable_roof_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let num = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let figure = text("variable_roof_figure");
    let documented = text("variable_roof_basis") == "confirmed" && !text("variable_roof_report").trim().is_empty();
    let results = variable_roof_limits(ndp_common, figure, num("variable_roof_wet_rh"), num("variable_roof_wet_sd"), num("variable_roof_dry_rh"), num("variable_roof_dry_sd"), num("variable_roof_room_r"), num("variable_roof_total_r"));
    let conditions = [
        ("wet", "Wet-test diffusion thickness", "Diffusionsdicke der Feuchtprüfung", "Wet test at {roof-variable-sd.wet.rh-min}–{roof-variable-sd.wet.rh-max}% RH. Maximum s_d is {roof-variable-sd.wet.sd-max.figure-11} m for Figure 11 and {roof-variable-sd.wet.sd-max.figures-8-14} m for Figures 8 and 14.", "Feuchtprüfung bei {roof-variable-sd.wet.rh-min}–{roof-variable-sd.wet.rh-max} % r. F. Höchstwert s_d {roof-variable-sd.wet.sd-max.figure-11} m für Bild 11 und {roof-variable-sd.wet.sd-max.figures-8-14} m für Bild 8 und 14."),
        ("dry", "Dry-test diffusion thickness", "Diffusionsdicke der Trockenprüfung", "Dry test at {roof-variable-sd.dry.rh-min}–{roof-variable-sd.dry.rh-max}% RH. Figure 11 requires s_d from {roof-variable-sd.dry.sd-min.figure-11} to {roof-variable-sd.dry.sd-max.figure-11} m. Figures 8 and 14 require at least {roof-variable-sd.dry.sd-min.figures-8-14} m.", "Trockenprüfung bei {roof-variable-sd.dry.rh-min}–{roof-variable-sd.dry.rh-max} % r. F. Bild 11 fordert s_d von {roof-variable-sd.dry.sd-min.figure-11} bis {roof-variable-sd.dry.sd-max.figure-11} m. Bild 8 und 14 fordern mindestens {roof-variable-sd.dry.sd-min.figures-8-14} m."),
        ("room", "Room-side thermal resistance share", "Raumseitiger Wärmedurchlasswiderstandsanteil", "Use the bay with the lowest total layer resistance. Room-side layers may contribute at most {roof-variable-sd.room.share-max*100}%.", "Gefach mit dem kleinsten gesamten Schichtwiderstand zugrunde legen. Raumseitige Schichten dürfen höchstens {roof-variable-sd.room.share-max*100} % beitragen."),
    ];
    conditions.into_iter().zip(results).take(if figure == "11" { 3 } else { 2 }).map(|((key, en, de, hint_en, hint_de), result)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let (status, explanation) = match (documented, result) {
            (true, Some(met)) => (if met { CheckStatus::Pass } else { CheckStatus::Fail }, hint(hint_en, hint_de)),
            (true, None) => (CheckStatus::UnverifiedBasis, hint(hint_en, hint_de)),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Identify the roof figure and provide the assessment and product test reference.", "Dachbild angeben und Aufbaubeurteilung sowie Produktprüfnachweis erfassen.")),
        };
        CheckResult::assess(format!("din4108-3.roof-variable-sd.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", if key == "room" { "5.3.4.2.1" } else { "Table 4" }), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn roof_assembly_criterion(entry: &str, values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let number = |key: &str| values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let confirmed = |key: &str| values.texts.get(key).is_some_and(|value| value == "confirmed");
    match entry {
        FIBRE_RAFTER_ROOF_ENTRY => {
            let text = |key| values.texts.get(key).map_or("", String::as_str);
            let documented = confirmed("fibre_roof_basis") && !text("fibre_roof_record").trim().is_empty();
            let colour = match text("fibre_roof_cover") { "medium-dark" => Some(true), "light" => Some(false), _ => None };
            let result = documented.then(|| fibre_rafter_roof_limits(ndp_common, text("fibre_roof_figure"), text("fibre_roof_underlay"), number("fibre_roof_underlay_sd"), number("fibre_roof_above_r"), number("fibre_roof_airtight_sd"), number("fibre_roof_cavity"), number("fibre_roof_inside_r"), number("fibre_roof_inside_sd"), colour)).flatten();
            let status = match result {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            (status, hint(
                "Both figures require a medium or darker roof covering, above-rafter resistance of at least {fibre-rafter-roof.above-r-min} m²·K/W, airtight-layer s_d of at most {fibre-rafter-roof.airtight-sd-max} m and any additional underlay s_d of at most {fibre-rafter-roof.underlay-sd-max} m. Figure 6 uses room-side limits of R ≤ {fibre-rafter-roof.inside-r-max.figure-6} and s_d ≥ {fibre-rafter-roof.inside-sd-min.figure-6} m. Figure 7 uses R ≤ {fibre-rafter-roof.inside-r-max.figure-7} and s_d ≥ {fibre-rafter-roof.inside-sd-min.figure-7} m, with a still air layer no thicker than {fibre-rafter-roof.cavity-max*1000} mm.",
                "Beide Bilder verlangen einen mittleren oder dunkleren Dachfarbton, mindestens {fibre-rafter-roof.above-r-min} m²·K/W Aufsparrenwiderstand, höchstens {fibre-rafter-roof.airtight-sd-max} m s_d der Luftdichtheitsschicht und höchstens {fibre-rafter-roof.underlay-sd-max} m s_d bei zusätzlicher Unterdeckung. Bild 6 fordert raumseitig R ≤ {fibre-rafter-roof.inside-r-max.figure-6} und s_d ≥ {fibre-rafter-roof.inside-sd-min.figure-6} m. Bild 7 fordert R ≤ {fibre-rafter-roof.inside-r-max.figure-7} und s_d ≥ {fibre-rafter-roof.inside-sd-min.figure-7} m bei höchstens {fibre-rafter-roof.cavity-max*1000} mm ruhender Luftschicht.",
            ))
        }
        RETROFIT_ROOF_ENTRY => {
            let documented = confirmed("retrofit_roof_basis") && values.texts.get("retrofit_roof_record").is_some_and(|id| !id.trim().is_empty());
            let colour = match values.texts.get("retrofit_roof_cover").map(String::as_str) {
                Some("medium-dark") => Some(true),
                Some("light") => Some(false),
                _ => None,
            };
            let material = values.texts.get("retrofit_roof_above_material").map_or("", String::as_str);
            let compression = match values.texts.get("retrofit_roof_compression").map(String::as_str) {
                Some("yes") => Some(true), Some("no") => Some(false), _ => None,
            };
            let result = documented.then(|| retrofit_roof_layers(ndp_common, number("retrofit_roof_underlay_sd"), number("retrofit_roof_boards"),
                number("retrofit_roof_wool"), number("retrofit_roof_rafters"), colour, material,
                number("retrofit_roof_above_thickness"), compression)).flatten();
            let status = match result {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            (status, hint(
                "Document the existing roof. The underlay s_d may be at most {retrofit-roof.underlay-sd-max} m, boards may be at most {retrofit-roof.boards-max*1000} mm thick, the mineral wool must measure {retrofit-roof.wool-min*1000}–{retrofit-roof.wool-max*1000} mm and the rafters {retrofit-roof.rafters-min*1000}–{retrofit-roof.rafters-max*1000} mm, and the roof covering must be medium or darker. Document continuous linear compression. Eligible foam above the rafters must be at least {retrofit-roof.above-foam-min*1000} mm thick.",
                "Bestandsdach nachweisen. Der s_d-Wert der Unterdeckung darf höchstens {retrofit-roof.underlay-sd-max} m betragen, die Bretter dürfen höchstens {retrofit-roof.boards-max*1000} mm dick sein, die Mineralwolle muss {retrofit-roof.wool-min*1000}–{retrofit-roof.wool-max*1000} mm und die Sparren {retrofit-roof.rafters-min*1000}–{retrofit-roof.rafters-max*1000} mm messen, und der Farbton der Dachdeckung oder Abdichtung muss mittel oder dunkler sein. Durchgehende lineare Anpressung nachweisen. Geeigneter Hartschaum oberhalb der Sparren muss mindestens {retrofit-roof.above-foam-min*1000} mm dick sein.",
            ))
        }
        UNDER_RAFTER_ROOF_ENTRY => {
            let documented = confirmed("under_rafter_basis") && values.texts.get("under_rafter_record").is_some_and(|id| !id.trim().is_empty());
            let result = documented.then(|| under_rafter_roof_limits(ndp_common, number("under_rafter_outboard_sd"), number("under_rafter_insulation_sd"), number("under_rafter_room_share"))).flatten();
            let status = match result {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            (status, hint(
                "Document the roof assembly. The exterior s_d may be at most {under-rafter-roof.outboard-sd-max} m, the under-rafter insulation s_d must be at least {under-rafter-roof.insulation-sd-min} m, and the room-side resistance share may be at most {under-rafter-roof.inboard-share-max}%.",
                "Dachaufbau nachweisen. Der äußere s_d-Wert darf höchstens {under-rafter-roof.outboard-sd-max} m betragen, der s_d-Wert der Untersparrendämmung muss mindestens {under-rafter-roof.insulation-sd-min} m betragen und der raumseitige Widerstandsanteil darf höchstens {under-rafter-roof.inboard-share-max} % betragen.",
            ))
        }
        AAC_ROOF_ENTRY => {
            let text = |key| values.texts.get(key).map_or("", String::as_str);
            let assertions = ["aac_roof_build_up", "aac_roof_waterproofing", "aac_roof_no_vapour", "aac_roof_no_insulation"].map(text);
            let status = if text("aac_roof_record").trim().is_empty() {
                CheckStatus::UnverifiedBasis
            } else if assertions.contains(&"no") {
                CheckStatus::Fail
            } else if assertions.iter().all(|value| *value == "yes") {
                CheckStatus::Pass
            } else {
                CheckStatus::UnverifiedBasis
            };
            (status, hint(
                "Document an unventilated EN 12602 aerated-concrete roof with waterproofing, without an underside vapour-retarding layer and without additional thermal insulation.",
                "Nicht belüftetes Porenbetondach nach EN 12602 mit Dachabdichtung, ohne unterseitige diffusionshemmende Schicht und ohne zusätzliche Wärmedämmung nachweisen.",
            ))
        }
        INVERTED_ROOF_ENTRY => {
            let documented = confirmed("inverted_roof_basis") && values.texts.get("inverted_roof_record").is_some_and(|id| !id.trim().is_empty());
            let result = documented.then(|| inverted_roof_resistance(ndp_common, number("inverted_roof_mass"), number("inverted_roof_resistance"))).flatten();
            let status = match result {
                Some(InvertedRoofResistance::Heavy) => CheckStatus::NotApplicable,
                Some(InvertedRoofResistance::Light { meets_minimum: true }) => CheckStatus::Pass,
                Some(InvertedRoofResistance::Light { meets_minimum: false }) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            (status, hint(
                "Document the inverted roof assembly and supporting mass per area. Below {inverted-roof.light-mass} kg/m², the thermal resistance below the waterproofing must be at least {inverted-roof.resistance-min} m²·K/W.",
                "Umkehrdachaufbau und flächenbezogene Masse der Unterkonstruktion nachweisen. Bei einer Masse unter {inverted-roof.light-mass} kg/m² muss der Wärmedurchlasswiderstand unter der Abdichtung mindestens {inverted-roof.resistance-min} m²·K/W betragen.",
            ))
        }
        _ => unreachable!("only roof assembly criteria reach this function"),
    }
}
