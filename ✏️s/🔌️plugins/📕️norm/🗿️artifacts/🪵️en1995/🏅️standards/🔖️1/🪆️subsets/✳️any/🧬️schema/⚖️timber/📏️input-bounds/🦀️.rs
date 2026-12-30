//! 📏️ Input bounds of the EN 1995 rows: a number the snapshot schema forbids (`minimum`, `exclusiveMinimum`, `maximum`) can still reach the checks, because the Rust readers and mutations accept every finite number, and could make a demand vanish or a resistance grow. Each such number is a failed check that names its field by the label. See [`super`].

use super::*;
use super::input_gaps::Owner;
use semio_s_artifact_norm_en1995_model::PanelLayer;
use semio_s_plugin_norm_compliance::CheckStatus;

/// 📏️ One bounded field of a document row: its schema name, its label, how it is read and its range.
struct Bound<T> {
    field: &'static str,
    name: (&'static str, &'static str),
    read: fn(&T) -> f64,
    positive: bool,
    maximum: Option<f64>,
}

const fn from_zero<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64) -> Bound<T> {
    Bound { field, name, read, positive: false, maximum: None }
}

const fn above_zero<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64) -> Bound<T> {
    Bound { field, name, read, positive: true, maximum: None }
}

const fn share<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64) -> Bound<T> {
    up_to(field, name, read, 1.0)
}

const fn up_to<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64, maximum: f64) -> Bound<T> {
    Bound { field, name, read, positive: false, maximum: Some(maximum) }
}

impl<T> Bound<T> {
    fn holds(&self, value: f64) -> bool {
        value.is_finite() && value >= 0.0 && !(self.positive && value == 0.0) && self.maximum.is_none_or(|maximum| value <= maximum)
    }

    fn rule(&self) -> (String, String) {
        match (self.maximum, self.positive) {
            (Some(maximum), _) => (format!("must be between 0 and {maximum}"), format!("muss zwischen 0 und {} liegen", decimal_comma(maximum))),
            (None, true) => ("must be greater than 0".into(), "muss größer als 0 sein".into()),
            (None, false) => ("must be 0 or greater".into(), "muss mindestens 0 sein".into()),
        }
    }

    fn declared(&self, definition: &'static str) -> DeclaredBound {
        DeclaredBound { definition, field: self.field, name: self.name, positive: self.positive, maximum: self.maximum }
    }
}

/// 🔢️ The largest count of one row our model covers; the standard names no such limit.
pub const MODEL_COUNT_MAX: u32 = 10_000;

/// 🔢️ One counted field of a document row: its schema name, its label and how it is read.
struct Count<T> {
    field: &'static str,
    name: (&'static str, &'static str),
    read: fn(&T) -> u32,
}

const CONNECTION_COUNTS: &[Count<TimberConnection>] = &[
    Count { field: "number", name: ("Number of fasteners", "Anzahl der Verbindungsmittel"), read: |r| r.number },
    Count { field: "rows", name: ("Number of fastener rows", "Anzahl der Verbindungsmittelreihen"), read: |r| r.rows },
    Count { field: "shearPlanes", name: ("Number of shear planes", "Anzahl der Scherfugen"), read: |r| r.shear_planes },
];
const TAPER_COUNTS: &[Count<Taper>] = &[Count { field: "rods", name: ("Number of rods", "Anzahl der Stäbe"), read: |r| r.rods }];
const CUTOUT_COUNTS: &[Count<Cutout>] = &[Count { field: "rods", name: ("Number of rods", "Anzahl der Stäbe"), read: |r| r.rods }];
const FASTENER_COUNTS: &[Count<Fastener>] = &[
    Count { field: "columns", name: ("Fasteners in a row along the grain", "Verbindungsmittel je Reihe in Faserrichtung"), read: |r| r.columns },
    Count { field: "lines", name: ("Rows across the grain", "Reihen quer zur Faser"), read: |r| r.lines },
];
const DIAPHRAGM_COUNTS: &[Count<Diaphragm>] = &[Count { field: "panels", name: ("Sheathing panels n", "Anzahl der Beplankungsplatten n"), read: |r| r.panels }];
const TRUSS_COUNTS: &[Count<Truss>] = &[Count { field: "bays", name: ("Bays n", "Anzahl der Felder n"), read: |r| r.bays }];
const BRACING_COUNTS: &[Count<Bracing>] = &[Count { field: "stabilisedCount", name: ("Number of stabilised members", "Anzahl der ausgesteiften Bauteile"), read: |r| r.stabilised_count }];

/// 🚧️ The open rows of the counts of one row above [`MODEL_COUNT_MAX`].
fn beyond_model<T>(owner: &Owner, counts: &[Count<T>], row: &T) -> Vec<CheckResult> {
    counts
        .iter()
        .map(|count| (count, (count.read)(row)))
        .filter(|(_, value)| *value > MODEL_COUNT_MAX)
        .map(|(count, value)| {
            let Count { field, name, .. } = count;
            owner.unverified(
                &format!("counts.{}.{field}", owner.collection),
                ("EN 1995-1-1", "1"),
                field,
                ("Count outside the range of our model", "Anzahl außerhalb des Bereichs unseres Modells"),
                (&format!("{} of “{}”: {value} is outside the range of our model, which ends at {MODEL_COUNT_MAX}; the standard names no such limit.", name.0, owner.id), &format!("{} von „{}“: {value} liegt außerhalb des Bereichs unseres Modells, der bei {MODEL_COUNT_MAX} endet; die Norm nennt keine solche Grenze.", name.1, owner.id)),
                ("Enter the count that is built, or divide the component.", "Die ausgeführte Anzahl eingeben oder das Bauteil aufteilen."),
            )
        })
        .collect()
}

/// 📐️ A bound as the checks enforce it, for the comparison with the schema.
#[derive(Clone, Debug, PartialEq)]
pub struct DeclaredBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub name: (&'static str, &'static str),
    pub positive: bool,
    pub maximum: Option<f64>,
}

const MEMBER: &[Bound<TimberMember>] = &[
    above_zero("bM", ("Width b", "Breite b"), |r| r.b_m),
    above_zero("hM", ("Depth h", "Höhe h"), |r| r.h_m),
    from_zero("spanM", ("Span l", "Stützweite l"), |r| r.span_m),
    from_zero("supportLengthM", ("Support length", "Auflagerlänge"), |r| r.support_length_m),
    from_zero("bearingLengthM", ("Bearing length l", "Aufstandslänge l"), |r| r.bearing_length_m),
    from_zero("bucklingLengthYM", ("Buckling length l_ef,y", "Knicklänge l_ef,y"), |r| r.buckling_length_y_m),
    from_zero("bucklingLengthZM", ("Buckling length l_ef,z", "Knicklänge l_ef,z"), |r| r.buckling_length_z_m),
    from_zero("lateralRestraintSpacingM", ("Spacing of lateral restraints l_ef", "Abstand der seitlichen Halterungen l_ef"), |r| r.lateral_restraint_spacing_m),
    from_zero("notchDepthM", ("Notch depth h − h_ef", "Ausklinkungstiefe h − h_ef"), |r| r.notch_depth_m),
    from_zero("notchDistanceM", ("Notch distance x", "Abstand der Ausklinkung x"), |r| r.notch_distance_m),
    from_zero("massKgPerM", ("Linear mass m", "Masse je Länge m"), |r| r.mass_kg_per_m),
    from_zero("massKgPerM2", ("Area mass m", "Flächenbezogene Masse m"), |r| r.mass_kg_per_m2),
    share("dampingXi", ("Modal damping ratio ξ", "Modales Dämpfungsmaß ξ"), |r| r.damping_xi),
    from_zero("fireDurationS", ("Fire exposure time t", "Branddauer t"), |r| r.fire_duration_s),
    from_zero("bridgeNObs", ("Annual number of constant amplitude stress cycles N_obs", "Jährliche Anzahl der Spannungswechsel N_obs"), |r| r.bridge_n_obs),
    from_zero("bridgeTLYears", ("Design working life t_L", "Nutzungsdauer t_L"), |r| r.bridge_t_l_years),
    from_zero("bridgeBeta", ("Fatigue coefficient β", "Ermüdungsbeiwert β"), |r| r.bridge_beta),
    from_zero("bridgeA", ("Fatigue parameter a", "Ermüdungsparameter a"), |r| r.bridge_a),
    from_zero("bridgeB", ("Fatigue parameter b", "Ermüdungsparameter b"), |r| r.bridge_b),
    from_zero("bridgeCrowdPerM2", ("Pedestrian density", "Personendichte"), |r| r.bridge_crowd_per_m2),
    from_zero("bridgeDeckWidthM", ("Deck width carried by the girder", "Belagbreite, die der Träger trägt"), |r| r.bridge_deck_width_m),
];

const CONNECTION: &[Bound<TimberConnection>] = &[
    above_zero("diameterM", ("Fastener diameter d", "Durchmesser des Verbindungsmittels d"), |r| r.diameter_m),
    from_zero("spacingM", ("Fastener spacing a₁", "Abstand der Verbindungsmittel a₁"), |r| r.spacing_m),
    from_zero("edgeDistanceM", ("Edge distance a₄", "Randabstand a₄"), |r| r.edge_distance_m),
    from_zero("endDistanceM", ("End distance a₃", "Hirnholzabstand a₃"), |r| r.end_distance_m),
    from_zero("t1M", ("Side member thickness t₁", "Dicke des Seitenholzes t₁"), |r| r.t1_m),
    from_zero("t2M", ("Central member thickness t₂", "Dicke des Mittelholzes t₂"), |r| r.t2_m),
    from_zero("steelPlateThicknessM", ("Steel plate thickness", "Stahlblechdicke"), |r| r.steel_plate_thickness_m),
    above_zero("fUK", ("Fastener tensile strength f_u,k", "Zugfestigkeit des Verbindungsmittels f_u,k"), |r| r.f_u_k),
    up_to("loadAngleRad", ("Load to grain angle α", "Winkel α zwischen Kraft und Faser"), |r| r.load_angle_rad, std::f64::consts::FRAC_PI_2),
];

const TAPER: &[Bound<Taper>] = &[
    from_zero("taperAngleRad", ("Taper angle α", "Neigungswinkel α"), |r| r.taper_angle_rad),
    from_zero("apexDepthM", ("Depth at the apex h_ap", "Höhe im First h_ap"), |r| r.apex_depth_m),
    from_zero("innerRadiusM", ("Inner radius r_in", "Innenradius r_in"), |r| r.inner_radius_m),
    from_zero("lamellaThicknessM", ("Lamella thickness t_lam", "Lamellendicke t_lam"), |r| r.lamella_thickness_m),
    from_zero("apexAngleRad", ("Roof pitch at the apex α_ap", "Dachneigung im First α_ap"), |r| r.apex_angle_rad),
    from_zero("rodResistanceN", ("Axial rod resistance R_ax,k", "Axialer Stabwiderstand R_ax,k"), |r| r.rod_resistance_n),
];

const CUTOUT: &[Bound<Cutout>] = &[
    from_zero("distanceM", ("Distance x from the support", "Abstand x vom Auflager"), |r| r.distance_m),
    from_zero("lengthM", ("Notch length or hole diameter", "Ausklinkungslänge oder Lochdurchmesser"), |r| r.length_m),
    from_zero("depthM", ("Notch depth", "Ausklinkungstiefe"), |r| r.depth_m),
    from_zero("centreHeightM", ("Hole centre above the bottom", "Lochmitte über der Unterkante"), |r| r.centre_height_m),
    from_zero("slope", ("Notch slope i", "Neigung i der Ausklinkung"), |r| r.slope),
    from_zero("rodResistanceN", ("Axial rod resistance R_ax,k", "Axialer Stabwiderstand R_ax,k"), |r| r.rod_resistance_n),
];

const FASTENER: &[Bound<Fastener>] = &[
    from_zero("spacingParallelM", ("Spacing a₁ along the grain", "Abstand a₁ in Faserrichtung"), |r| r.spacing_parallel_m),
    from_zero("spacingPerpendicularM", ("Spacing a₂ across the grain", "Abstand a₂ quer zur Faser"), |r| r.spacing_perpendicular_m),
    from_zero("endDistanceM", ("End distance a₃", "Hirnholzabstand a₃"), |r| r.end_distance_m),
    from_zero("edgeDistanceM", ("Edge distance a₄", "Randabstand a₄"), |r| r.edge_distance_m),
];

const LAYER: &[Bound<PanelLayer>] = &[
    from_zero("thicknessM", ("Layer thickness t", "Lagendicke t"), |r| r.thickness_m),
];

const PANEL: &[Bound<Panel>] = &[
    from_zero("spanM", ("Span", "Spannweite"), |r| r.span_m),
    from_zero("widthM", ("Width", "Breite"), |r| r.width_m),
    from_zero("loadPa", ("Design area load q_d", "Bemessungsflächenlast q_d"), |r| r.load_pa),
    from_zero("fireDurationS", ("Fire resistance time", "Feuerwiderstandsdauer"), |r| r.fire_duration_s),
];

const FLOOR: &[Bound<Floor>] = &[
    from_zero("spanM", ("Span of the joists", "Spannweite der Balken"), |r| r.span_m),
    from_zero("widthM", ("Floor width", "Deckenbreite"), |r| r.width_m),
    from_zero("joistSpacingM", ("Joist spacing", "Balkenabstand"), |r| r.joist_spacing_m),
    from_zero("eiLNM2PerM", ("Flexural stiffness along the joists (EI)ₗ", "Biegesteifigkeit längs (EI)ₗ"), |r| r.ei_l_n_m2_per_m),
    from_zero("eiBNM2PerM", ("Flexural stiffness across (EI)_b", "Biegesteifigkeit quer (EI)_b"), |r| r.ei_b_n_m2_per_m),
    from_zero("massKgPerM2", ("Mass per area m", "Flächenmasse m"), |r| r.mass_kg_per_m2),
    share("dampingRatio", ("Modal damping ratio ζ", "Dämpfungsgrad ζ"), |r| r.damping_ratio),
    from_zero("permanentLoadPa", ("Permanent load g_k", "Ständige Last g_k"), |r| r.permanent_load_pa),
    from_zero("imposedLoadPa", ("Imposed load q_k", "Nutzlast q_k"), |r| r.imposed_load_pa),
    share("psi2", ("Quasi-permanent factor ψ₂", "Quasi-ständiger Beiwert ψ₂"), |r| r.psi_2),
];

const DIAPHRAGM: &[Bound<Diaphragm>] = &[
    from_zero("panelWidthM", ("Sheathing panel width b_i", "Plattenbreite b_i"), |r| r.panel_width_m),
    from_zero("wallHeightM", ("Wall height h", "Wandhöhe h"), |r| r.wall_height_m),
    from_zero("fastenerSpacingM", ("Fastener spacing s along the panel edges", "Verbindungsmittelabstand s am Plattenrand"), |r| r.fastener_spacing_m),
    from_zero("fastenerCapacityN", ("Fastener capacity F_f,Rd", "Tragfähigkeit des Verbindungsmittels F_f,Rd"), |r| r.fastener_capacity_n),
    from_zero("shearEdN", ("Horizontal load on the wall F_v,Ed", "Horizontallast auf die Wand F_v,Ed"), |r| r.shear_ed_n),
    from_zero("holdDownN", ("Hold-down resistance R_hold-down", "Widerstand des Zugankers R_Zuganker"), |r| r.hold_down_n),
    from_zero("diaphragmForceN", ("Diaphragm force F_d", "Scheibenkraft F_d"), |r| r.diaphragm_force_n),
    from_zero("diaphragmLengthM", ("Diaphragm length l", "Scheibenlänge l"), |r| r.diaphragm_length_m),
    from_zero("shearResistanceNPerM", ("Shear flow resistance q_v,Rd", "Schubflusswiderstand q_v,Rd"), |r| r.shear_resistance_n_per_m),
];

const TRUSS: &[Bound<Truss>] = &[
    from_zero("spanM", ("Span", "Spannweite"), |r| r.span_m),
    from_zero("heightM", ("Height between the chord axes", "Höhe zwischen den Gurtachsen"), |r| r.height_m),
    from_zero("chordWidthM", ("Chord width", "Gurtbreite"), |r| r.chord_width_m),
    from_zero("chordDepthM", ("Chord depth", "Gurthöhe"), |r| r.chord_depth_m),
    from_zero("webWidthM", ("Web member width", "Füllstabbreite"), |r| r.web_width_m),
    from_zero("webDepthM", ("Web member depth", "Füllstabhöhe"), |r| r.web_depth_m),
    from_zero("chordForceN", ("Chord compression N_d", "Gurtdruckkraft N_d"), |r| r.chord_force_n),
    from_zero("restraintLengthM", ("Restraint length l", "Haltelänge l"), |r| r.restraint_length_m),
    from_zero("bracingCapacityNPerM", ("Bracing system capacity q_Rd", "Tragfähigkeit des Aussteifungssystems q_Rd"), |r| r.bracing_capacity_n_per_m),
];

const BRACING: &[Bound<Bracing>] = &[
    from_zero("spacingM", ("Spacing of the stabilised members", "Abstand der ausgesteiften Bauteile"), |r| r.spacing_m),
    from_zero("lengthM", ("Bracing length l", "Länge der Aussteifung l"), |r| r.length_m),
    from_zero("braceWidthM", ("Bracing member width", "Breite des Aussteifungsstabs"), |r| r.brace_width_m),
    from_zero("braceDepthM", ("Bracing member depth", "Höhe des Aussteifungsstabs"), |r| r.brace_depth_m),
    from_zero("compressionForceN", ("Compression force N_d", "Druckkraft N_d"), |r| r.compression_force_n),
    from_zero("resistanceN", ("Bracing resistance F_Rd", "Aussteifungswiderstand F_Rd"), |r| r.resistance_n),
    from_zero("stiffnessNPerM", ("Bracing stiffness k_br", "Steifigkeit der Aussteifung k_br"), |r| r.stiffness_n_per_m),
];

const DECK: &[Bound<Deck>] = &[
    from_zero("spanM", ("Span", "Spannweite"), |r| r.span_m),
    from_zero("deckWidthM", ("Deck width", "Deckbreite"), |r| r.deck_width_m),
    from_zero("deckDepthM", ("Deck depth h", "Deckhöhe h"), |r| r.deck_depth_m),
    from_zero("laminationWidthM", ("Lamination width", "Lamellenbreite"), |r| r.lamination_width_m),
    from_zero("barSpacingM", ("Prestress bar spacing s", "Abstand s der Spannstäbe"), |r| r.bar_spacing_m),
    from_zero("barDiameterM", ("Prestress bar diameter", "Durchmesser der Spannstäbe"), |r| r.bar_diameter_m),
    from_zero("plateSideM", ("Anchor plate side", "Seitenlänge der Ankerplatte"), |r| r.plate_side_m),
    from_zero("initialPrestressPa", ("Initial prestress σ_p,0", "Anfangsvorspannung σ_p,0"), |r| r.initial_prestress_pa),
    share("lossRelaxation", ("Prestress loss by bar relaxation", "Vorspannverlust durch Relaxation"), |r| r.loss_relaxation),
    share("lossCreep", ("Prestress loss by timber creep", "Vorspannverlust durch Kriechen"), |r| r.loss_creep),
    share("lossMoisture", ("Prestress loss by moisture content change", "Vorspannverlust durch Holzfeuchteänderung"), |r| r.loss_moisture),
    from_zero("barResistancePa", ("Design bar resistance f_bar,d", "Bemessungswiderstand des Stabes f_bar,d"), |r| r.bar_resistance_pa),
    from_zero("shearStressPa", ("Design shear stress to transfer τ_h", "Zu übertragende Bemessungsschubspannung τ_h"), |r| r.shear_stress_pa),
    from_zero("compressionPerpendicularPa", ("Design compression strength across the grain f_c,90,d", "Bemessungsdruckfestigkeit quer zur Faser f_c,90,d"), |r| r.compression_perpendicular_pa),
    from_zero("wheelLoadN", ("Design wheel load Q_d", "Bemessungsradlast Q_d"), |r| r.wheel_load_n),
    from_zero("wheelContactM", ("Wheel contact width a", "Aufstandsbreite a des Rades"), |r| r.wheel_contact_m),
];

/// 📇️ Every bound the checks enforce, by schema definition.
pub fn declared_bounds() -> Vec<DeclaredBound> {
    fn of<T>(definition: &'static str, bounds: &[Bound<T>]) -> Vec<DeclaredBound> {
        bounds.iter().map(|bound| bound.declared(definition)).collect()
    }
    [
        of("TimberMember", MEMBER),
        of("TimberConnection", CONNECTION),
        of("Taper", TAPER),
        of("Cutout", CUTOUT),
        of("Fastener", FASTENER),
        of("PanelLayer", LAYER),
        of("Panel", PANEL),
        of("Floor", FLOOR),
        of("Diaphragm", DIAPHRAGM),
        of("Truss", TRUSS),
        of("Bracing", BRACING),
        of("Deck", DECK),
    ]
    .concat()
}

/// 🚫️ The failed checks of the numbers of one row outside their bounds; `at` is the path from the owner to a nested row and `id` the id of the row itself.
fn violations<T>(owner: &Owner, at: &str, id: &str, key: &str, bounds: &[Bound<T>], row: &T) -> Vec<CheckResult> {
    bounds
        .iter()
        .map(|bound| (bound, (bound.read)(row)))
        .filter(|(bound, value)| !bound.holds(*value))
        .map(|(bound, value)| {
            let (field, name, rule) = (bound.field, bound.name, bound.rule());
            let leaf = format!("{at}{field}");
            owner
                .check(format!("en1995.input.{key}.{field}.{}", owner.id), ("EN 1995-1-1", "1"), &leaf, loc(&format!("Input out of range: {}", name.0), &format!("Eingabe außerhalb des zulässigen Bereichs: {}", name.1)))
                .explanation(loc(&format!("{} of “{id}” {}, but {value} is entered; the checks that read it are not valid.", name.0, rule.0), &format!("{} von „{id}“ {}, eingegeben ist aber {}; die Nachweise, die den Wert lesen, sind nicht gültig.", name.1, rule.1, decimal_comma(value))))
                .status(CheckStatus::Fail)
                .remedy(Remedy::advisory(owner.subject(&leaf), loc(&format!("Correct the input. {} {}.", name.0, rule.0), &format!("Eingabe korrigieren. {} {}.", name.1, rule.1))))
                .build()
        })
        .collect()
}

pub fn member_violations(annex: AnnexChoice, m: &TimberMember) -> Vec<CheckResult> {
    row_violations(annex, "members", &m.id, (&m.label_en, &m.label_de), MEMBER, &[], m)
}

pub fn connection_violations(annex: AnnexChoice, c: &TimberConnection) -> Vec<CheckResult> {
    row_violations(annex, "connections", &c.id, (&c.label_en, &c.label_de), CONNECTION, CONNECTION_COUNTS, c)
}

fn row_violations<T>(annex: AnnexChoice, collection: &'static str, id: &str, label: (&str, &str), bounds: &[Bound<T>], counts: &[Count<T>], row: &T) -> Vec<CheckResult> {
    let owner = Owner { annex, collection, id, label };
    let mut out = violations(&owner, "", id, collection, bounds, row);
    out.extend(beyond_model(&owner, counts, row));
    out
}

/// 🧱️ The numbers of one typed entity outside their bounds, with the layers of a panel.
pub fn entity_violations(document: &En1995Snapshot, collection: &str, index: usize) -> Vec<CheckResult> {
    let annex = document.annex;
    match collection {
        "tapers" => document.tapers.get(index).map(|row| row_violations(annex, "tapers", &row.id, (&format!("Tapered member {}", row.id), &format!("Verjüngtes Bauteil {}", row.id)), TAPER, TAPER_COUNTS, row)),
        "cutouts" => document.cutouts.get(index).map(|row| row_violations(annex, "cutouts", &row.id, (&format!("Cut-out {}", row.id), &format!("Ausschnitt {}", row.id)), CUTOUT, CUTOUT_COUNTS, row)),
        "fasteners" => document.fasteners.get(index).map(|row| row_violations(annex, "fasteners", &row.id, (&format!("Fastener pattern {}", row.id), &format!("Verbindungsmittelbild {}", row.id)), FASTENER, FASTENER_COUNTS, row)),
        "panels" => document.panels.get(index).map(|row| {
            let label = (format!("CLT panel {}", row.id), format!("BSP-Platte {}", row.id));
            let owner = Owner { annex, collection: "panels", id: &row.id, label: (&label.0, &label.1) };
            let mut out = violations(&owner, "", &row.id, "panels", PANEL, row);
            out.extend(row.layers.iter().flat_map(|layer| violations(&owner, &format!("layers[id={}].", layer.id), &layer.id, &format!("layers.{}", layer.id), LAYER, layer)));
            out
        }),
        "floors" => document.floors.get(index).map(|row| row_violations(annex, "floors", &row.id, (&format!("Timber floor {}", row.id), &format!("Holzdecke {}", row.id)), FLOOR, &[], row)),
        "diaphragms" => document.diaphragms.get(index).map(|row| row_violations(annex, "diaphragms", &row.id, (&format!("Diaphragm {}", row.id), &format!("Scheibe {}", row.id)), DIAPHRAGM, DIAPHRAGM_COUNTS, row)),
        "trusses" => document.trusses.get(index).map(|row| row_violations(annex, "trusses", &row.id, (&format!("Truss {}", row.id), &format!("Fachwerkträger {}", row.id)), TRUSS, TRUSS_COUNTS, row)),
        "bracings" => document.bracings.get(index).map(|row| row_violations(annex, "bracings", &row.id, (&format!("Bracing {}", row.id), &format!("Aussteifung {}", row.id)), BRACING, BRACING_COUNTS, row)),
        "decks" => document.decks.get(index).map(|row| row_violations(annex, "decks", &row.id, (&format!("Stress-laminated deck {}", row.id), &format!("Vorgespanntes Brettstapeldeck {}", row.id)), DECK, &[], row)),
        _ => None,
    }
    .unwrap_or_default()
}

/// 🧵️ The checks of a row with the violations that no check of the same id names already.
pub fn with_violations(mut checks: Vec<CheckResult>, mut violations: Vec<CheckResult>) -> Vec<CheckResult> {
    violations.retain(|violation| !checks.iter().any(|check| check.id == violation.id));
    checks.extend(violations);
    checks
}
