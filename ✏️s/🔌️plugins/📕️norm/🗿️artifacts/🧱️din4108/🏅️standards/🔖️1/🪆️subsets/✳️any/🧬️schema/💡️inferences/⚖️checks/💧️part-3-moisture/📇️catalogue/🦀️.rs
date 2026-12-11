//! 📇️ DIN 4108-3 period-method inputs and prescriptive construction cases.

use super::{AnnexADryingExposure, annex_a_elevation_in_scope};
use super::material_limits::CondensateMaterials;
use super::construction_cases::ventilated_roof::{Opening, Outlet, VentilatedRoof};
use super::construction_cases::{
    AtticCeiling, TimberWallLayers, attic_ceiling_limits, interior_wall_limit, internal_slab_sd_recommendation,
    perimeter_slab_limit, timber_frame_wall_limits, timber_wall_layer_limits, unventilated_roof_limit, unventilated_roof_minimum_sd, variable_roof_limits,
};
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, CaseValues, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId};

#[path = "masonry-cladding.rs"]
mod masonry_cladding;

const STANDARD: &str = "DIN 4108-3:2024-03";
pub const SITE_ENTRY: &str = "DINA-01";
pub const ROOF_ENTRY: &str = "DINA-02";
const MATERIAL_ENTRY: &str = "DINA-08";
pub const SLAB_ENTRY: &str = "DINA-03";
pub const ATTIC_ENTRY: &str = "DINA-04";
const PERIMETER_ENTRY: &str = "DINA-05";
const WALL_ENTRY: &str = "DINA-06";
const UNVENTILATED_ROOF_ENTRY: &str = "DINA-07";
const VENTILATED_ROOF_ENTRY: &str = "DINA-09";
pub const DRYING_RESERVE_ENTRY: &str = "DINA-10";
const ROOF_DIFFUSION_ENTRY: &str = "DINA-11";
const TIMBER_WALL_LAYERS_ENTRY: &str = "DINA-27";
const TIMBER_WALL_ENTRY: &str = "DINA-24";
const MASONRY_CLADDING_ENTRY: &str = "DINA-28";
const TIMBER_EVIDENCE_CHOICES: &[InputChoice] = &[
    InputChoice::new("yes", "Confirmed", "Bestätigt"),
    InputChoice::new("no", "Condition not met", "Bedingung nicht erfüllt"),
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
];

const ROOF_VARIABLE_ENTRY: &str = "DINA-12";

const ENTRIES: &[CaseEntry] = &[
    CaseEntry {
        id: ROOF_VARIABLE_ENTRY, part: STANDARD, clause: "5.3.4.2.1 / Table 4",
        en: "Variable vapour-control layer in Figures 8, 11 and 14", de: "Feuchtevariable Dampfbremse nach Bild 8, 11 und 14",
        inputs: &["variable_roof_figure", "variable_roof_basis", "variable_roof_report", "variable_roof_wet_rh", "variable_roof_wet_sd", "variable_roof_dry_rh", "variable_roof_dry_sd", "variable_roof_room_r", "variable_roof_total_r"], geometry: None,
    },
    CaseEntry { id: MASONRY_CLADDING_ENTRY, part: STANDARD, clause: "5.3.2.1 / 5.3.1", en: "Masonry or concrete wall with external cladding", de: "Mauerwerks- oder Betonwand mit Außenbekleidung", inputs: &["masonry_cladding_basis", "masonry_cladding_evidence", "masonry_cladding_route", "masonry_cladding_joint", "masonry_cladding_opening"], geometry: None },
    CaseEntry {
        id: SITE_ENTRY, part: STANDARD, clause: "5.2.1",
        en: "Period-method site and room conditions", de: "Standort und Raumzustand für das Periodenverfahren",
        inputs: &["site_elevation", "period_conditions"], geometry: None,
    },
    CaseEntry {
        id: ROOF_ENTRY, part: STANDARD, clause: "A.2.2",
        en: "Roof exposure for the drying period", de: "Dachrandbedingung für die Verdunstungsperiode",
        inputs: &["roof_element", "roof_exposure"], geometry: None,
    },
    CaseEntry {
        id: SLAB_ENTRY, part: STANDARD, clause: "5.3.3.3",
        en: "Ground slab with room-side insulation", de: "Bodenplatte mit raumseitiger Dämmung",
        inputs: &["slab_build_up", "slab_room_side_sd"], geometry: None,
    },
    CaseEntry {
        id: ATTIC_ENTRY, part: STANDARD, clause: "5.3.5 / Figure 17",
        en: "Ceiling below a ventilated attic", de: "Oberste Geschossdecke unter belüftetem Dachraum",
        inputs: &["attic_build_up", "attic_area", "attic_openings", "attic_upper_sd", "attic_insulation_sd", "attic_air_seal_sd", "attic_inboard_r_fraction"], geometry: None,
    },
    CaseEntry {
        id: PERIMETER_ENTRY, part: STANDARD, clause: "5.3.3.2",
        en: "Ground slab with perimeter insulation", de: "Bodenplatte mit Perimeterdämmung",
        inputs: &["perimeter_build_up", "perimeter_inboard_r_fraction"], geometry: None,
    },
    CaseEntry {
        id: TIMBER_WALL_LAYERS_ENTRY, part: STANDARD, clause: "5.3.2.3(a)–(c)",
        en: "Timber wall layers with facade cladding or rendered insulation", de: "Holzwandaufbau mit Bekleidung oder verputzter Außendämmung",
        inputs: &["timber_layers_route", "timber_layers_evidence", "timber_layers_outboard_basis", "timber_layers_inboard_sd", "timber_layers_outboard_sd", "timber_layers_protection_sd", "timber_layers_joints"], geometry: None,
    },
    CaseEntry {
        id: TIMBER_WALL_ENTRY, part: STANDARD, clause: "5.3.2.4",
        en: "Timber-frame wall with a room-side airtight layer", de: "Holzfachwerkwand mit raumseitiger Luftdichtheitsschicht",
        inputs: &["timber_wall_route", "timber_wall_evidence", "timber_wall_airtight", "timber_wall_rain_excluded", "timber_wall_flow_blocked", "timber_wall_r", "timber_wall_sd"], geometry: None,
    },
    CaseEntry {
        id: WALL_ENTRY, part: STANDARD, clause: "5.3.2.2",
        en: "External wall with room-side insulation", de: "Außenwand mit Innendämmung",
        inputs: &["wall_build_up", "wall_insulation_r", "wall_inboard_sd"], geometry: None,
    },
    CaseEntry {
        id: UNVENTILATED_ROOF_ENTRY, part: STANDARD, clause: "5.3.4.2.2 / Table 3",
        en: "Unventilated roof insulation under Figures 4 and 5", de: "Nicht belüftete Dachdämmung nach Bild 4 und Bild 5",
        inputs: &["table3_roof_build_up", "table3_roof_outboard_sd", "table3_roof_inboard_sd", "table3_roof_inboard_r_fraction"], geometry: None,
    },
    CaseEntry {
        id: MATERIAL_ENTRY, part: STANDARD, clause: "5.2.2",
        en: "Materials at condensation interfaces", de: "Baustoffe an Tauwasserebenen",
        inputs: &["condensate_element", "condensate_capillarity", "condensate_damage", "condensate_timber_increase", "condensate_wood_product_increase"], geometry: None,
    },
    CaseEntry {
        id: VENTILATED_ROOF_ENTRY, part: STANDARD, clause: "5.3.4, Figures 15 and 16",
        en: "Ventilated roof without a calculated moisture proof", de: "Nachweisfreies belüftetes Dach",
        inputs: &["vent_roof_basis", "vent_slope", "vent_outlet_type", "vent_channel_area", "vent_channel_width", "vent_length", "vent_height",
            "vent_inlet_tributary", "vent_inlet_length", "vent_inlet_free", "vent_outlet_tributary", "vent_outlet_length", "vent_outlet_free", "vent_sd", "vent_inboard_r"],
        geometry: None,
    },
    CaseEntry {
        id: DRYING_RESERVE_ENTRY, part: STANDARD, clause: "5.2.3 / DIN 68800-2:2022-02 / DIN NABau interpretation",
        en: "Drying reserve evidence", de: "Nachweis der Trocknungsreserve",
        inputs: &["reserve_element", "reserve_method", "reserve_basis", "reserve_justification", "reserve_coldest", "reserve_dew", "reserve_panel", "reserve_condensation", "reserve_plane", "reserve_mc", "reserve_mev"], geometry: None,
    },
    CaseEntry {
        id: ROOF_DIFFUSION_ENTRY, part: STANDARD, clause: "5.3.4.2.10–5.3.4.2.11 / NABau interpretation 2024-10-29",
        en: "Roof diffusion exception for figures 13 and 14", de: "Diffusionsausnahme für Dächer nach Bild 13 und 14",
        inputs: &["diffusion_element", "diffusion_figure", "diffusion_basis", "diffusion_route", "diffusion_layer3_sd", "diffusion_layer4_sd", "diffusion_water"], geometry: None,
    },
];

const INPUTS: &[InputSpec] = &[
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
    InputSpec::choice("masonry_cladding_basis", "Eligible wall, internal plaster, cladding standard and §5.3.1 conditions", "Geeignete Wand, Innenputz, Bekleidungsnorm und Bedingungen nach 5.3.1", &[
        InputChoice::new("confirmed", "All prerequisites documented", "Alle Voraussetzungen nachgewiesen"), InputChoice::new("unconfirmed", "Unconfirmed", "Unbestätigt"),
    ]).scope(MASONRY_CLADDING_ENTRY),
    InputSpec::text("masonry_cladding_evidence", "Wall, room conditions and internal plaster evidence", "Nachweis zu Wand, Raumbedingungen und Innenputz").scope(MASONRY_CLADDING_ENTRY),
    InputSpec::choice("masonry_cladding_route", "Documented outer cladding", "Nachgewiesene Außenbekleidung", &[
        InputChoice::new("mortared", "Mortared external cladding", "Angemörtelte Außenbekleidung"),
        InputChoice::new("one-sided", "One-sided ventilated cladding", "Einseitig belüftete Außenbekleidung"),
        InputChoice::new("unconfirmed", "Unconfirmed", "Unbestätigt"),
    ]).scope(MASONRY_CLADDING_ENTRY),
    InputSpec::number("masonry_cladding_joint", "Joint share", "Fugenanteil", UnitId::Percent).scope(MASONRY_CLADDING_ENTRY),
    InputSpec::number("masonry_cladding_opening", "Free ventilation opening per metre", "Freie Lüftungsöffnung je Meter", UnitId::SquareCentimetrePerMetre).scope(MASONRY_CLADDING_ENTRY),
    InputSpec::text("diffusion_element", "Roof element ID", "Dachbauteil-ID").scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("diffusion_figure", "Documented roof figure", "Nachgewiesenes Dachbild", &[
        InputChoice::new("13", "Figure 13", "Bild 13"), InputChoice::new("14", "Figure 14", "Bild 14"),
    ]).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("diffusion_basis", "Matching roof assembly and conditions", "Übereinstimmender Dachaufbau und Randbedingungen", &[
        InputChoice::new("confirmed", "Figure prerequisites and the selected diffusion-tight layer are documented", "Bildvoraussetzungen und gewählte diffusionsdichte Schicht sind nachgewiesen"),
        InputChoice::new("unconfirmed", "Evidence incomplete", "Nachweis unvollständig"),
    ]).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("diffusion_route", "Diffusion-tight layer", "Diffusionsdichte Schicht", &[
        InputChoice::new("insulation", "Insulation in layer 3", "Dämmung in Schicht 3"),
        InputChoice::new("barrier", "Vapour barrier in layer 4", "Dampfsperre in Schicht 4"),
    ]).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::number("diffusion_layer3_sd", "Layer 3 s_d", "s_d der Schicht 3", UnitId::Metre).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::number("diffusion_layer4_sd", "Layer 4 s_d", "s_d der Schicht 4", UnitId::Metre).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::choice("diffusion_water", "Standing water and damp covers", "Stehendes Wasser und feuchte Deckschichten", &[
        InputChoice::new("excluded", "Persistent standing water and damp covers are excluded", "Langfristig stehendes Wasser und feuchte Deckschichten sind ausgeschlossen"),
        InputChoice::new("possible", "Persistent water or a damp cover can occur", "Langfristiges Wasser oder eine feuchte Deckschicht sind möglich"),
        InputChoice::new("unconfirmed", "Exposure unconfirmed", "Einwirkung unbestätigt"),
    ]).scope(ROOF_DIFFUSION_ENTRY),
    InputSpec::text("reserve_element", "Envelope element ID", "Hüllbauteil-ID").example_text("roof").scope(DRYING_RESERVE_ENTRY),
    InputSpec::choice("reserve_method", "Assessment route", "Nachweisweg", &[
        InputChoice::new("temperature", "Coldest point reached by airflow above indoor dew point", "Kältester durchströmbarer Punkt über dem Raumlufttaupunkt"),
        InputChoice::new("airtight", "Permanently airtight plane on room side of timber construction", "Dauerhaft luftdichte Ebene raumseitig der Holzkonstruktion"),
        InputChoice::new("balance", "Annual drying reserve balance", "Jährliche Trocknungsreservebilanz"),
        InputChoice::new("unconfirmed", "Exemption basis unconfirmed", "Grundlage für den Entfall unbestätigt"),
    ]).example_text("unconfirmed").scope(DRYING_RESERVE_ENTRY),
    InputSpec::choice("reserve_basis", "Case-specific assessment of construction and conditions", "Einzelfallbeurteilung von Konstruktion und Randbedingungen", &[
        InputChoice::new("confirmed", "The selected basis has been assessed for the construction and conditions", "Die gewählte Grundlage wurde für Konstruktion und Randbedingungen beurteilt"),
        InputChoice::new("unconfirmed", "Assessment unconfirmed", "Beurteilung unbestätigt"),
    ]).example_text("unconfirmed").scope(DRYING_RESERVE_ENTRY),
    InputSpec::text("reserve_justification", "Case-specific evidence and justification", "Einzelfallbezogener Nachweis und Begründung").scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("reserve_coldest", "Lowest temperature reachable by airflow", "Niedrigste Temperatur im durchströmbaren Bereich", UnitId::Celsius).scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("reserve_dew", "Indoor dew point for the assessed conditions", "Raumlufttaupunkt für die beurteilten Randbedingungen", UnitId::Celsius).scope(DRYING_RESERVE_ENTRY),
    InputSpec::choice("reserve_panel", "Applicable closed timber panel", "Zutreffende geschlossene Holztafel", &[
        InputChoice::new("roof", "Roof", "Dach"), InputChoice::new("wall", "Wall", "Wand"), InputChoice::new("unconfirmed", "Unconfirmed", "Unbestätigt"),
    ]).scope(DRYING_RESERVE_ENTRY),
    InputSpec::choice("reserve_condensation", "Condensation in the annual balance", "Tauwasser in der Jahresbilanz", &[
        InputChoice::new("present", "Condensation occurs", "Tauwasser fällt an"), InputChoice::new("none", "No condensation", "Kein Tauwasser"), InputChoice::new("unconfirmed", "Unconfirmed", "Unbestätigt"),
    ]).scope(DRYING_RESERVE_ENTRY),
    InputSpec::text("reserve_plane", "No condensation: documented cold-side least vapour-pressure-gap plane", "Ohne Tauwasser: nachgewiesene kaltseitige Ebene mit geringster Dampfdruckdifferenz").scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("reserve_mc", "Annual total condensation M_c", "Jährliche gesamte Tauwassermasse M_c", UnitId::KilogramPerSquareMetre).scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("reserve_mev", "Annual evaporation M_ev", "Jährliche Verdunstungsmasse M_ev", UnitId::KilogramPerSquareMetre).scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("site_elevation", "Site elevation above sea level", "Standorthöhe über NN", UnitId::Metre)
        .range(-500.0, 9000.0).example(500.0).scope(SITE_ENTRY),
    InputSpec::choice("period_conditions", "Room conditions under §5.2.1", "Raumzustand nach 5.2.1", &[
        InputChoice::new("confirmed", "Residential or similar and eligible", "Wohn- oder wohnähnliche Nutzung im Anwendungsbereich"),
        InputChoice::new("excluded", "Room conditions exclude the period method", "Raumzustand schließt das Periodenverfahren aus"),
        InputChoice::new("unconfirmed", "Room conditions unconfirmed", "Raumzustand unbestätigt"),
    ]).example_text("confirmed").scope(SITE_ENTRY),
    InputSpec::text("roof_element", "Roof element ID", "Dachbauteil-ID").example_text("roof").scope(ROOF_ENTRY),
    InputSpec::choice("roof_exposure", "Roof cover and shading", "Dachdeckung und Verschattung", &[
        InputChoice::new("shaded-or-light", "Shaded or light-coloured roof", "Verschattetes oder helles Dach"),
        InputChoice::new("unshaded-dark", "Unshaded dark roof", "Unverschattetes dunkles Dach"),
        InputChoice::new("unconfirmed", "Roof exposure unconfirmed", "Dachrandbedingung unbestätigt"),
    ]).example_text("shaded-or-light").scope(ROOF_ENTRY),
    InputSpec::choice("slab_build_up", "Ground slab construction evidence", "Nachweis des Bodenplattenaufbaus", &[
        InputChoice::new("confirmed", "Heated occupied room, ground contact, specified waterproofing, screed and insulation", "Beheizter Aufenthaltsraum, Erdreichkontakt, vorgesehene Abdichtung, Estrich und Dämmung"),
        InputChoice::new("unconfirmed", "Slab construction unconfirmed", "Bodenplattenaufbau unbestätigt"),
    ]).example_text("confirmed").scope(SLAB_ENTRY),
    InputSpec::number("slab_room_side_sd", "Total s_d above the insulation", "Gesamt-s_d raumseitig der Dämmung", UnitId::Metre)
        .range(0.0, 1000000.0).example(24.0).scope(SLAB_ENTRY),
    InputSpec::choice("attic_build_up", "Attic ceiling construction evidence", "Nachweis des Dachdeckenaufbaus", &[
        InputChoice::new("confirmed", "Figure 17 assembly, outdoor openings and §5.3.1 confirmed", "Aufbau nach Bild 17, Außenöffnungen und 5.3.1 bestätigt"),
        InputChoice::new("unconfirmed", "Ceiling construction unconfirmed", "Dachdeckenaufbau unbestätigt"),
    ]).example_text("confirmed").scope(ATTIC_ENTRY),
    InputSpec::number("attic_area", "Attic plan area", "Grundfläche des Dachraums", UnitId::SquareMetre)
        .range(0.0, 1000000.0).example(90.0).scope(ATTIC_ENTRY),
    InputSpec::number("attic_openings", "Total free ventilation opening area", "Gesamtfläche freier Lüftungsöffnungen", UnitId::SquareMetre)
        .range(0.0, 1000000.0).example(0.20).scope(ATTIC_ENTRY),
    InputSpec::number("attic_upper_sd", "Total s_d of covering and decking", "Gesamt-s_d von Bodenbelag und Schalung", UnitId::Metre)
        .range(0.0, 1000000.0).example(1.0).scope(ATTIC_ENTRY),
    InputSpec::number("attic_insulation_sd", "Insulation s_d", "s_d der Dämmung", UnitId::Metre)
        .range(0.0, 1000000.0).example(5.0).scope(ATTIC_ENTRY),
    InputSpec::number("attic_air_seal_sd", "Room-side airtight layer s_d", "s_d der raumseitigen Luftdichtheitsschicht", UnitId::Metre)
        .range(0.0, 1000000.0).example(15.0).scope(ATTIC_ENTRY),
    InputSpec::number("attic_inboard_r_fraction", "Room-side share of thermal resistance", "Raumseitiger Anteil des Wärmedurchlasswiderstands", UnitId::One)
        .range(0.0, 1.0).example(0.15).scope(ATTIC_ENTRY),
    InputSpec::choice("perimeter_build_up", "Perimeter-insulated slab evidence", "Nachweis der Perimeterdämmung", &[
        InputChoice::new("confirmed", "Ground contact, perimeter insulation, DIN 18533 waterproofing and §5.3.1 confirmed", "Erdkontakt, Perimeterdämmung, Abdichtung nach DIN 18533 und 5.3.1 bestätigt"),
        InputChoice::new("unconfirmed", "Construction prerequisites unconfirmed", "Voraussetzungen des Aufbaus unbestätigt"),
    ]).example_text("confirmed").scope(PERIMETER_ENTRY),
    InputSpec::number("perimeter_inboard_r_fraction", "Share of layer resistance inward of waterproofing", "Widerstandsanteil raumseitig der Abdichtung", UnitId::One)
        .range(0.0, 1.0).example(0.20).scope(PERIMETER_ENTRY),
    InputSpec::choice("timber_layers_route", "Documented timber wall assembly", "Nachgewiesener Aufbau der Holzwand", &[
        InputChoice::new("cladding", "Timber wall with curtain cladding", "Holzwand mit vorgehängter Bekleidung"),
        InputChoice::new("small-elements", "Unventilated cladding of small elements with water-shedding layer", "Nicht belüftete kleinformatige Bekleidung mit wasserableitender Schicht"),
        InputChoice::new("etics-interior", "Interior lining and mineral-wool or wood-fibre ETICS with water-repellent render", "Innenbekleidung und WDVS aus Mineralwolle oder Holzfaser mit wasserabweisendem Putz"),
        InputChoice::new("etics-both", "Two-sided sheathing and mineral-wool or wood-fibre ETICS with water-repellent render", "Beidseitige Beplankung und WDVS aus Mineralwolle oder Holzfaser mit wasserabweisendem Putz"),
    ]).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::text("timber_layers_evidence", "Wall and evidence reference", "Referenz zu Wand und Nachweis").scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::choice("timber_layers_outboard_basis", "Exterior layer basis for the cladding routes", "Grundlage der Außenschicht bei Bekleidungen", &[
        InputChoice::new("diffusion-open", "Documented diffusion-open outer layer", "Nachgewiesene diffusionsoffene Außenschicht"),
        InputChoice::new("documented-product", "EN 13171 wood fibre, EAD 040005-00-1201 ETA or specifically approved insulation", "Holzfaser nach EN 13171, ETA nach EAD 040005-00-1201 oder speziell zugelassener Dämmstoff"),
        InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    ]).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::number("timber_layers_inboard_sd", "Room-side diffusion-retarding layer s_d", "s_d-Wert der raumseitigen diffusionshemmenden Schicht", UnitId::Metre).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::number("timber_layers_outboard_sd", "Diffusion-open outer layer or exterior sheathing s_d", "s_d-Wert der diffusionsoffenen Außenschicht oder Außenbeplankung", UnitId::Metre).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::number("timber_layers_protection_sd", "Additional water-shedding layer or water-repellent render s_d", "s_d-Wert der zusätzlichen wasserableitenden Schicht oder des wasserabweisenden Putzes", UnitId::Metre).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::choice("timber_layers_joints", "Penetrations and connections durably protected against rain", "Durchdringungen und Anschlüsse dauerhaft gegen Regen geschützt", TIMBER_EVIDENCE_CHOICES).scope(TIMBER_WALL_LAYERS_ENTRY),
    InputSpec::choice("timber_wall_route", "Documented timber-frame wall construction", "Nachgewiesener Aufbau der Holzfachwerkwand", &[
        InputChoice::new("infill", "Visible timber frame with insulating infill", "Sichtfachwerk mit wärmedämmender Ausfachung"),
        InputChoice::new("interior", "Interior insulation over timber and infill", "Innendämmung über Fachwerk und Ausfachung"),
        InputChoice::new("plastered", "Approved ETICS, rendered exterior insulation or insulating plaster", "Bauaufsichtlich geregeltes WDVS, verputzte Außendämmung oder Wärmedämmputz"),
        InputChoice::new("ventilated", "Exterior insulation with ventilated cladding", "Außendämmung mit hinterlüfteter Außenwandbekleidung"),
    ]).scope(TIMBER_WALL_ENTRY),
    InputSpec::text("timber_wall_evidence", "Wall and evidence reference", "Referenz zu Wand und Nachweis").scope(TIMBER_WALL_ENTRY),
    InputSpec::choice("timber_wall_airtight", "Room-side airtight layer present", "Raumseitige Luftdichtheitsschicht vorhanden", TIMBER_EVIDENCE_CHOICES).scope(TIMBER_WALL_ENTRY),
    InputSpec::choice("timber_wall_rain_excluded", "Wind-driven rain exposure excluded for interior insulation", "Schlagregenbeanspruchung bei Innendämmung ausgeschlossen", TIMBER_EVIDENCE_CHOICES).scope(TIMBER_WALL_ENTRY),
    InputSpec::choice("timber_wall_flow_blocked", "Room airflow into or behind interior insulation prevented", "Raumluftströmung in oder hinter die Innendämmung unterbunden", TIMBER_EVIDENCE_CHOICES).scope(TIMBER_WALL_ENTRY),
    InputSpec::number("timber_wall_r", "Thermal resistance of interior insulation", "Wärmedurchlasswiderstand der Innendämmung", UnitId::SquareMetreKelvinPerWatt).scope(TIMBER_WALL_ENTRY),
    InputSpec::number("timber_wall_sd", "s_d of lining, interior insulation or the rendered exterior system", "s_d-Wert von Innenbekleidung, Innendämmung oder verputzter Außendämmung", UnitId::Metre).scope(TIMBER_WALL_ENTRY),
    InputSpec::choice("wall_build_up", "Room-side wall insulation evidence", "Nachweis der Innendämmung", &[
        InputChoice::new("confirmed", "§5.3.1, rain protection and prevention of room airflow behind insulation confirmed", "5.3.1, Schlagregenschutz und Verhinderung der Hinterströmung bestätigt"),
        InputChoice::new("unconfirmed", "Construction prerequisites unconfirmed", "Voraussetzungen des Aufbaus unbestätigt"),
    ]).example_text("confirmed").scope(WALL_ENTRY),
    InputSpec::number("wall_insulation_r", "Thermal resistance of internal insulation", "Wärmedurchlasswiderstand der Innendämmung", UnitId::SquareMetreKelvinPerWatt)
        .range(0.0, 100.0).example(0.75).scope(WALL_ENTRY),
    InputSpec::number("wall_inboard_sd", "Total s_d of insulation and room-side lining", "Gesamt-s_d der Dämmung einschließlich raumseitiger Bekleidung", UnitId::Metre)
        .range(0.0, 1000000.0).example(0.5).scope(WALL_ENTRY),
    InputSpec::choice("table3_roof_build_up", "Figure 4 or Figure 5 roof evidence", "Nachweis des Dachaufbaus nach Bild 4 oder 5", &[
        InputChoice::new("confirmed", "Figure 4 or 5 assembly, required materials, weather protection and §5.3.1 confirmed", "Aufbau nach Bild 4 oder 5, vorgesehene Baustoffe, Witterungsschutz und 5.3.1 bestätigt"),
        InputChoice::new("unconfirmed", "Construction prerequisites unconfirmed", "Voraussetzungen des Aufbaus unbestätigt"),
    ]).example_text("confirmed").scope(UNVENTILATED_ROOF_ENTRY),
    InputSpec::number("table3_roof_outboard_sd", "Total s_d above insulation up to the ventilated layer", "Gesamt-s_d oberhalb der Dämmung bis zur belüfteten Luftschicht", UnitId::Metre)
        .range(0.0, 1000000.0).example(0.3).scope(UNVENTILATED_ROOF_ENTRY),
    InputSpec::number("table3_roof_inboard_sd", "Total s_d below insulation", "Gesamt-s_d unterhalb der Dämmung", UnitId::Metre)
        .range(0.0, 1000000.0).example(2.0).scope(UNVENTILATED_ROOF_ENTRY),
    InputSpec::number("table3_roof_inboard_r_fraction", "Room-side thermal resistance share in the least insulated path", "Raumseitiger Widerstandsanteil im Gefach mit dem geringsten Widerstand", UnitId::One)
        .range(0.0, 1.0).example(0.20).scope(UNVENTILATED_ROOF_ENTRY),
    InputSpec::text("condensate_element", "Envelope element ID", "Hüllbauteil-ID").example_text("wall").scope(MATERIAL_ENTRY),
    InputSpec::choice("condensate_capillarity", "Capillary absorption at wet interfaces", "Kapillare Wasseraufnahme an Tauwasserebenen", &[
        InputChoice::new("absorbing", "All materials adjoining wet interfaces have Ww ≥ 0.1 kg/(m²√h)", "Alle angrenzenden Baustoffe haben Ww ≥ 0,1 kg/(m²√h)"),
        InputChoice::new("limited", "A material adjoining a wet interface has Ww < 0.1 kg/(m²√h)", "Ein angrenzender Baustoff hat Ww < 0,1 kg/(m²√h)"),
        InputChoice::new("unconfirmed", "Capillary absorption unconfirmed", "Kapillare Wasseraufnahme unbestätigt"),
    ]).example_text("absorbing").scope(MATERIAL_ENTRY),
    InputSpec::choice("condensate_damage", "Durability under the assessed condensate", "Beständigkeit gegenüber dem beurteilten Tauwasser", &[
        InputChoice::new("resistant", "Material durability and function verified", "Beständigkeit und Funktionsfähigkeit der Baustoffe nachgewiesen"),
        InputChoice::new("damage", "Material damage or loss of function identified", "Baustoffschaden oder Funktionsverlust festgestellt"),
        InputChoice::new("unconfirmed", "Material durability unconfirmed", "Beständigkeit der Baustoffe unbestätigt"),
    ]).example_text("resistant").scope(MATERIAL_ENTRY),
    InputSpec::number("condensate_timber_increase", "Maximum timber moisture increase, 0 if none exposed", "Höchste Feuchtezunahme bei Holz, 0 ohne betroffenes Holz", UnitId::Percent)
        .range(0.0, 1000.0).example(0.0).scope(MATERIAL_ENTRY),
    InputSpec::number("condensate_wood_product_increase", "Maximum non-exempt wood-product moisture increase, 0 if none exposed", "Höchste Feuchtezunahme bei nicht ausgenommenen Holzwerkstoffen, 0 ohne solche", UnitId::Percent)
        .range(0.0, 1000.0).example(0.0).scope(MATERIAL_ENTRY),
    InputSpec::choice("vent_roof_basis", "Figure 15 or 16 build-up and continuous airflow", "Aufbau nach Bild 15 oder 16 und durchgehende Belüftung", &[
        InputChoice::new("confirmed", "Assembly, unobstructed airflow accounting for tolerances and §5.3.1 confirmed", "Aufbau, freie Anströmung mit Toleranzen und 5.3.1 bestätigt"),
        InputChoice::new("unconfirmed", "Roof construction or ventilation path unconfirmed", "Dachaufbau oder Luftweg unbestätigt"),
    ]).example_text("confirmed").scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_slope", "Roof slope", "Dachneigung", UnitId::Degree).example(4.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::choice("vent_outlet_type", "Opening at the other end of the airflow path", "Öffnung am anderen Ende des Luftwegs", &[
        InputChoice::new("opposite", "Opposing edge of a low-slope roof", "Gegenüberliegender Rand eines flach geneigten Daches"),
        InputChoice::new("mono", "Eave or mono-pitch roof termination", "Traufe oder Pultdachabschluss"),
        InputChoice::new("ridge", "Ridge or hip", "First oder Grat"),
    ]).example_text("opposite").scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_channel_area", "Low slope, tributary sloped area of the air path", "Flache Neigung, zugehörige geneigte Dachfläche des Luftwegs", UnitId::SquareMetre).example(80.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_channel_width", "Low slope, clear width of the air path section", "Flache Neigung, lichte Breite des Luftquerschnitts", UnitId::Metre).example(10.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_length", "Low slope, distance between the openings", "Flache Neigung, Abstand der Lüftungsöffnungen", UnitId::Metre).example(8.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_height", "Free air layer height", "Freie Lüftungshöhe", UnitId::Metre).example(0.06).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_inlet_tributary", "Sloped roof area belonging to the eave or first edge", "Geneigte Dachfläche zur Traufe oder zum ersten Rand", UnitId::SquareMetre).example(80.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_inlet_length", "Length of the eave or first edge", "Länge der Traufe oder des ersten Rands", UnitId::Metre).example(8.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_inlet_free", "Free opening area at the eave or first edge", "Freier Öffnungsquerschnitt an Traufe oder erstem Rand", UnitId::SquareMetre).example(0.18).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_outlet_tributary", "Sloped roof area belonging to the other opening", "Geneigte Dachfläche zur anderen Öffnung", UnitId::SquareMetre).example(80.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_outlet_length", "Length of the other opening edge", "Randlänge der anderen Öffnung", UnitId::Metre).example(8.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_outlet_free", "Free opening area at the other edge", "Freier Öffnungsquerschnitt am anderen Rand", UnitId::SquareMetre).example(0.18).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_sd", "Room-side diffusion-equivalent thickness s_d,i", "Raumseitige diffusionsäquivalente Luftschichtdicke s_d,i", UnitId::Metre).example(110.0).scope(VENTILATED_ROOF_ENTRY),
    InputSpec::number("vent_inboard_r", "Low slope, thermal resistance share room-side of the diffusion control layer", "Flache Neigung, Wärmedurchlasswiderstandsanteil raumseitig der diffusionsbegrenzenden Schicht", UnitId::One).example(0.15).scope(VENTILATED_ROOF_ENTRY),
];

/// 📚️ DIN 4108 design cases for determining the scope and summer boundary conditions of Annex A.
pub struct Din4108PeriodCases;

impl Din4108PeriodCases {
    /// 📋️ Whether the period and construction catalogue owns this entry.
    pub(crate) fn contains(id: &str) -> bool {
        ENTRIES.iter().any(|entry| entry.id == id)
    }
}

impl CaseCatalogue for Din4108PeriodCases {
    fn entries() -> Vec<CaseEntry> {
        ENTRIES.to_vec()
    }

    fn vocabulary() -> &'static [InputSpec] {
        INPUTS
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        let key = match entry.id {
            SITE_ENTRY => "period_conditions",
            SLAB_ENTRY => "slab_build_up",
            ATTIC_ENTRY => "attic_build_up",
            PERIMETER_ENTRY => "perimeter_build_up",
            TIMBER_WALL_LAYERS_ENTRY => "timber_layers_route",
            TIMBER_WALL_ENTRY => "timber_wall_route",
            WALL_ENTRY => "wall_build_up",
            MASONRY_CLADDING_ENTRY => "masonry_cladding_route",
            UNVENTILATED_ROOF_ENTRY => "table3_roof_build_up",
            VENTILATED_ROOF_ENTRY => "vent_roof_basis",
            DRYING_RESERVE_ENTRY => "reserve_method",
            ROOF_DIFFUSION_ENTRY => "diffusion_basis",
            ROOF_VARIABLE_ENTRY => "variable_roof_basis",
            MATERIAL_ENTRY => "condensate_capillarity",
            _ => "roof_exposure",
        };
        let values = CaseValues::default().with_text(key, "unconfirmed");
        DesignCase { id: id.into(), label_en: entry.en.into(), label_de: entry.de.into(), entry_id: entry.id.into(), values }
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        if entry.id == ROOF_VARIABLE_ENTRY { return variable_roof_report(annex, case); }
        let check = CheckResult::assess(
            format!("din4108-3.annex-a.basis.{}", case.id),
            STANDARD, ClauseId::new("DIN 4108-3", if entry.id == ROOF_ENTRY { "Annex A" } else { "5" }, entry.clause),
            SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(entry.en, entry.de)),
            LocalizedCopy::new(entry.en, entry.de),
        ).annex(annex);
        if entry.id == DRYING_RESERVE_ENTRY {
            let (status, explanation) = drying_reserve_case(&case.values);
            return vec![check.status(status).explanation(explanation).build()];
        }
        if entry.id == MASONRY_CLADDING_ENTRY {
            let result = masonry_cladding::assess(&case.values);
            let status = match result { Some(true) => CheckStatus::Pass, Some(false) => CheckStatus::Fail, None => CheckStatus::UnverifiedBasis };
            return vec![check.status(status).explanation(LocalizedCopy::new(
                "For the documented eligible wall and conditions, mortared cladding to DIN 18515-1 needs at least 5% joint area. The stated one-sided ventilation example has a 100 cm²/m opening; other opening sizes remain unverified. This checks only the selected condition.",
                "Bei dokumentierter Eignung von Wand und Randbedingungen benötigt angemörtelte Bekleidung nach DIN 18515-1 mindestens 5 % Fugenanteil. Das angegebene Beispiel mit einseitiger Belüftung hat eine Öffnung von 100 cm²/m; andere Öffnungsgrößen bleiben ungeprüft. Geprüft wird nur die gewählte Bedingung."
            )).build()];
        }
        if entry.id == ROOF_DIFFUSION_ENTRY {
            let (status, explanation) = roof_diffusion_case(&case.values);
            return vec![check.status(status).explanation(explanation).build()];
        }
        if entry.id == MATERIAL_ENTRY {
            let identified = case.values.texts.get("condensate_element").is_some_and(|id| !id.trim().is_empty());
            let status = if identified && material_scope_value(&case.values).is_some() { CheckStatus::Info } else { CheckStatus::UnverifiedBasis };
            return vec![check.status(status).explanation(LocalizedCopy::new(
                "Link the material evidence to the envelope element ID. Enter the maximum mass-percent moisture increases. Exclude the wood-wool lightweight and multilayer lightweight boards covered by EN 13168 from the 3% check.",
                "Baustoffnachweise mit der Hüllbauteil-ID verknüpfen. Maximale Feuchtezunahmen in Masseprozent eingeben. Holzwolle-Leichtbauplatten und Mehrschicht-Leichtbauplatten nach EN 13168 von der 3-%-Prüfung ausnehmen.",
            )).build()];
        }
        if !matches!(entry.id, SITE_ENTRY | ROOF_ENTRY) {
            let (status, explanation) = construction_case(entry.id, &case.values);
            return vec![check.status(status).explanation(explanation).build()];
        }
        let assessment = if entry.id == SITE_ENTRY {
            match site_scope_value(&case.values) {
                Some(true) => check.status(CheckStatus::Info).explanation(LocalizedCopy::new(
                    "The recorded elevation and room conditions are within the selected scope.",
                    "Die erfasste Standorthöhe und der Raumzustand liegen im gewählten Anwendungsbereich.",
                )),
                Some(false) => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                    "The period method is excluded. Use the assessment under Annex D.",
                    "Das Periodenverfahren ist ausgeschlossen. Nachweis nach Anhang D führen.",
                )),
                None => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                    "Enter the elevation and confirm the room conditions under §5.2.1.",
                    "Standorthöhe eingeben und Raumzustand nach 5.2.1 bestätigen.",
                )),
            }
        } else {
            match roof_exposure_value(&case.values) {
                Some(exposure) if case.values.texts.get("roof_element").is_some_and(|id| !id.trim().is_empty()) => {
                    check.status(CheckStatus::Info).explanation(LocalizedCopy::new(
                        &format!("Evaporation-period interface saturation pressure {} Pa.", exposure.pressure_pa()),
                        &format!("Sättigungsdampfdruck in der Verdunstungsperiode {} Pa.", exposure.pressure_pa()),
                    ))
                }
                _ => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                    "Enter the roof element ID and select its cover and shading.",
                    "Dachbauteil-ID eingeben und Deckung sowie Verschattung auswählen.",
                )),
            }
        };
        vec![assessment.build()]
    }
}

fn variable_roof_report(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let num = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let figure = text("variable_roof_figure");
    let documented = text("variable_roof_basis") == "confirmed" && !text("variable_roof_report").trim().is_empty();
    let results = variable_roof_limits(figure, num("variable_roof_wet_rh"), num("variable_roof_wet_sd"), num("variable_roof_dry_rh"), num("variable_roof_dry_sd"), num("variable_roof_room_r"), num("variable_roof_total_r"));
    let conditions = [
        ("wet", "Wet-test diffusion thickness", "Diffusionsdicke der Feuchtprüfung", "Wet test at 88–92% RH. Maximum s_d is 0.5 m for Figure 11 and 1.0 m for Figures 8 and 14.", "Feuchtprüfung bei 88–92 % r. F. Höchstwert s_d 0,5 m für Bild 11 und 1,0 m für Bild 8 und 14."),
        ("dry", "Dry-test diffusion thickness", "Diffusionsdicke der Trockenprüfung", "Dry test at 23–27% RH. Figure 11 requires s_d from 2.0 to 10.0 m. Figures 8 and 14 require at least 4.0 m.", "Trockenprüfung bei 23–27 % r. F. Bild 11 fordert s_d von 2,0 bis 10,0 m. Bild 8 und 14 fordern mindestens 4,0 m."),
        ("room", "Room-side thermal resistance share", "Raumseitiger Wärmedurchlasswiderstandsanteil", "Use the bay with the lowest total layer resistance. Room-side layers may contribute at most 20%.", "Gefach mit dem kleinsten gesamten Schichtwiderstand zugrunde legen. Raumseitige Schichten dürfen höchstens 20 % beitragen."),
    ];
    conditions.into_iter().zip(results).take(if figure == "11" { 3 } else { 2 }).map(|((key, en, de, hint_en, hint_de), result)| {
        let title = LocalizedCopy::new(en, de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let (status, explanation) = match (documented, result) {
            (true, Some(met)) => (if met { CheckStatus::Pass } else { CheckStatus::Fail }, LocalizedCopy::new(hint_en, hint_de)),
            (true, None) => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(hint_en, hint_de)),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Identify the roof figure and provide the assessment and product test reference.", "Dachbild angeben und Aufbaubeurteilung sowie Produktprüfnachweis erfassen.")),
        };
        CheckResult::assess(format!("din4108-3.roof-variable-sd.{key}.{}", case.id), STANDARD, ClauseId::new("DIN 4108-3", "5", if key == "room" { "5.3.4.2.1" } else { "Table 4" }), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    }).collect()
}

fn construction_case(entry: &str, values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    if entry == VENTILATED_ROOF_ENTRY {
        return ventilated_roof_case(values);
    }
    let number = |key: &str| values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let confirmed = |key: &str| values.texts.get(key).is_some_and(|value| value == "confirmed");
    if entry == SLAB_ENTRY {
        let sd_m = number("slab_room_side_sd");
        return match (confirmed("slab_build_up"), internal_slab_sd_recommendation(sd_m)) {
            (true, Some(true)) => (CheckStatus::Info, LocalizedCopy::new(
                &format!("Room-side s_d of {sd_m:.2} m meets the 20 m recommendation."),
                &format!("Der raumseitige s_d-Wert von {sd_m:.2} m erfüllt die Empfehlung von 20 m."),
            )),
            (true, Some(false)) => (CheckStatus::Info, LocalizedCopy::new(
                &format!("Room-side s_d of {sd_m:.2} m is below the 20 m recommendation."),
                &format!("Der raumseitige s_d-Wert von {sd_m:.2} m liegt unter der Empfehlung von 20 m."),
            )),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Confirm the construction under §5.3.3.3 and enter the total room-side s_d.",
                "Aufbau nach 5.3.3.3 bestätigen und den gesamten raumseitigen s_d-Wert eingeben.",
            )),
        };
    }
    let checked = |basis, limit| match (basis, limit) {
        (true, Some(true)) => CheckStatus::Pass,
        (true, Some(false)) => CheckStatus::Fail,
        _ => CheckStatus::UnverifiedBasis,
    };
    match entry {
        PERIMETER_ENTRY => {
            let result = perimeter_slab_limit(number("perimeter_inboard_r_fraction"));
            return (checked(confirmed("perimeter_build_up"), result), LocalizedCopy::new(
                "Confirm the slab assembly. The resistance share inward of the waterproofing must be at most 20%.",
                "Bodenplattenaufbau bestätigen. Der Widerstandsanteil raumseitig der Abdichtung darf höchstens 20 % betragen.",
            ));
        }
        TIMBER_WALL_LAYERS_ENTRY => {
            let text = |key| values.texts.get(key).map_or("", String::as_str);
            let joints_protected = match text("timber_layers_joints") { "yes" => Some(true), "no" => Some(false), _ => None };
            let result = (!text("timber_layers_evidence").trim().is_empty()).then(|| timber_wall_layer_limits(TimberWallLayers {
                route: text("timber_layers_route"), outboard_basis: text("timber_layers_outboard_basis"), inboard_sd: number("timber_layers_inboard_sd"),
                outboard_sd: number("timber_layers_outboard_sd"), protective_sd: number("timber_layers_protection_sd"), joints_protected,
            })).flatten();
            let status = match result {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            return (status, LocalizedCopy::new(
                "Document the selected construction and protected details. Room-side s_d must be at least 2 m. The outer diffusion-open layer or required outer sheathing may be at most 0.3 m. The additional water-shedding layer may be at most 0.3 m and the water-repellent render at most 0.7 m.",
                "Gewählten Aufbau und geschützte Details nachweisen. Raumseitig sind mindestens 2 m s_d erforderlich. Die diffusionsoffene Außenschicht oder erforderliche Außenbeplankung darf höchstens 0,3 m aufweisen. Für die zusätzliche wasserableitende Schicht gelten höchstens 0,3 m und für den wasserabweisenden Putz höchstens 0,7 m.",
            ));
        }
        TIMBER_WALL_ENTRY => {
            let text = |key| values.texts.get(key).map_or("", String::as_str);
            let evidence = |key| match text(key) { "yes" => Some(true), "no" => Some(false), _ => None };
            let result = (!text("timber_wall_evidence").trim().is_empty()).then(|| timber_frame_wall_limits(
                text("timber_wall_route"), evidence("timber_wall_airtight"), evidence("timber_wall_rain_excluded"),
                evidence("timber_wall_flow_blocked"), number("timber_wall_r"), number("timber_wall_sd"),
            )).flatten();
            let status = match result {
                Some(true) => CheckStatus::Pass,
                Some(false) => CheckStatus::Fail,
                None => CheckStatus::UnverifiedBasis,
            };
            return (status, LocalizedCopy::new(
                "All routes need a room-side airtight layer. Visible infill needs a room lining s_d of 1–2 m. Interior insulation must exclude wind-driven rain and room airflow, with R at most 1.0 m²·K/W and s_d of 1–2 m above R = 0.5. Rendered exterior insulation needs s_d at most 2 m.",
                "Alle Varianten benötigen eine raumseitige Luftdichtheitsschicht. Sichtfachwerk benötigt 1–2 m s_d der Innenbekleidung. Innendämmung setzt Schutz vor Schlagregen und Raumluftströmung voraus, mit R höchstens 1,0 m²·K/W und 1–2 m s_d oberhalb R = 0,5. Verputzte Außendämmung benötigt höchstens 2 m s_d.",
            ));
        }
        WALL_ENTRY => {
            let result = interior_wall_limit(number("wall_insulation_r"), number("wall_inboard_sd"));
            return (checked(confirmed("wall_build_up"), result), LocalizedCopy::new(
                "Confirm the wall assembly. The insulation resistance must be at most 1.0 m²K/W. Above 0.5 m²K/W the combined room-side s_d must be at least 0.5 m.",
                "Wandaufbau bestätigen. Der Dämmwiderstand darf höchstens 1,0 m²K/W betragen. Über 0,5 m²K/W muss der raumseitige Gesamt-s_d-Wert mindestens 0,5 m betragen.",
            ));
        }
        UNVENTILATED_ROOF_ENTRY => {
            let outboard_sd = number("table3_roof_outboard_sd");
            let result = unventilated_roof_limit(outboard_sd, number("table3_roof_inboard_sd"), number("table3_roof_inboard_r_fraction"));
            let explanation = match unventilated_roof_minimum_sd(outboard_sd) {
                Some(minimum) => LocalizedCopy::new(
                    &format!("Confirm the Figure 4 or 5 assembly. Table 3 requires room-side s_d ≥ {minimum:.3} m and the room-side resistance share must be at most 20%."),
                    &format!("Aufbau nach Bild 4 oder 5 bestätigen. Tabelle 3 fordert raumseitig s_d ≥ {minimum:.3} m. Der raumseitige Widerstandsanteil darf höchstens 20 % betragen."),
                ),
                None => LocalizedCopy::new(
                    "Confirm the Figure 4 or 5 assembly and enter the exterior and interior s_d. Table 3 covers exterior s_d up to 2 m.",
                    "Aufbau nach Bild 4 oder 5 bestätigen und den äußeren und inneren s_d-Wert eingeben. Tabelle 3 erfasst äußere s_d-Werte bis 2 m.",
                ),
            };
            return (checked(confirmed("table3_roof_build_up"), result), explanation);
        }
        _ => {}
    }
    let ceiling = AtticCeiling {
        attic_area_m2: number("attic_area"),
        ventilation_openings_m2: number("attic_openings"),
        upper_sd_m: number("attic_upper_sd"),
        insulation_sd_m: number("attic_insulation_sd"),
        airtight_layer_sd_m: number("attic_air_seal_sd"),
        room_side_resistance_fraction: number("attic_inboard_r_fraction"),
    };
    match (confirmed("attic_build_up"), attic_ceiling_limits(ceiling)) {
        (true, Some(limits)) => (if limits.meets_limits { CheckStatus::Pass } else { CheckStatus::Fail }, LocalizedCopy::new(
            &format!("Figure 17 requires openings ≥ {:.3} m², upper s_d ≤ {:.1} m, airtight layer s_d ≥ 10 m and room-side resistance share ≤ 20%.", limits.minimum_openings_m2, limits.maximum_upper_sd_m),
            &format!("Bild 17 fordert Öffnungen ≥ {:.3} m², oberen s_d-Wert ≤ {:.1} m, s_d-Wert der Luftdichtheitsschicht ≥ 10 m und raumseitigen Widerstandsanteil ≤ 20%.", limits.minimum_openings_m2, limits.maximum_upper_sd_m),
        )),
        _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Confirm the Figure 17 construction and enter the opening area and layer values.",
            "Aufbau nach Bild 17 bestätigen und Öffnungsfläche sowie Schichtwerte eingeben.",
        )),
    }
}

fn site_scope_value(values: &CaseValues) -> Option<bool> {
    let elevation = values.numbers.get("site_elevation").copied().and_then(annex_a_elevation_in_scope);
    let known = values.texts.get("period_conditions").map(String::as_str);
    match (elevation, known) {
        (Some(false), _) | (_, Some("excluded")) => Some(false),
        (Some(true), Some("confirmed")) => Some(true),
        _ => None,
    }
}

fn roof_exposure_value(values: &CaseValues) -> Option<AnnexADryingExposure> {
    match values.texts.get("roof_exposure").map(String::as_str) {
        Some("shaded-or-light") => Some(AnnexADryingExposure::ShadedOrLightRoof),
        Some("unshaded-dark") => Some(AnnexADryingExposure::UnshadedDarkRoof),
        _ => None,
    }
}

fn material_scope_value(values: &CaseValues) -> Option<CondensateMaterials> {
    let limited_capillarity = match values.texts.get("condensate_capillarity")?.as_str() {
        "absorbing" => false,
        "limited" => true,
        _ => return None,
    };
    let materials_resist_damage = match values.texts.get("condensate_damage")?.as_str() {
        "resistant" => true,
        "damage" => false,
        _ => return None,
    };
    let timber_increase_pp = *values.numbers.get("condensate_timber_increase")?;
    let wood_product_increase_pp = *values.numbers.get("condensate_wood_product_increase")?;
    if ![timber_increase_pp, wood_product_increase_pp].into_iter().all(|value| value.is_finite() && value >= 0.0) {
        return None;
    }
    Some(CondensateMaterials { limited_capillarity, materials_resist_damage, timber_increase_pp, wood_product_increase_pp })
}

/// 🌦️ Scope and exposure for an envelope check, resolved from authored design cases.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PeriodBasis {
    pub site_scope: Option<bool>,
    pub roof_exposure: Option<AnnexADryingExposure>,
    pub materials: Option<CondensateMaterials>,
}

/// 🗺️ The site case and the selected element's roof case each have one authoritative row.
pub fn period_basis(cases: impl IntoIterator<Item = DesignCase>, element_id: &str) -> PeriodBasis {
    let mut site_cases = 0;
    let mut roof_cases = 0;
    let mut material_cases = 0;
    let mut basis = PeriodBasis::default();
    for case in cases {
        match case.entry_id.as_str() {
            SITE_ENTRY => {
                site_cases += 1;
                basis.site_scope = site_scope_value(&case.values);
            }
            ROOF_ENTRY if case.values.texts.get("roof_element").is_some_and(|id| id == element_id) => {
                roof_cases += 1;
                basis.roof_exposure = roof_exposure_value(&case.values);
            }
            MATERIAL_ENTRY if case.values.texts.get("condensate_element").is_some_and(|id| id == element_id) => {
                material_cases += 1;
                basis.materials = material_scope_value(&case.values);
            }
            _ => {}
        }
    }
    if site_cases != 1 { basis.site_scope = None; }
    if roof_cases != 1 { basis.roof_exposure = None; }
    if material_cases != 1 { basis.materials = None; }
    basis
}

fn roof_diffusion_case(values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let text = |key| values.texts.get(key).map_or("", String::as_str);
    let tight = |key| values.numbers.get(key).is_some_and(|sd| sd.is_finite() && *sd >= 1500.0);
    if !text("diffusion_element").trim().is_empty() && matches!(text("diffusion_figure"), "13" | "14") && text("diffusion_basis") == "confirmed" {
        match text("diffusion_route") {
            "insulation" if tight("diffusion_layer3_sd") => return (CheckStatus::Info, LocalizedCopy::new(
                "The documented diffusion-tight insulation permits lower s_d values in layers 2 and 4. Other roof requirements require separate evidence.",
                "Die nachgewiesene diffusionsdichte Dämmung erlaubt niedrigere s_d-Werte in Schicht 2 und 4. Weitere Dachanforderungen erfordern eigene Nachweise.",
            )),
            "barrier" if tight("diffusion_layer4_sd") && text("diffusion_water") == "excluded" => return (CheckStatus::Info, LocalizedCopy::new(
                "The documented vapour barrier and excluded water exposure permit a lower s_d value in layer 2. Other roof requirements require separate evidence.",
                "Die nachgewiesene Dampfsperre und ausgeschlossene Wassereinwirkung erlauben einen niedrigeren s_d-Wert in Schicht 2. Weitere Dachanforderungen erfordern eigene Nachweise.",
            )),
            _ => {}
        }
    }
    (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
        "Identify the roof and document the figure and the selected layer with s_d at least 1,500 m. For the layer 4 route, confirm that persistent standing water and damp covers are excluded.",
        "Das Dach identifizieren und das Bild sowie die gewählte Schicht mit s_d von mindestens 1.500 m nachweisen. Bei Schicht 4 auch langfristig stehendes Wasser und dauerhaft feuchte Deckschichten ausschließen.",
    ))
}

fn drying_reserve_case(values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let text = |key| values.texts.get(key).map(String::as_str).unwrap_or("");
    let documented = !text("reserve_element").trim().is_empty()
        && text("reserve_basis") == "confirmed"
        && !text("reserve_justification").trim().is_empty();
    if text("reserve_method") == "balance" {
        let minimum = match text("reserve_panel") { "roof" => Some(0.250), "wall" => Some(0.100), _ => None };
        let mass = values.numbers.get("reserve_mc").zip(values.numbers.get("reserve_mev"));
        if let (true, Some(minimum), Some((&mc, &mev))) = (documented, minimum, mass) {
            let plane = match text("reserve_condensation") {
                "present" => mc > 0.0,
                "none" => mc == 0.0 && !text("reserve_plane").trim().is_empty(),
                _ => false,
            };
            if plane && mc.is_finite() && mev.is_finite() && mc >= 0.0 && mev >= 0.0 && (mc + minimum).is_finite() && mc + minimum > mc {
                let required = mc + minimum;
                let status = if mev >= required || required - mev <= 4.0 * f64::EPSILON * required.abs().max(mev.abs()).max(1.0) { CheckStatus::Pass } else { CheckStatus::Fail };
                return (status, LocalizedCopy::new(
                    format!("Annual drying reserve M_ev − M_c = {:.3} kg/m²; minimum {:.3} kg/m² per year. Other moisture checks remain applicable.", mev - mc, minimum),
                    format!("Jährliche Trocknungsreserve M_ev − M_c = {:.3} kg/m²; Mindestwert {:.3} kg/m² pro Jahr. Andere Feuchteschutznachweise bleiben erforderlich.", mev - mc, minimum),
                ));
            }
        }
        return (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document DIN 68800-2 applicability, the closed panel and annual masses. Without condensation, document the cold-side plane with the smallest saturation-to-vapour-pressure gap.",
            "Anwendbarkeit der DIN 68800-2, geschlossene Holztafel und jährliche Massen nachweisen. Ohne Tauwasser die kaltseitige Ebene mit der kleinsten Differenz zwischen Sättigungs- und Wasserdampfteildruck nachweisen.",
        ));
    }
    let exempt = documented && match text("reserve_method") {
        "temperature" => match (values.numbers.get("reserve_coldest"), values.numbers.get("reserve_dew")) {
            (Some(coldest), Some(dew)) => coldest.is_finite() && dew.is_finite() && coldest > dew,
            _ => false,
        },
        "airtight" => true,
        _ => false,
    };
    if exempt {
        (CheckStatus::Info, LocalizedCopy::new(
            "The documented basis permits omission of the additional drying reserve for airflow moisture. Other condensation and drying checks remain applicable.",
            "Die dokumentierte Grundlage erlaubt den Entfall der zusätzlichen Trocknungsreserve für Feuchteeintrag durch Luftströmung. Andere Tauwasser- und Verdunstungsnachweise bleiben erforderlich.",
        ))
    } else {
        (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "The exemption is not established. Link the element, assess and justify the selected basis; for the temperature route the coldest reachable point must remain strictly above the indoor dew point.",
            "Der Entfall ist nicht nachgewiesen. Bauteil verknüpfen, gewählte Grundlage beurteilen und begründen; bei der Temperaturmethode muss der kälteste durchströmte Punkt stets über dem Raumlufttaupunkt liegen.",
        ))
    }
}

fn ventilated_roof_case(values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let text = |key| values.texts.get(key).map(String::as_str);
    let number = |key| values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let missing = || (CheckStatus::NotApplicable, LocalizedCopy::new(
        "Confirm the construction and provide the applicable geometry, openings and diffusion inputs.",
        "Aufbau bestätigen und zutreffende Geometrie, Öffnungen und Diffusionskennwerte eingeben.",
    ));
    if text("vent_roof_basis") != Some("confirmed") {
        return missing();
    }
    let outlet_type = match text("vent_outlet_type") {
        Some("opposite") => Outlet::OppositeEdge,
        Some("mono") => Outlet::EaveOrMonoPitch,
        Some("ridge") => Outlet::RidgeOrHip,
        _ => return missing(),
    };
    let roof = VentilatedRoof {
        slope_deg: number("vent_slope"), channel_roof_area_m2: number("vent_channel_area"),
        channel_width_m: number("vent_channel_width"), path_length_m: number("vent_length"),
        free_height_m: number("vent_height"),
        inlet: Opening { roof_area_m2: number("vent_inlet_tributary"), length_m: number("vent_inlet_length"), free_m2: number("vent_inlet_free") },
        outlet: Opening { roof_area_m2: number("vent_outlet_tributary"), length_m: number("vent_outlet_length"), free_m2: number("vent_outlet_free") },
        outlet_type, inboard_sd_m: number("vent_sd"), inboard_r_fraction: number("vent_inboard_r"),
    };
    let Some(limits) = roof.evaluate() else { return missing() };
    let extra = if limits.low_slope {
        (" Opposing edges, at most 10 m airflow length and at most 20% room-side thermal resistance are also required.",
         " Zusätzlich sind gegenüberliegende Ränder, höchstens 10 m Luftweglänge und höchstens 20 % raumseitiger Wärmedurchlasswiderstand erforderlich.")
    } else { ("", "") };
    let status = if limits.complies { CheckStatus::Pass } else { CheckStatus::Fail };
    (status, LocalizedCopy::new(
        format!("The free height must reach {:.3} m, free openings {:.4} and {:.4} m², and room-side s_d at least {:.0} m.{}", limits.height_m, limits.inlet_m2, limits.outlet_m2, limits.inboard_sd_m, extra.0),
        format!("Die freie Höhe muss {:.3} m, die freien Öffnungen {:.4} und {:.4} m² und der raumseitige s_d-Wert mindestens {:.0} m erreichen.{}", limits.height_m, limits.inlet_m2, limits.outlet_m2, limits.inboard_sd_m, extra.1),
    ))
}

#[cfg(test)]
mod reserve_tests {
    use super::*;

    #[test]
    fn annual_drying_reserve_balance_requires_applicability_and_plane() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/💧reserve/balance.json")).unwrap();
        for fixture in fixtures.as_array().unwrap() {
            let mut values = CaseValues::default().with_text("reserve_method", "balance").with_text("reserve_element", "element").with_text("reserve_justification", "documented annual calculation");
            for key in ["panel", "condensation", "basis", "plane"] { values.texts.insert(format!("reserve_{key}"), fixture[key].as_str().unwrap().into()); }
            for key in ["mc", "mev"] { values.numbers.insert(format!("reserve_{key}"), fixture[key].as_f64().unwrap()); }
            let status = drying_reserve_case(&values).0;
            let expected = match fixture["expected"].as_str().unwrap() { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(status, expected, "{fixture}");
        }
    }

    #[test]
    fn interpretation_cases_require_documented_evidence_and_strict_temperature_margin() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/💧reserve/🔣️.json")).unwrap();
        for fixture in fixtures["cases"].as_array().unwrap() {
            let mut values = CaseValues::default();
            for key in ["method", "element", "basis", "justification"] {
                values.texts.insert(format!("reserve_{key}"), fixture[key].as_str().unwrap().into());
            }
            for key in ["coldest", "dew"] {
                if let Some(value) = fixture[key].as_f64() {
                    values.numbers.insert(format!("reserve_{key}"), value);
                }
            }
            let (status, _) = drying_reserve_case(&values);
            assert_eq!(status == CheckStatus::Info, fixture["exempt"].as_bool().unwrap(), "{fixture}");
        }
    }
}
