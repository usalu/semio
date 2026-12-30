//! 🧾️ Input bounds of EN 1991: a number the snapshot schema forbids (`minimum`, `exclusiveMinimum`) can still reach the checks, because the Rust readers and the mutations accept every finite number, and could make a demand vanish. Every such number fails here under its field name; this list reports it, and [`super::invalid`] stays silent about the same field, so no check id appears twice.

use super::push_invalid;
use super::model::{AccidentalExplosion, AccidentalImpact, BridgeLane, BulkSolid, ConstructionLoad, ConstructionStage, CraneHoist, DerailmentCase, DustExplosion, DynamicElement, En1991Snapshot, ExecutionImperfection, FallingLoad, FatigueModel, FloorArea, Footbridge, HelicopterLanding, ImpactAction, InternalExplosion, LoadDispersal, LocalFire, RailDerailment, RailDynamic, RailLoadGroup, RoofArea, RoofSurface, RotatingMachine, SelfWeightElement, SnowGuard, SupportCollision, ThermalSection, TieRun, WindBridge, WindFace};
use semio_s_plugin_norm_compliance::{CheckReport, ClauseId};

/// 📏️ One bounded number: its schema name, its label in both languages, how it is read and whether zero is allowed.
struct Bound<T> {
    field: &'static str,
    name: (&'static str, &'static str),
    read: fn(&T) -> f64,
    positive: bool,
}

const fn from_zero<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64) -> Bound<T> {
    Bound { field, name, read, positive: false }
}

const fn above_zero<T>(field: &'static str, name: (&'static str, &'static str), read: fn(&T) -> f64) -> Bound<T> {
    Bound { field, name, read, positive: true }
}

/// 📐️ A bound as the checks enforce it, for the comparison with the schema.
#[derive(Clone, Debug, PartialEq)]
pub struct DeclaredBound {
    pub definition: &'static str,
    pub collection: &'static str,
    pub field: &'static str,
    pub name: (&'static str, &'static str),
    pub positive: bool,
}

const DOCUMENT: &[Bound<En1991Snapshot>] = &[
    above_zero("enSk", ("Characteristic ground snow load s_k (EN)", "Charakteristischer Wert der Schneelast auf dem Boden s_k (EN)"), |r| r.en_sk),
    above_zero("enVb", ("Basic wind velocity v_b (EN)", "Basiswindgeschwindigkeit v_b (EN)"), |r| r.en_vb),
    from_zero("mixedTerrainDistance", ("Distance to the terrain category change", "Abstand zum Geländekategoriewechsel"), |r| r.mixed_terrain_distance),
    from_zero("orographyFactor", ("Orography factor c_o", "Topografiebeiwert c_o"), |r| r.orography_factor),
    above_zero("airDensity", ("Air density ρ", "Luftdichte ρ"), |r| r.air_density),
    above_zero("height", ("Building height h", "Gebäudehöhe h"), |r| r.height),
    above_zero("width", ("Building width b", "Gebäudebreite b"), |r| r.width),
    above_zero("depth", ("Building depth d", "Gebäudetiefe d"), |r| r.depth),
    from_zero("assumedDeltaT", ("Assumed uniform temperature component ΔT_u", "Angesetzter konstanter Temperaturanteil ΔT_u"), |r| r.assumed_delta_t),
    from_zero("deltaTM", ("Linear temperature difference ΔT_M (0 = none)", "Linear veränderlicher Temperaturanteil ΔT_M (0 = keiner)"), |r| r.delta_t_m),
    above_zero("fireDuration", ("Fire duration t", "Branddauer t"), |r| r.fire_duration),
    from_zero("assumedGasTemperature", ("Assumed gas temperature θ_g", "Angesetzte Heißgastemperatur θ_g"), |r| r.assumed_gas_temperature),
    from_zero("assumedHNet", ("Assumed net heat flux ḣ_net", "Angesetzter Nettowärmestrom ḣ_net"), |r| r.assumed_h_net),
    above_zero("fireCompartmentArea", ("Fire compartment floor area A_f", "Grundfläche des Brandabschnitts A_f"), |r| r.fire_compartment_area),
    above_zero("fireCompartmentHeight", ("Fire compartment height H", "Höhe des Brandabschnitts H"), |r| r.fire_compartment_height),
    from_zero("fireEnclosingArea", ("Enclosing area A_t of the fire compartment (0 = not entered)", "Hüllfläche A_t des Brandabschnitts (0 = nicht eingegeben)"), |r| r.fire_enclosing_area),
    from_zero("fireOpeningFactor", ("Opening factor O", "Öffnungsfaktor O"), |r| r.fire_opening_factor),
    above_zero("fireThermalInertia", ("Thermal absorptivity b", "Wärmeeindringzahl b"), |r| r.fire_thermal_inertia),
    from_zero("fireLoadDensityQf", ("Characteristic fire load density q_f,k", "Charakteristische Brandlastdichte q_f,k"), |r| r.fire_load_density_qf),
    from_zero("assumedQfD", ("Assumed design fire load density q_f,d", "Angesetzter Bemessungswert der Brandlastdichte q_f,d"), |r| r.assumed_qf_d),
    from_zero("assumedConstructionQk", ("Assumed construction load q_ca", "Angesetzte Nutzlast im Bauzustand q_ca"), |r| r.assumed_construction_qk),
    above_zero("bridgeSpan", ("Bridge span L", "Stützweite der Brücke L"), |r| r.bridge_span),
    above_zero("bridgeLaneWidth", ("Carriageway width w", "Fahrbahnbreite w"), |r| r.bridge_lane_width),
    from_zero("assumedBridgeTandem", ("Assumed tandem system axle load Q_ik", "Angesetzte Achslast der Doppelachse Q_ik"), |r| r.assumed_bridge_tandem),
    from_zero("assumedBridgeUdl", ("Assumed uniformly distributed load q_ik", "Angesetzte gleichmäßig verteilte Last q_ik"), |r| r.assumed_bridge_udl),
    from_zero("assumedBridgeLm2", ("Assumed single axle load of load model 2", "Angesetzte Einzelachslast des Lastmodells 2"), |r| r.assumed_bridge_lm2),
    from_zero("assumedBridgeFootway", ("Assumed footway load q_fk", "Angesetzte Gehweglast q_fk"), |r| r.assumed_bridge_footway),
    from_zero("assumedBridgeLm3", ("Assumed special vehicle axle load of load model 3", "Angesetzte Achslast des Sonderfahrzeugs (Lastmodell 3)"), |r| r.assumed_bridge_lm3),
    from_zero("assumedBridgeLm4", ("Assumed crowd load of load model 4", "Angesetzte Menschengedrängelast des Lastmodells 4"), |r| r.assumed_bridge_lm4),
    above_zero("hoistingSpeed", ("Steady hoisting speed v_h", "Stationäre Hubgeschwindigkeit v_h"), |r| r.hoisting_speed),
    from_zero("assumedCraneWheel", ("Assumed crane wheel load Q_r", "Angesetzte Kranradlast Q_r"), |r| r.assumed_crane_wheel),
    from_zero("assumedCraneHorizontal", ("Assumed horizontal crane force H_T", "Angesetzte horizontale Kranlast H_T"), |r| r.assumed_crane_horizontal),
    above_zero("siloBulkDensity", ("Bulk solid unit weight γ", "Wichte des Schüttguts γ"), |r| r.silo_bulk_density),
    above_zero("siloHeight", ("Silo height h_c", "Silohöhe h_c"), |r| r.silo_height),
    above_zero("siloHydraulicRadius", ("Hydraulic radius a/U", "Hydraulischer Radius A/U"), |r| r.silo_hydraulic_radius),
    above_zero("siloMu", ("Wall friction coefficient μ", "Wandreibungskoeffizient μ"), |r| r.silo_mu),
    above_zero("siloK", ("Lateral pressure ratio K", "Horizontallastverhältnis K"), |r| r.silo_k),
    from_zero("assumedSiloPressure", ("Assumed horizontal wall pressure p_h", "Angesetzter Horizontallastdruck p_h"), |r| r.assumed_silo_pressure),
    from_zero("assumedSiloPatch", ("Assumed patch pressure p_p", "Angesetzte Teilflächenlast p_p"), |r| r.assumed_silo_patch),
    from_zero("assumedSiloWallFriction", ("Assumed wall frictional traction p_w", "Angesetzte Wandreibungsspannung p_w"), |r| r.assumed_silo_wall_friction),
    above_zero("railAlpha", ("Rail classification factor α", "Klassifizierungsbeiwert α der Bahnlasten"), |r| r.rail_alpha),
    from_zero("assumedRailLm71", ("Assumed LM71 axle load", "Angesetzte LM71-Achslast"), |r| r.assumed_rail_lm71),
    from_zero("assumedRailLm71Udl", ("Assumed LM71 distributed load", "Angesetzte LM71-Streckenlast"), |r| r.assumed_rail_lm71_udl),
    from_zero("assumedRailSw0", ("Assumed SW/0 load", "Angesetzte SW/0-Last"), |r| r.assumed_rail_sw0),
    from_zero("assumedRailSw2", ("Assumed SW/2 load", "Angesetzte SW/2-Last"), |r| r.assumed_rail_sw2),
    above_zero("craneRunwayLength", ("Runway length", "Kranbahnlänge"), |r| r.crane_runway_length),
    above_zero("craneWheelBase", ("Crane wheel base", "Kranradstand"), |r| r.crane_wheel_base),
    above_zero("siloDiameter", ("Silo diameter", "Silodurchmesser"), |r| r.silo_diameter),
    from_zero("siloEccentricity", ("Filling eccentricity e_f (0 = none)", "Befüllungsausmitte e_f (0 = keine)"), |r| r.silo_eccentricity),
    from_zero("siloHopperAngleDeg", ("Hopper wall angle to horizontal", "Trichterneigung zur Horizontalen"), |r| r.silo_hopper_angle_deg),
    from_zero("bridgeCurveRadius", ("Horizontal deck radius (0 = straight deck)", "Horizontaler Deckradius (0 = gerades Deck)"), |r| r.bridge_curve_radius),
];

const FLOOR_AREA: &[Bound<FloorArea>] = &[
    above_zero("area", ("Loaded area A", "Belastete Fläche A"), |r| r.area),
    from_zero("assumedQk", ("Assumed imposed load q_k", "Angesetzte Nutzlast q_k"), |r| r.assumed_qk),
    from_zero("assumedQkConcentrated", ("Assumed concentrated load Q_k", "Angesetzte Einzellast Q_k"), |r| r.assumed_qk_concentrated),
    from_zero("assumedPartitions", ("Assumed partition allowance", "Angesetzter Trennwandzuschlag"), |r| r.assumed_partitions),
];

const SELF_WEIGHT_ELEMENT: &[Bound<SelfWeightElement>] = &[
    above_zero("thickness", ("Thickness", "Dicke"), |r| r.thickness),
    from_zero("assumedGk", ("Assumed self-weight g_k", "Angesetzte Eigenlast g_k"), |r| r.assumed_gk),
];

const ROOF_AREA: &[Bound<RoofArea>] = &[
    from_zero("pitchDeg", ("Roof pitch α", "Dachneigung α"), |r| r.pitch_deg),
    above_zero("cE", ("Exposure coefficient C_e", "Umgebungskoeffizient C_e"), |r| r.c_e),
    above_zero("cT", ("Thermal coefficient C_t", "Temperaturkoeffizient C_t"), |r| r.c_t),
    from_zero("parapetHeight", ("Parapet height", "Attikahöhe"), |r| r.parapet_height),
    from_zero("driftObstructionHeight", ("Height of the drift obstruction (0 = none)", "Höhe des Verwehungshindernisses (0 = kein Hindernis)"), |r| r.drift_obstruction_height),
    from_zero("assumedSk", ("Assumed roof snow load s", "Angesetzte Schneelast auf dem Dach s"), |r| r.assumed_sk),
];

const WIND_FACE: &[Bound<WindFace>] = &[
    from_zero("z", ("Reference height z", "Bezugshöhe z"), |r| r.z),
    above_zero("cS", ("Size factor c_s", "Größenbeiwert c_s"), |r| r.c_s),
    above_zero("cD", ("Dynamic factor c_d", "Dynamischer Beiwert c_d"), |r| r.c_d),
    from_zero("loadedArea", ("Loaded area", "Lasteinzugsfläche"), |r| r.loaded_area),
];

const ACCIDENTAL_IMPACT: &[Bound<AccidentalImpact>] = &[
    above_zero("vehicleMass", ("Vehicle mass m", "Fahrzeugmasse m"), |r| r.vehicle_mass),
    above_zero("vehicleSpeed", ("Vehicle speed v", "Fahrzeuggeschwindigkeit v"), |r| r.vehicle_speed),
    from_zero("assumedForce", ("Assumed impact force F_d", "Angesetzte Anprallkraft F_d"), |r| r.assumed_force),
];

const ACCIDENTAL_EXPLOSION: &[Bound<AccidentalExplosion>] = &[
    above_zero("explosionMass", ("Explosive charge mass", "Masse der Sprengladung"), |r| r.explosion_mass),
    above_zero("standoff", ("Stand-off distance", "Abstand zur Explosionsquelle"), |r| r.standoff),
    from_zero("assumedPressure", ("Assumed peak overpressure", "Angesetzter Spitzenüberdruck"), |r| r.assumed_pressure),
];

const BRIDGE_LANE: &[Bound<BridgeLane>] = &[
    above_zero("width", ("Lane width w_l", "Fahrstreifenbreite w_l"), |r| r.width),
];

const CONSTRUCTION_STAGE: &[Bound<ConstructionStage>] = &[
    above_zero("durationDays", ("Stage duration", "Dauer des Bauzustands"), |r| r.duration_days),
    above_zero("returnYears", ("Return period of the climatic actions", "Wiederkehrperiode der klimatischen Einwirkungen"), |r| r.return_years),
    from_zero("assumedQk", ("Assumed construction load q_ca", "Angenommene Bauzustandslast q_ca"), |r| r.assumed_qk),
];

const ROOF_SURFACE: &[Bound<RoofSurface>] = &[
    from_zero("pitchDeg", ("Pitch", "Neigung"), |r| r.pitch_deg),
    above_zero("extent", ("Horizontal extent normal to the ridge", "Horizontale Ausdehnung quer zum First"), |r| r.extent),
];

const WIND_BRIDGE: &[Bound<WindBridge>] = &[
    above_zero("deckWidth", ("Deck width b", "Überbaubreite b"), |r| r.deck_width),
    above_zero("deckDepth", ("Deck depth d without parapets", "Überbauhöhe d ohne Geländer"), |r| r.deck_depth),
    from_zero("parapetHeight", ("Parapet height d1", "Geländerhöhe d1"), |r| r.parapet_height),
    above_zero("heightAboveGround", ("Deck height above ground z_e", "Überbauhöhe über Grund z_e"), |r| r.height_above_ground),
    above_zero("span", ("Loaded length L", "Belastete Länge L"), |r| r.span),
    from_zero("assumedForce", ("Assumed horizontal wind force F_W per metre", "Angenommene horizontale Windkraft F_W je Meter"), |r| r.assumed_force),
];

const DYNAMIC_ELEMENT: &[Bound<DynamicElement>] = &[
    above_zero("height", ("Height h", "Höhe h"), |r| r.height),
    above_zero("width", ("Width or diameter b", "Breite oder Durchmesser b"), |r| r.width),
    from_zero("firstFrequency", ("First natural frequency n1 (0 = 46/h)", "Erste Eigenfrequenz n1 (0 = 46/h)"), |r| r.first_frequency),
    above_zero("logDecrement", ("Logarithmic decrement of structural damping δ_s", "Logarithmisches Dämpfungsdekrement δ_s"), |r| r.log_decrement),
    above_zero("massPerLength", ("Equivalent mass per length m_e", "Äquivalente Masse je Länge m_e"), |r| r.mass_per_length),
    above_zero("strouhal", ("Strouhal number St", "Strouhal-Zahl St"), |r| r.strouhal),
    from_zero("assumedCscd", ("Assumed structural factor c_s c_d", "Angenommener Strukturbeiwert c_s c_d"), |r| r.assumed_cscd),
];

const IMPACT_ACTION: &[Bound<ImpactAction>] = &[
    above_zero("mass", ("Mass m", "Masse m"), |r| r.mass),
    from_zero("speed", ("Impact speed v", "Anprallgeschwindigkeit v"), |r| r.speed),
    from_zero("stiffness", ("Equivalent stiffness k (0 = registry value)", "Ersatzsteifigkeit k (0 = Registerwert)"), |r| r.stiffness),
    from_zero("height", ("Height of the impact", "Anprallhöhe"), |r| r.height),
    from_zero("assumedForce", ("Assumed equivalent static force", "Angenommene statische Ersatzkraft"), |r| r.assumed_force),
];

const INTERNAL_EXPLOSION: &[Bound<InternalExplosion>] = &[
    above_zero("volume", ("Enclosure volume V", "Raumvolumen V"), |r| r.volume),
    above_zero("ventArea", ("Vent area A_v", "Entlastungsfläche A_v"), |r| r.vent_area),
    from_zero("ventPressure", ("Static failure pressure of the vent p_v", "Statischer Ansprechdruck der Entlastung p_v"), |r| r.vent_pressure),
    from_zero("assumedPressure", ("Assumed design pressure p_d", "Angenommener Bemessungsdruck p_d"), |r| r.assumed_pressure),
];

const THERMAL_SECTION: &[Bound<ThermalSection>] = &[
    above_zero("length", ("Expansion length L", "Dehnlänge L"), |r| r.length),
    above_zero("depth", ("Section depth h", "Querschnittshöhe h"), |r| r.depth),
    above_zero("alphaMicro", ("Thermal expansion coefficient alpha_T [1e-6/K]", "Wärmeausdehnungskoeffizient alpha_T [1e-6/K]"), |r| r.alpha_micro),
    from_zero("assumedRange", ("Assumed movement range of the bearings and joints", "Angenommener Bewegungsbereich der Lager und Fugen"), |r| r.assumed_range),
];

const HELICOPTER_LANDING: &[Bound<HelicopterLanding>] = &[
    above_zero("mass", ("Take-off mass m", "Startmasse m"), |r| r.mass),
    from_zero("height", ("Height of the pad above ground", "Höhe des Landeplatzes über Gelände"), |r| r.height),
    from_zero("assumedForce", ("Assumed equivalent static force", "Angenommene statische Ersatzkraft"), |r| r.assumed_force),
];

const TIE_RUN: &[Bound<TieRun>] = &[
    above_zero("spacing", ("Tie spacing s", "Zuggliedabstand s"), |r| r.spacing),
    above_zero("span", ("Tie span L", "Zuggliedlänge L"), |r| r.span),
    from_zero("deadLoad", ("Permanent floor load g_k", "Ständige Geschosslast g_k"), |r| r.dead_load),
    from_zero("imposedLoad", ("Variable floor load q_k", "Veränderliche Geschosslast q_k"), |r| r.imposed_load),
    from_zero("psi", ("Combination factor psi (psi_1 or psi_2)", "Kombinationsbeiwert psi (psi_1 oder psi_2)"), |r| r.psi),
    from_zero("providedForce", ("Provided tie force T_prov", "Vorhandene Zugkraft T_prov"), |r| r.provided_force),
];

const CONSTRUCTION_LOAD: &[Bound<ConstructionLoad>] = &[
    above_zero("magnitude", ("Load Q_c,i as area load", "Last Q_c,i als Flächenlast"), |r| r.magnitude),
];

const FALLING_LOAD: &[Bound<FallingLoad>] = &[
    above_zero("mass", ("Falling mass m", "Fallende Masse m"), |r| r.mass),
    from_zero("dropHeight", ("Drop height h", "Fallhöhe h"), |r| r.drop_height),
    above_zero("stoppingDistance", ("Stopping distance s", "Bremsweg s"), |r| r.stopping_distance),
    from_zero("assumedForce", ("Assumed equivalent static force", "Angenommene statische Ersatzkraft"), |r| r.assumed_force),
];

const EXECUTION_IMPERFECTION: &[Bound<ExecutionImperfection>] = &[
    above_zero("height", ("Member height h", "Bauteilhöhe h"), |r| r.height),
    above_zero("tolerance", ("Tolerance Delta", "Toleranz Delta"), |r| r.tolerance),
    above_zero("verticalLoad", ("Vertical load N", "Vertikallast N"), |r| r.vertical_load),
    from_zero("assumedForce", ("Assumed equivalent horizontal force", "Angenommene horizontale Ersatzkraft"), |r| r.assumed_force),
];

const DERAILMENT_CASE: &[Bound<DerailmentCase>] = &[
    from_zero("distance", ("Distance d from the track axis", "Abstand d von der Gleisachse"), |r| r.distance),
    above_zero("designForceX", ("Design force F_dx along the track (entered)", "Bemessungskraft F_dx in Gleisrichtung (eingegeben)"), |r| r.design_force_x),
    from_zero("designForceY", ("Design force F_dy across the track (entered)", "Bemessungskraft F_dy quer zum Gleis (eingegeben)"), |r| r.design_force_y),
    from_zero("assumedForce", ("Assumed resistance in track direction", "Angenommener Widerstand in Gleisrichtung"), |r| r.assumed_force),
];

const CRANE_HOIST: &[Bound<CraneHoist>] = &[
    above_zero("ratedLoad", ("Rated hoist load Q_H", "Hublast Q_H"), |r| r.rated_load),
    from_zero("releaseFraction", ("Suddenly released payload fraction Δm/m", "Plötzlich abgeworfener Lastanteil Δm/m"), |r| r.release_fraction),
];

const FOOTBRIDGE: &[Bound<Footbridge>] = &[
    above_zero("loadedLength", ("Loaded length L", "Belastete Länge L"), |r| r.loaded_length),
    above_zero("deckWidth", ("Deck width b", "Deckbreite b"), |r| r.deck_width),
    above_zero("naturalFrequency", ("First vertical natural frequency f_v", "Erste vertikale Eigenfrequenz f_v"), |r| r.natural_frequency),
    from_zero("assumedServiceAxle", ("Assumed service vehicle axle load (0 = none)", "Angesetzte Dienstfahrzeug-Achslast (0 = keine)"), |r| r.assumed_service_axle),
];

const RAIL_DYNAMIC: &[Bound<RailDynamic>] = &[
    above_zero("determinantLength", ("Determinant length L_Φ", "Maßgebende Länge L_Φ"), |r| r.determinant_length),
];

const LOAD_DISPERSAL: &[Bound<LoadDispersal>] = &[
    above_zero("wheelLength", ("Wheel contact length", "Radaufstandslänge"), |r| r.wheel_length),
    above_zero("wheelWidth", ("Wheel contact width", "Radaufstandsbreite"), |r| r.wheel_width),
    from_zero("pavementThickness", ("Pavement thickness t_p", "Belagdicke t_p"), |r| r.pavement_thickness),
    from_zero("slabThickness", ("Slab thickness t_s", "Plattendicke t_s"), |r| r.slab_thickness),
];

const BULK_SOLID: &[Bound<BulkSolid>] = &[
    above_zero("internalFriction", ("Angle of internal friction φ_i", "Innerer Reibungswinkel φ_i"), |r| r.internal_friction),
];

const ROTATING_MACHINE: &[Bound<RotatingMachine>] = &[
    above_zero("mass", ("Rotating (unbalanced) mass m", "Rotierende (unwuchtige) Masse m"), |r| r.mass),
    from_zero("eccentricity", ("Eccentricity e", "Exzentrizität e"), |r| r.eccentricity),
    above_zero("frequency", ("Rotation frequency f", "Drehfrequenz f"), |r| r.frequency),
];

const FATIGUE_MODEL: &[Bound<FatigueModel>] = &[
    from_zero("assumedAxleLoad", ("Assumed axle load", "Angesetzte Achslast"), |r| r.assumed_axle_load),
    from_zero("assumedUdl", ("Assumed distributed load (FLM1)", "Angesetzte Flächenlast (FLM1)"), |r| r.assumed_udl),
];

const SUPPORT_COLLISION: &[Bound<SupportCollision>] = &[
    from_zero("assumedForceX", ("Assumed force in driving direction", "Angesetzte Kraft in Fahrtrichtung"), |r| r.assumed_force_x),
    from_zero("assumedForceY", ("Assumed force across driving direction", "Angesetzte Kraft quer zur Fahrtrichtung"), |r| r.assumed_force_y),
    above_zero("height", ("Height of the line of action", "Höhe der Wirkungslinie"), |r| r.height),
];

const LOCAL_FIRE: &[Bound<LocalFire>] = &[
    above_zero("fireDiameter", ("Fire diameter D", "Branddurchmesser D"), |r| r.fire_diameter),
    above_zero("heatReleaseRate", ("Heat release rate Q", "Wärmefreisetzungsrate Q"), |r| r.heat_release_rate),
    from_zero("ceilingHeight", ("Ceiling height H", "Deckenhöhe H"), |r| r.ceiling_height),
    from_zero("horizontalDistance", ("Horizontal distance r", "Horizontaler Abstand r"), |r| r.horizontal_distance),
    from_zero("assumedFlux", ("Assumed heat flux", "Angesetzter Wärmestrom"), |r| r.assumed_flux),
];

const SNOW_GUARD: &[Bound<SnowGuard>] = &[
    above_zero("slopeLength", ("Slope length b", "Dachflächenlänge b"), |r| r.slope_length),
    from_zero("assumedForce", ("Assumed line force", "Angesetzte Linienkraft"), |r| r.assumed_force),
];

const RAIL_DERAILMENT: &[Bound<RailDerailment>] = &[
    above_zero("assumedLineLoad", ("Assumed vertical line load", "Angesetzte vertikale Linienlast"), |r| r.assumed_line_load),
    above_zero("loadedLength", ("Loaded length", "Belastete Länge"), |r| r.loaded_length),
    from_zero("offset", ("Offset from the track axis", "Abstand von der Gleisachse"), |r| r.offset),
];

const RAIL_LOAD_GROUP: &[Bound<RailLoadGroup>] = &[
    from_zero("factorVertical", ("Vertical component factor", "Faktor der Vertikalkomponente"), |r| r.factor_vertical),
    from_zero("factorLongitudinal", ("Longitudinal component factor", "Faktor der Längskomponente"), |r| r.factor_longitudinal),
    from_zero("factorLateral", ("Lateral component factor", "Faktor der Querkomponente"), |r| r.factor_lateral),
    from_zero("assumedAxleLoad", ("Assumed group axle load", "Angesetzte Gruppen-Achslast"), |r| r.assumed_axle_load),
    from_zero("assumedUdl", ("Assumed group distributed load", "Angesetzte Gruppen-Streckenlast"), |r| r.assumed_udl),
    from_zero("assumedLongitudinal", ("Assumed group longitudinal force", "Angesetzte Gruppen-Längskraft"), |r| r.assumed_longitudinal),
    from_zero("assumedLateral", ("Assumed group lateral force", "Angesetzte Gruppen-Querkraft"), |r| r.assumed_lateral),
];

const DUST_EXPLOSION: &[Bound<DustExplosion>] = &[
    above_zero("kst", ("Dust constant K_St", "Staubkennzahl K_St"), |r| r.kst),
    above_zero("pMax", ("Maximum explosion pressure p_max", "Maximaler Explosionsdruck p_max"), |r| r.p_max),
    above_zero("volume", ("Volume V", "Volumen V"), |r| r.volume),
    above_zero("ventArea", ("Vent area A_v", "Entlastungsfläche A_v"), |r| r.vent_area),
    above_zero("staticOpeningPressure", ("Static opening pressure p_stat", "Statischer Ansprechdruck p_stat"), |r| r.static_opening_pressure),
    above_zero("designPressure", ("Reduced explosion pressure p_red", "Reduzierter Explosionsdruck p_red"), |r| r.design_pressure),
];

/// 🚫️ Reports every number of `row` outside its bound; `id` and `path` are the prefixes the field name is appended to.
fn violations<T>(report: &mut CheckReport, document: &En1991Snapshot, entity: &str, id: &str, path: &str, bounds: &[Bound<T>], row: &T) {
    for bound in bounds {
        let value = (bound.read)(row);
        if value.is_finite() && (value > 0.0 || (value == 0.0 && !bound.positive)) {
            continue;
        }
        let admissible = if bound.positive { "> 0" } else { "≥ 0" };
        push_invalid(report, document.annex, format!("en1991.input.{id}{}", bound.field), "EN 1991", ClauseId::new("EN 1991", "§1", "input"), entity, format!("{path}{}", bound.field), bound.name, &value.to_string(), vec![admissible.into()]);
    }
}

/// 📏️ Checks every bounded number of the document and its rows.
pub fn check(document: &En1991Snapshot, report: &mut CheckReport) {
    violations(report, document, "", "", "", DOCUMENT, document);
    for row in &document.floors {
        violations(report, document, &row.id, &format!("floors.{}.", row.id), &format!("floors[id={}].", row.id), FLOOR_AREA, row);
    }
    for row in &document.self_weight_elements {
        violations(report, document, &row.id, &format!("selfWeightElements.{}.", row.id), &format!("selfWeightElements[id={}].", row.id), SELF_WEIGHT_ELEMENT, row);
    }
    for row in &document.roofs {
        violations(report, document, &row.id, &format!("roofs.{}.", row.id), &format!("roofs[id={}].", row.id), ROOF_AREA, row);
    }
    for row in &document.wind_faces {
        violations(report, document, &row.id, &format!("windFaces.{}.", row.id), &format!("windFaces[id={}].", row.id), WIND_FACE, row);
    }
    for row in &document.bridge_lanes {
        violations(report, document, &row.id, &format!("bridgeLanes.{}.", row.id), &format!("bridgeLanes[id={}].", row.id), BRIDGE_LANE, row);
    }
    for row in &document.construction_stages {
        violations(report, document, &row.id, &format!("constructionStages.{}.", row.id), &format!("constructionStages[id={}].", row.id), CONSTRUCTION_STAGE, row);
    }
    for row in &document.roof_surfaces {
        violations(report, document, &row.id, &format!("roofSurfaces.{}.", row.id), &format!("roofSurfaces[id={}].", row.id), ROOF_SURFACE, row);
    }
    for row in &document.wind_bridges {
        violations(report, document, &row.id, &format!("windBridges.{}.", row.id), &format!("windBridges[id={}].", row.id), WIND_BRIDGE, row);
    }
    for row in &document.dynamic_elements {
        violations(report, document, &row.id, &format!("dynamicElements.{}.", row.id), &format!("dynamicElements[id={}].", row.id), DYNAMIC_ELEMENT, row);
    }
    for row in &document.impact_actions {
        violations(report, document, &row.id, &format!("impactActions.{}.", row.id), &format!("impactActions[id={}].", row.id), IMPACT_ACTION, row);
    }
    for row in &document.internal_explosions {
        violations(report, document, &row.id, &format!("internalExplosions.{}.", row.id), &format!("internalExplosions[id={}].", row.id), INTERNAL_EXPLOSION, row);
    }
    for row in &document.thermal_sections {
        violations(report, document, &row.id, &format!("thermalSections.{}.", row.id), &format!("thermalSections[id={}].", row.id), THERMAL_SECTION, row);
    }
    for row in &document.helicopter_landings {
        violations(report, document, &row.id, &format!("helicopterLandings.{}.", row.id), &format!("helicopterLandings[id={}].", row.id), HELICOPTER_LANDING, row);
    }
    for row in &document.tie_runs {
        violations(report, document, &row.id, &format!("tieRuns.{}.", row.id), &format!("tieRuns[id={}].", row.id), TIE_RUN, row);
    }
    for row in &document.construction_loads {
        violations(report, document, &row.id, &format!("constructionLoads.{}.", row.id), &format!("constructionLoads[id={}].", row.id), CONSTRUCTION_LOAD, row);
    }
    for row in &document.falling_loads {
        violations(report, document, &row.id, &format!("fallingLoads.{}.", row.id), &format!("fallingLoads[id={}].", row.id), FALLING_LOAD, row);
    }
    for row in &document.execution_imperfections {
        violations(report, document, &row.id, &format!("executionImperfections.{}.", row.id), &format!("executionImperfections[id={}].", row.id), EXECUTION_IMPERFECTION, row);
    }
    for row in &document.derailment_cases {
        violations(report, document, &row.id, &format!("derailmentCases.{}.", row.id), &format!("derailmentCases[id={}].", row.id), DERAILMENT_CASE, row);
    }
    for row in &document.crane_hoists {
        violations(report, document, &row.id, &format!("craneHoists.{}.", row.id), &format!("craneHoists[id={}].", row.id), CRANE_HOIST, row);
    }
    for row in &document.footbridges {
        violations(report, document, &row.id, &format!("footbridges.{}.", row.id), &format!("footbridges[id={}].", row.id), FOOTBRIDGE, row);
    }
    for row in &document.rail_dynamics {
        violations(report, document, &row.id, &format!("railDynamics.{}.", row.id), &format!("railDynamics[id={}].", row.id), RAIL_DYNAMIC, row);
    }
    for row in &document.load_dispersals {
        violations(report, document, &row.id, &format!("loadDispersals.{}.", row.id), &format!("loadDispersals[id={}].", row.id), LOAD_DISPERSAL, row);
    }
    for row in &document.bulk_solids {
        violations(report, document, &row.id, &format!("bulkSolids.{}.", row.id), &format!("bulkSolids[id={}].", row.id), BULK_SOLID, row);
    }
    for row in &document.rotating_machines {
        violations(report, document, &row.id, &format!("rotatingMachines.{}.", row.id), &format!("rotatingMachines[id={}].", row.id), ROTATING_MACHINE, row);
    }
    for row in &document.fatigue_models {
        violations(report, document, &row.id, &format!("fatigueModels.{}.", row.id), &format!("fatigueModels[id={}].", row.id), FATIGUE_MODEL, row);
    }
    for row in &document.support_collisions {
        violations(report, document, &row.id, &format!("supportCollisions.{}.", row.id), &format!("supportCollisions[id={}].", row.id), SUPPORT_COLLISION, row);
    }
    for row in &document.local_fires {
        violations(report, document, &row.id, &format!("localFires.{}.", row.id), &format!("localFires[id={}].", row.id), LOCAL_FIRE, row);
    }
    for row in &document.snow_guards {
        violations(report, document, &row.id, &format!("snowGuards.{}.", row.id), &format!("snowGuards[id={}].", row.id), SNOW_GUARD, row);
    }
    for row in &document.rail_derailments {
        violations(report, document, &row.id, &format!("railDerailments.{}.", row.id), &format!("railDerailments[id={}].", row.id), RAIL_DERAILMENT, row);
    }
    for row in &document.rail_load_groups {
        violations(report, document, &row.id, &format!("railLoadGroups.{}.", row.id), &format!("railLoadGroups[id={}].", row.id), RAIL_LOAD_GROUP, row);
    }
    for row in &document.dust_explosions {
        violations(report, document, &row.id, &format!("dustExplosions.{}.", row.id), &format!("dustExplosions[id={}].", row.id), DUST_EXPLOSION, row);
    }
    for case in &document.accidental_cases {
        for (index, row) in case.impact.iter().enumerate() {
            violations(report, document, &case.id, &format!("accidentalCases.{}.impact.{index}.", case.id), &format!("accidentalCases[id={}].impact[{index}].", case.id), ACCIDENTAL_IMPACT, row);
        }
        for (index, row) in case.explosion.iter().enumerate() {
            violations(report, document, &case.id, &format!("accidentalCases.{}.explosion.{index}.", case.id), &format!("accidentalCases[id={}].explosion[{index}].", case.id), ACCIDENTAL_EXPLOSION, row);
        }
    }
}

/// 🔁️ Whether the bound list already reports the field at `path` under the check id `id` for the value written in `found`: the id belongs to the field itself and the value lies outside its bound.
pub(super) fn reports(id: &str, path: &str, found: &str) -> bool {
    let Some(value) = found.split_whitespace().next().and_then(|number| number.parse::<f64>().ok()) else { return false };
    let (owner, field) = path.rsplit_once('.').unwrap_or(("", path));
    let collection = owner.split('[').next().unwrap_or_default();
    let own = if collection.is_empty() { id.strip_prefix("en1991.input.") == Some(field) } else { id.strip_prefix("en1991.input.").is_some_and(|rest| rest.starts_with(&format!("{collection}."))) };
    own && declared_bounds().iter().any(|bound| bound.collection == collection_of(owner, collection) && bound.field == field && !(value.is_finite() && (value > 0.0 || (value == 0.0 && !bound.positive))))
}

/// 🧭️ The collection of the bound list a path owner stands for: the impacts and explosions of an accidental case have their own bounds.
fn collection_of<'a>(owner: &str, collection: &'a str) -> &'a str {
    match owner.rsplit_once("].") {
        Some((_, nested)) if nested.starts_with("impact") => "accidentalCases.impact",
        Some((_, nested)) if nested.starts_with("explosion") => "accidentalCases.explosion",
        _ => collection,
    }
}

/// 📋️ Every bound of the list with the schema definition it belongs to.
pub fn declared_bounds() -> Vec<DeclaredBound> {
    fn of<T>(definition: &'static str, collection: &'static str, bounds: &[Bound<T>]) -> Vec<DeclaredBound> {
        bounds.iter().map(|b| DeclaredBound { definition, collection, field: b.field, name: b.name, positive: b.positive }).collect()
    }
    [
        of("En1991Snapshot", "", DOCUMENT),
        of("FloorArea", "floors", FLOOR_AREA),
        of("SelfWeightElement", "selfWeightElements", SELF_WEIGHT_ELEMENT),
        of("RoofArea", "roofs", ROOF_AREA),
        of("WindFace", "windFaces", WIND_FACE),
        of("AccidentalImpact", "accidentalCases.impact", ACCIDENTAL_IMPACT),
        of("AccidentalExplosion", "accidentalCases.explosion", ACCIDENTAL_EXPLOSION),
        of("BridgeLane", "bridgeLanes", BRIDGE_LANE),
        of("ConstructionStage", "constructionStages", CONSTRUCTION_STAGE),
        of("RoofSurface", "roofSurfaces", ROOF_SURFACE),
        of("WindBridge", "windBridges", WIND_BRIDGE),
        of("DynamicElement", "dynamicElements", DYNAMIC_ELEMENT),
        of("ImpactAction", "impactActions", IMPACT_ACTION),
        of("InternalExplosion", "internalExplosions", INTERNAL_EXPLOSION),
        of("ThermalSection", "thermalSections", THERMAL_SECTION),
        of("HelicopterLanding", "helicopterLandings", HELICOPTER_LANDING),
        of("TieRun", "tieRuns", TIE_RUN),
        of("ConstructionLoad", "constructionLoads", CONSTRUCTION_LOAD),
        of("FallingLoad", "fallingLoads", FALLING_LOAD),
        of("ExecutionImperfection", "executionImperfections", EXECUTION_IMPERFECTION),
        of("DerailmentCase", "derailmentCases", DERAILMENT_CASE),
        of("CraneHoist", "craneHoists", CRANE_HOIST),
        of("Footbridge", "footbridges", FOOTBRIDGE),
        of("RailDynamic", "railDynamics", RAIL_DYNAMIC),
        of("LoadDispersal", "loadDispersals", LOAD_DISPERSAL),
        of("BulkSolid", "bulkSolids", BULK_SOLID),
        of("RotatingMachine", "rotatingMachines", ROTATING_MACHINE),
        of("FatigueModel", "fatigueModels", FATIGUE_MODEL),
        of("SupportCollision", "supportCollisions", SUPPORT_COLLISION),
        of("LocalFire", "localFires", LOCAL_FIRE),
        of("SnowGuard", "snowGuards", SNOW_GUARD),
        of("RailDerailment", "railDerailments", RAIL_DERAILMENT),
        of("RailLoadGroup", "railLoadGroups", RAIL_LOAD_GROUP),
        of("DustExplosion", "dustExplosions", DUST_EXPLOSION),
    ]
    .concat()
}
