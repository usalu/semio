//! 📏️ Input bounds of the EN 1993 rows: a number the snapshot schema forbids (`minimum`, `exclusiveMinimum`, `maximum`) can still reach the checks, because readers and mutations accept every finite number, and could make a demand vanish or a resistance grow. Each such number is one failed check that names its field; a field that [`super::input_domain`] already names is not repeated. See [JSON Schema](https://json-schema.org/understanding-json-schema/reference/numeric#range).

use super::{loc, part_1_1};
use semio_s_artifact_norm_en1993_model::{BridgeFatigue, BucklingLength, BuiltUpMember, ColdFormedMember, CraneRunway, En1993Snapshot, FastenedJoint, FatigueBand, FatigueStress, FireExposure, FormingGain, FoundationBlock, FrameAction, HollowJoint, JointPlate, JointRow, MaterialDuctility, ParametricSection, PlatedPanel, Restraint, SectionKind, SiloShell, SteelJoint, SteelMaterial, SteelMember, SteelPile, SteelSection, Storey, TensionComponent, TowerLeg, WeldGroup};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, Remedy, SubjectRef};

/// 📏️ One bounded field of a document row: its schema name, its labels, how it is read and its range.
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
    Bound { field, name, read, positive: false, maximum: Some(1.0) }
}

impl<T> Bound<T> {
    fn holds(&self, value: f64) -> bool {
        value.is_finite() && value >= 0.0 && !(self.positive && value == 0.0) && self.maximum.is_none_or(|maximum| value <= maximum)
    }

    fn rule(&self) -> (String, String) {
        match (self.maximum, self.positive) {
            (Some(maximum), _) => (format!("must be between 0 and {maximum}"), format!("muss zwischen 0 und {} liegen", semio_s_plugin_norm_compliance::german_number(maximum))),
            (None, true) => ("must be greater than 0".into(), "muss größer als 0 sein".into()),
            (None, false) => ("must be 0 or greater".into(), "muss mindestens 0 sein".into()),
        }
    }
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

const STEEL_MATERIAL: &[Bound<SteelMaterial>] = &[
    above_zero("fy", ("Yield strength f_y", "Streckgrenze f_y"), |r| r.fy),
    above_zero("fu", ("Ultimate tensile strength f_u", "Zugfestigkeit f_u"), |r| r.fu),
    above_zero("eModulus", ("Modulus of elasticity E", "Elastizitätsmodul E"), |r| r.e_modulus),
    above_zero("gModulus", ("Shear modulus G", "Schubmodul G"), |r| r.g_modulus),
    from_zero("rambergOsgoodN", ("Ramberg-Osgood exponent n of the stainless grade (EN 1993-1-4 Annex C; 0 = built-in grade table, unverified)", "Ramberg-Osgood-Exponent n der nichtrostenden Güte (EN 1993-1-4 Anhang C; 0 = eingebaute Gütetabelle, ungeprüft)"), |r| r.ramberg_osgood_n),
];

const STEEL_SECTION: &[Bound<SteelSection>] = &[
    above_zero("h", ("Section depth h", "Querschnittshöhe h"), |r| r.h),
    above_zero("b", ("Flange width b", "Flanschbreite b"), |r| r.b),
    above_zero("tw", ("Web thickness t_w", "Stegdicke t_w"), |r| r.tw),
    above_zero("tf", ("Flange thickness t_f", "Flanschdicke t_f"), |r| r.tf),
    from_zero("r", ("Root radius r", "Ausrundungsradius r"), |r| r.r),
    above_zero("area", ("Cross-sectional area A", "Querschnittsfläche A"), |r| r.area),
    from_zero("shearAreaY", ("Shear area A_v,y", "Schubfläche A_v,y"), |r| r.shear_area_y),
    from_zero("shearAreaZ", ("Shear area A_v,z", "Schubfläche A_v,z"), |r| r.shear_area_z),
    above_zero("iy", ("Second moment of area I_y", "Flächenträgheitsmoment I_y"), |r| r.iy),
    above_zero("iz", ("Second moment of area I_z (angles: principal value I_v)", "Flächenträgheitsmoment I_z (Winkel: Hauptwert I_v)"), |r| r.iz),
    above_zero("it", ("Torsion constant I_t", "Torsionsträgheitsmoment I_t"), |r| r.it),
    from_zero("iw", ("Warping constant I_w", "Wölbwiderstand I_w"), |r| r.iw),
    above_zero("wElY", ("Elastic section modulus W_el,y", "Elastisches Widerstandsmoment W_el,y"), |r| r.w_el_y),
    above_zero("wElZ", ("Elastic section modulus W_el,z", "Elastisches Widerstandsmoment W_el,z"), |r| r.w_el_z),
    above_zero("wPlY", ("Plastic section modulus W_pl,y", "Plastisches Widerstandsmoment W_pl,y"), |r| r.w_pl_y),
    above_zero("wPlZ", ("Plastic section modulus W_pl,z", "Plastisches Widerstandsmoment W_pl,z"), |r| r.w_pl_z),
    from_zero("areaNet", ("Net area A_net", "Nettoquerschnittsfläche A_net"), |r| r.area_net),
];

const STEEL_MEMBER: &[Bound<SteelMember>] = &[
    above_zero("length", ("System length L", "Systemlänge L"), |r| r.length),
    above_zero("bucklingLengthY", ("Buckling length L_cr,y", "Knicklänge L_cr,y"), |r| r.buckling_length_y),
    above_zero("bucklingLengthZ", ("Buckling length L_cr,z", "Knicklänge L_cr,z"), |r| r.buckling_length_z),
    from_zero("ltbLength", ("Lateral-torsional buckling length L_LT", "Kipplänge L_LT"), |r| r.ltb_length),
    from_zero("ltbRestraintSpacing", ("Spacing of lateral restraints", "Abstand der seitlichen Halterungen"), |r| r.ltb_restraint_spacing),
    above_zero("deflectionLimitRatio", ("Deflection limit l/…", "Durchbiegungsgrenze l/…"), |r| r.deflection_limit_ratio),
    from_zero("toughnessStressRatio", ("Stress level σ_Ed/f_y(t) (1-10)", "Spannungsniveau σ_Ed/f_y(t) (1-10)"), |r| r.toughness_stress_ratio),
    from_zero("coldFormingRadius", ("Cold-forming bend radius r (0 = none)", "Kaltumformradius r (0 = keiner)"), |r| r.cold_forming_radius),
    share("torquePosition", ("Position of the point torque as a fraction of the member length", "Lage des Einzeltorsionsmoments als Bruchteil der Bauteillänge"), |r| r.torque_position),
];

const STEEL_JOINT: &[Bound<SteelJoint>] = &[
    from_zero("boltDiameter", ("Bolt diameter d", "Schraubendurchmesser d"), |r| r.bolt_diameter),
    from_zero("pitch", ("Pitch p₁", "Lochabstand p₁"), |r| r.pitch),
    from_zero("gauge", ("Gauge p₂", "Lochabstand quer p₂"), |r| r.gauge),
    from_zero("endDistance", ("End distance e₁", "Randabstand in Kraftrichtung e₁"), |r| r.end_distance),
    from_zero("edgeDistance", ("Edge distance e₂", "Randabstand quer zur Kraftrichtung e₂"), |r| r.edge_distance),
    from_zero("plateThickness", ("Plate thickness t", "Blechdicke t"), |r| r.plate_thickness),
    from_zero("plateFu", ("Plate tensile strength f_u", "Zugfestigkeit des Blechs f_u"), |r| r.plate_fu),
    from_zero("weldThroat", ("Weld throat thickness a", "Nahtdicke a"), |r| r.weld_throat),
    from_zero("weldLength", ("Weld length l_w", "Nahtlänge l_w"), |r| r.weld_length),
    from_zero("weldFu", ("Weld metal tensile strength f_u", "Zugfestigkeit des Schweißguts f_u"), |r| r.weld_fu),
    from_zero("frictionMu", ("Slip factor μ", "Reibungszahl μ"), |r| r.friction_mu),
    from_zero("preloadForce", ("Preloading force F_p,C", "Vorspannkraft F_p,C"), |r| r.preload_force),
    from_zero("slipFactorKs", ("Hole-type factor k_s", "Lochbeiwert k_s"), |r| r.slip_factor_ks),
    from_zero("plateFy", ("Plate yield strength f_y,p", "Blechstreckgrenze f_y,p"), |r| r.plate_fy),
    from_zero("plateWidth", ("Plate width b_p", "Blechbreite b_p"), |r| r.plate_width),
    from_zero("boltToWeb", ("Bolt to web fillet m", "Schraube zum Stegansatz m"), |r| r.bolt_to_web),
    from_zero("extensionToFlange", ("Extended part: bolt to flange m_x", "Überstand: Schraube zum Gurt m_x"), |r| r.extension_to_flange),
    from_zero("extensionEdge", ("Extended part: bolt to edge e_x", "Überstand: Schraube zum Rand e_x"), |r| r.extension_edge),
    from_zero("alphaFactor", ("Effective length factor α (Figure 6.11)", "Faktor α der wirksamen Länge (Bild 6.11)"), |r| r.alpha_factor),
    from_zero("boltStressArea", ("Bolt stress area A_s", "Schraubenspannungsquerschnitt A_s"), |r| r.bolt_stress_area),
    from_zero("boltGripLength", ("Bolt grip length L_b", "Klemmlänge L_b"), |r| r.bolt_grip_length),
    from_zero("columnFlangeThickness", ("Column flange thickness t_fc", "Stützengurtdicke t_fc"), |r| r.column_flange_thickness),
    from_zero("columnWebThickness", ("Column web thickness t_wc", "Stützenstegdicke t_wc"), |r| r.column_web_thickness),
    from_zero("columnWebDepth", ("Column clear web depth d_wc", "Stützen-Steghöhe d_wc"), |r| r.column_web_depth),
    from_zero("columnWebShearArea", ("Column shear area A_vc", "Stützenschubfläche A_vc"), |r| r.column_web_shear_area),
    from_zero("columnRootRadius", ("Column root radius r_c", "Stützenausrundung r_c"), |r| r.column_root_radius),
    from_zero("columnFy", ("Column yield strength f_y,c", "Stützenstreckgrenze f_y,c"), |r| r.column_fy),
    from_zero("beamFlangeThickness", ("Beam flange thickness t_fb", "Trägergurtdicke t_fb"), |r| r.beam_flange_thickness),
    from_zero("compressionLever", ("Lever arm of the first bolt row h_1", "Hebelarm der ersten Schraubenreihe h_1"), |r| r.compression_lever),
    from_zero("beamMomentResistance", ("Beam plastic moment M_b,pl,Rd", "Plastisches Trägermoment M_b,pl,Rd"), |r| r.beam_moment_resistance),
    from_zero("columnMomentResistance", ("Column plastic moment M_c,pl,Rd", "Plastisches Stützenmoment M_c,pl,Rd"), |r| r.column_moment_resistance),
    from_zero("beamInertia", ("Beam second moment I_b", "Träger-Flächenmoment I_b"), |r| r.beam_inertia),
    from_zero("beamSpan", ("Beam span L_b", "Trägerspannweite L_b"), |r| r.beam_span),
    from_zero("stiffnessRatio", ("Stiffness ratio K_b/K_c", "Steifigkeitsverhältnis K_b/K_c"), |r| r.stiffness_ratio),
    from_zero("transformationParameter", ("Transformation parameter β", "Transformationsparameter β"), |r| r.transformation_parameter),
    from_zero("basePlateLength", ("Base plate length L_p", "Fußplattenlänge L_p"), |r| r.base_plate_length),
    from_zero("concreteFcd", ("Concrete design strength f_cd", "Betondruckfestigkeit f_cd"), |r| r.concrete_fcd),
    from_zero("concreteModulus", ("Concrete modulus E_cm", "Beton-E-Modul E_cm"), |r| r.concrete_modulus),
    from_zero("concreteAreaA0", ("Loaded concrete area A_c0", "Belastete Betonfläche A_c0"), |r| r.concrete_area_a0),
    from_zero("concreteAreaA1", ("Distributed concrete area A_c1", "Verteilungsfläche A_c1"), |r| r.concrete_area_a1),
    from_zero("jointCoefficient", ("Joint coefficient β_j", "Fugenbeiwert β_j"), |r| r.joint_coefficient),
    from_zero("anchorArea", ("Anchor stress area A_b", "Ankerspannungsquerschnitt A_b"), |r| r.anchor_area),
    from_zero("anchorLength", ("Anchor elongation length L_b", "Ankerdehnlänge L_b"), |r| r.anchor_length),
    from_zero("baseLeverLeft", ("Lever arm left z_l", "Hebelarm links z_l"), |r| r.base_lever_left),
    from_zero("baseLeverRight", ("Lever arm right z_r", "Hebelarm rechts z_r"), |r| r.base_lever_right),
    from_zero("beamWebThickness", ("Beam web thickness t_wb (0 = not given)", "Trägerstegdicke t_wb (0 = nicht angegeben)"), |r| r.beam_web_thickness),
    from_zero("beamWebFy", ("Beam web yield strength f_y,wb (0 = not given)", "Trägerstegstreckgrenze f_y,wb (0 = nicht angegeben)"), |r| r.beam_web_fy),
];

const FIRE_EXPOSURE: &[Bound<FireExposure>] = &[
    from_zero("protectionThickness", ("Fire protection thickness d_p", "Dicke der Brandschutzbekleidung d_p"), |r| r.protection_thickness),
    above_zero("sectionFactor", ("Section factor A_m/V", "Profilfaktor A_m/V"), |r| r.section_factor),
    above_zero("mu0", ("Degree of utilisation μ₀", "Ausnutzungsgrad μ₀"), |r| r.mu0),
    from_zero("protectionConductivity", ("Thermal conductivity of the protection λ_p", "Wärmeleitfähigkeit der Bekleidung λ_p"), |r| r.protection_conductivity),
    from_zero("protectionDensity", ("Density of the protection ρ_p", "Rohdichte der Bekleidung ρ_p"), |r| r.protection_density),
    from_zero("protectionSpecificHeat", ("Specific heat of the protection c_p", "Spezifische Wärmekapazität der Bekleidung c_p"), |r| r.protection_specific_heat),
];

const COLD_FORMED_MEMBER: &[Bound<ColdFormedMember>] = &[
    above_zero("bBar", ("Notional flat width b_p", "Rechnerische ebene Breite b_p"), |r| r.b_bar),
    above_zero("thickness", ("Nominal thickness t", "Nennblechdicke t"), |r| r.thickness),
    above_zero("kSigma", ("Buckling factor k_σ", "Beulwert k_σ"), |r| r.k_sigma),
    above_zero("fy", ("Yield strength f_yb", "Basisstreckgrenze f_yb"), |r| r.fy),
    above_zero("grossResistance", ("Gross cross-section resistance", "Widerstand des Bruttoquerschnitts"), |r| r.gross_resistance),
    from_zero("flangeWidth", ("Flange width b_p", "Gurtbreite b_p"), |r| r.flange_width),
    from_zero("lipLength", ("Edge fold length c_p (0 = unstiffened)", "Randlippe c_p (0 = unausgesteift)"), |r| r.lip_length),
    from_zero("webHeight", ("Web height h_w", "Steghöhe h_w"), |r| r.web_height),
    from_zero("webSlope", ("Web slope φ", "Stegneigung φ"), |r| r.web_slope),
    from_zero("oppositeFlangeWidth", ("Opposite flange width b_2", "Gegengurtbreite b_2"), |r| r.opposite_flange_width),
    from_zero("springFactor", ("Spring factor k_f (1 symmetric, 0 antisymmetric)", "Federfaktor k_f (1 symmetrisch, 0 antimetrisch)"), |r| r.spring_factor),
    from_zero("cornerRadius", ("Inner corner radius r", "Innerer Eckradius r"), |r| r.corner_radius),
    from_zero("flangeStress", ("Flange compression stress σ_com,Ed", "Gurtdruckspannung σ_com,Ed"), |r| r.flange_stress),
    from_zero("shearForce", ("Web shear force V_Ed", "Stegquerkraft V_Ed"), |r| r.shear_force),
    from_zero("supportReaction", ("Support reaction F_Ed", "Auflagerkraft F_Ed"), |r| r.support_reaction),
    from_zero("supportLength", ("Support length s_s", "Auflagerlänge s_s"), |r| r.support_length),
    from_zero("bendingMoment", ("Bending moment M_Ed", "Biegemoment M_Ed"), |r| r.bending_moment),
    from_zero("momentResistance", ("Moment resistance M_c,Rd", "Momententragfähigkeit M_c,Rd"), |r| r.moment_resistance),
    from_zero("sheetingStiffness", ("Sheeting rotational stiffness C_D,C", "Drehbettung Trapezblech C_D,C"), |r| r.sheeting_stiffness),
    from_zero("requiredRestraintStiffness", ("Required restraint stiffness C_D,req", "Erforderliche Drehbettung C_D,req"), |r| r.required_restraint_stiffness),
    from_zero("purlinSpan", ("Purlin span L (0 = not a purlin)", "Pfettenspannweite L (0 = keine Pfette)"), |r| r.purlin_span),
    from_zero("purlinLoad", ("Purlin vertical design load q_Ed", "Pfetten-Bemessungsstreckenlast q_Ed"), |r| r.purlin_load),
];

const PLATED_PANEL: &[Bound<PlatedPanel>] = &[
    above_zero("a", ("Panel length a", "Feldlänge a"), |r| r.a),
    above_zero("b", ("Panel width b", "Feldbreite b"), |r| r.b),
    above_zero("thickness", ("Plate thickness t", "Blechdicke t"), |r| r.thickness),
    above_zero("fy", ("Yield strength f_y", "Streckgrenze f_y"), |r| r.fy),
    above_zero("kSigma", ("Buckling factor k_σ", "Beulwert k_σ"), |r| r.k_sigma),
    from_zero("stiffenerInertia", ("Stiffener second moment I_sl", "Steifen-Flächenmoment I_sl"), |r| r.stiffener_inertia),
    from_zero("stiffenerArea", ("Stiffener area A_sl (gross)", "Steifenfläche A_sl (brutto)"), |r| r.stiffener_area),
    from_zero("stiffenerEccentricity", ("Stiffener extreme fibre distance e", "Randfaserabstand der Steife e"), |r| r.stiffener_eccentricity),
    from_zero("stiffenerAlpha", ("Column imperfection α (0.34 closed, 0.49 open)", "Imperfektion α (0,34 geschlossen, 0,49 offen)"), |r| r.stiffener_alpha),
    from_zero("halfWidth", ("Flange half width b_0", "Gurthalbbreite b_0"), |r| r.half_width),
    from_zero("equivalentSpan", ("Equivalent span L_e", "Ersatzstützweite L_e"), |r| r.equivalent_span),
    from_zero("patchForce", ("Transverse force F_Ed", "Querkraft F_Ed"), |r| r.patch_force),
    from_zero("patchLength", ("Stiff bearing length s_s", "Lasteinleitungslänge s_s"), |r| r.patch_length),
    from_zero("patchOffset", ("Distance to the end c", "Abstand zum Ende c"), |r| r.patch_offset),
    from_zero("flangeThickness", ("Flange thickness t_f", "Gurtdicke t_f"), |r| r.flange_thickness),
    from_zero("flangeWidth", ("Flange width b_f", "Gurtbreite b_f"), |r| r.flange_width),
    from_zero("flangeFy", ("Flange yield strength f_yf", "Gurtstreckgrenze f_yf"), |r| r.flange_fy),
    from_zero("longitudinalOffset", ("Longitudinal stiffener distance b_1", "Längssteifenabstand b_1"), |r| r.longitudinal_offset),
    from_zero("longitudinalInertia", ("Longitudinal stiffener I_sl,1", "Längssteife I_sl,1"), |r| r.longitudinal_inertia),
    from_zero("patchMoment", ("Moment with patch load M_Ed", "Moment bei Lasteinleitung M_Ed"), |r| r.patch_moment),
    from_zero("patchMomentResistance", ("Moment resistance M_c,Rd", "Momententragfähigkeit M_c,Rd"), |r| r.patch_moment_resistance),
    from_zero("bendingMoment", ("Bending moment M_Ed (M-V)", "Biegemoment M_Ed (M-V)"), |r| r.bending_moment),
    from_zero("plasticMoment", ("Plastic moment M_pl,Rd", "Plastisches Moment M_pl,Rd"), |r| r.plastic_moment),
    from_zero("flangeMoment", ("Flange moment M_f,Rd", "Gurtmoment M_f,Rd"), |r| r.flange_moment),
    from_zero("shearForce", ("Shear force V_Ed", "Querkraft V_Ed"), |r| r.shear_force),
    from_zero("transverseStiffenerInertia", ("Transverse stiffener I_st", "Quersteife I_st"), |r| r.transverse_stiffener_inertia),
    from_zero("flangeInducedK", ("Flange-induced buckling k (0.3/0.4/0.55)", "Gurtinduziertes Beulen k (0,3/0,4/0,55)"), |r| r.flange_induced_k),
    from_zero("flangeArea", ("Compression flange area A_fc", "Druckgurtfläche A_fc"), |r| r.flange_area),
    from_zero("shearStress", ("Reduced-stress τ", "Vergleichsspannung τ"), |r| r.shear_stress),
    from_zero("alphaCr", ("Critical load amplifier α_cr (0 = none)", "Kritischer Laststeigerungsfaktor α_cr (0 = keiner)"), |r| r.alpha_cr),
    from_zero("corrugationFlat", ("Corrugated web: flat fold width a_0 (0 = plane web)", "Trapezstegblech: ebene Faltenbreite a_0 (0 = ebener Steg)"), |r| r.corrugation_flat),
    from_zero("corrugationProjection", ("Corrugated web: horizontal projection a_1 of the inclined fold", "Trapezstegblech: waagerechte Projektion a_1 der geneigten Falte"), |r| r.corrugation_projection),
    from_zero("corrugationDepth", ("Corrugated web: corrugation depth d", "Trapezstegblech: Wellentiefe d"), |r| r.corrugation_depth),
    from_zero("webHeight", ("Corrugated web height h_w", "Trapezstegblech: Steghöhe h_w"), |r| r.web_height),
    from_zero("stiffenerSpacing", ("Longitudinal stiffener spacing s (equal subpanels, n = b/s - 1 stiffeners; 0 = the single stiffener of the stiffener fields)", "Längssteifenabstand s (gleiche Teilfelder, n = b/s - 1 Steifen; 0 = die einzelne Steife der Steifenfelder)"), |r| r.stiffener_spacing),
    from_zero("stiffenerDepth", ("Stiffener web or leg height h_s, measured from the plate surface", "Steghöhe bzw. Schenkellänge h_s der Steife, ab Blechoberfläche"), |r| r.stiffener_depth),
    from_zero("stiffenerThickness", ("Stiffener web or leg thickness t_s", "Stegdicke bzw. Schenkeldicke t_s der Steife"), |r| r.stiffener_thickness),
    from_zero("stiffenerFlangeWidth", ("Stiffener flange width or second leg length b_f", "Flanschbreite bzw. zweite Schenkellänge b_f der Steife"), |r| r.stiffener_flange_width),
    from_zero("stiffenerFlangeThickness", ("Stiffener flange or second leg thickness t_f", "Flanschdicke bzw. zweite Schenkeldicke t_f der Steife"), |r| r.stiffener_flange_thickness),
    from_zero("lateralPressure", ("Uniform lateral pressure p on the panel (EN 1993-1-7, perpendicular to the plate)", "Gleichmäßiger Querdruck p auf das Blech (EN 1993-1-7, senkrecht zur Blechebene)"), |r| r.lateral_pressure),
    from_zero("lateralPressureCoefficient", ("Plate bending coefficient k of sigma = k p b²/t² for the panel aspect ratio and edge conditions (Timoshenko or Roark table, entered; table values not verified)", "Plattenbeiwert k von sigma = k p b²/t² für Seitenverhältnis und Lagerung (Tabelle nach Timoshenko oder Roark, eingegeben; Tabellenwerte ungeprüft)"), |r| r.lateral_pressure_coefficient),
];

const SILO_SHELL: &[Bound<SiloShell>] = &[
    above_zero("thickness", ("Shell thickness t", "Schalendicke t"), |r| r.thickness),
    above_zero("radius", ("Shell radius r", "Schalenradius r"), |r| r.radius),
    from_zero("depth", ("Depth below the equivalent surface z", "Tiefe unter der Ersatzoberfläche z"), |r| r.depth),
    from_zero("k", ("Lateral pressure ratio K", "Horizontallastverhältnis K"), |r| r.k),
    from_zero("gamma", ("Unit weight of the stored solid γ", "Wichte des Schüttguts γ"), |r| r.gamma),
    above_zero("fy", ("Yield strength f_y", "Streckgrenze f_y"), |r| r.fy),
    from_zero("length", ("Shell segment length L (1-6)", "Schalenlänge L (1-6)"), |r| r.length),
    from_zero("shellShearStress", ("Shell shear stress τ_xθ,Ed", "Schalenschubspannung τ_xθ,Ed"), |r| r.shell_shear_stress),
    from_zero("boundaryFactorAxial", ("Boundary factor C_xb", "Randfaktor C_xb"), |r| r.boundary_factor_axial),
    from_zero("boundaryFactorHoop", ("Boundary factor C_θ (0 = none)", "Randfaktor C_θ (0 = keiner)"), |r| r.boundary_factor_hoop),
    from_zero("boundaryFactorShear", ("Boundary factor C_τ (0 = none)", "Randfaktor C_τ (0 = keiner)"), |r| r.boundary_factor_shear),
    from_zero("wallFriction", ("Wall friction μ (silo)", "Wandreibung μ (Silo)"), |r| r.wall_friction),
    from_zero("planArea", ("Silo plan area A", "Silogrundfläche A"), |r| r.plan_area),
    from_zero("planPerimeter", ("Silo perimeter U", "Silo-Umfang U"), |r| r.plan_perimeter),
    from_zero("liquidDensity", ("Liquid density ρ (tank)", "Flüssigkeitsdichte ρ (Tank)"), |r| r.liquid_density),
    from_zero("liquidHeight", ("Liquid height H", "Füllhöhe H"), |r| r.liquid_height),
    from_zero("courseElevation", ("Course height above the base h", "Schusshöhe über dem Boden h"), |r| r.course_elevation),
    from_zero("internalPressure", ("Pipeline internal pressure p", "Rohrleitung Innendruck p"), |r| r.internal_pressure),
    from_zero("externalPressure", ("Pipeline external pressure p_e", "Rohrleitung Außendruck p_e"), |r| r.external_pressure),
    from_zero("ringSpacing", ("Ring stiffener spacing l_r (0 = unstiffened, L governs)", "Ringsteifenabstand l_r (0 = unausgesteift, L maßgebend)"), |r| r.ring_spacing),
    from_zero("ringArea", ("Ring stiffener area A_r", "Ringsteifenfläche A_r"), |r| r.ring_area),
    from_zero("ringInertia", ("Ring stiffener second moment I_r about its own centroid", "Ringsteifen-Flächenträgheitsmoment I_r um den eigenen Schwerpunkt"), |r| r.ring_inertia),
];

const TENSION_COMPONENT: &[Bound<TensionComponent>] = &[
    from_zero("fUk", ("Characteristic breaking strength F_uk", "Charakteristische Bruchkraft F_uk"), |r| r.f_uk),
    from_zero("fK", ("Characteristic 0.2 % proof force F_k", "Charakteristische 0,2-%-Dehngrenzkraft F_k"), |r| r.f_k),
    from_zero("partialFactor", ("Cable partial factor γ_R (0 = none)", "Teilsicherheitsbeiwert Seil γ_R (0 = keiner)"), |r| r.partial_factor),
    from_zero("cableLength", ("Cable horizontal projection L", "Seilhorizontalprojektion L"), |r| r.cable_length),
    from_zero("cableWeight", ("Cable self-weight w", "Seileigengewicht w"), |r| r.cable_weight),
    from_zero("cableHorizontalForce", ("Cable horizontal force H", "Seilhorizontalkraft H"), |r| r.cable_horizontal_force),
    from_zero("cableModulus", ("Cable modulus E", "Seil-E-Modul E"), |r| r.cable_modulus),
    from_zero("cableStress", ("Cable stress σ", "Seilspannung σ"), |r| r.cable_stress),
    from_zero("cableUnitWeight", ("Cable specific weight γ", "Seilwichte γ"), |r| r.cable_unit_weight),
    from_zero("threadFactor", ("Thread factor k_t (0 = no rod)", "Gewindefaktor k_t (0 = keine Stange)"), |r| r.thread_factor),
    from_zero("rodStressArea", ("Rod stress area A_s", "Stangenspannungsquerschnitt A_s"), |r| r.rod_stress_area),
    from_zero("rodFu", ("Rod tensile strength f_u", "Stangenzugfestigkeit f_u"), |r| r.rod_fu),
    from_zero("pinDiameter", ("Pin diameter d (0 = no pin)", "Bolzendurchmesser d (0 = kein Bolzen)"), |r| r.pin_diameter),
    from_zero("pinPlateThickness", ("Pin plate thickness t", "Bolzenblechdicke t"), |r| r.pin_plate_thickness),
    from_zero("pinGap", ("Pin gap a", "Bolzenspalt a"), |r| r.pin_gap),
    from_zero("pinOuterThickness", ("Pin outer plate thickness b", "Äußere Laschendicke b"), |r| r.pin_outer_thickness),
    from_zero("pinInnerThickness", ("Pin inner plate thickness c", "Innere Laschendicke c"), |r| r.pin_inner_thickness),
    from_zero("pinFup", ("Pin tensile strength f_up", "Bolzenzugfestigkeit f_up"), |r| r.pin_fup),
    from_zero("pinFyp", ("Pin yield strength f_yp", "Bolzenstreckgrenze f_yp"), |r| r.pin_fyp),
    from_zero("pinPlateFy", ("Pin plate yield strength f_y", "Laschenstreckgrenze f_y"), |r| r.pin_plate_fy),
];

const BRIDGE_FATIGUE: &[Bound<BridgeFatigue>] = &[
    from_zero("lambda", ("Damage equivalence factor λ", "Schadensäquivalenzfaktor λ"), |r| r.lambda),
    from_zero("phi2", ("Damage equivalent impact factor Φ₂", "Schadensäquivalenter Stoßbeiwert Φ₂"), |r| r.phi2),
    from_zero("deltaSigmaP", ("Stress range Δσ_p", "Spannungsschwingbreite Δσ_p"), |r| r.delta_sigma_p),
    from_zero("heavyVehicleWeight", ("Mean gross weight Q_m1", "Mittleres Gesamtgewicht Q_m1"), |r| r.heavy_vehicle_weight),
    from_zero("referenceWeight", ("Reference weight Q_0", "Referenzgewicht Q_0"), |r| r.reference_weight),
    from_zero("observedTraffic", ("Heavy vehicles per year N_obs", "Schwerfahrzeuge je Jahr N_obs"), |r| r.observed_traffic),
    from_zero("designLife", ("Design life t_Ld", "Nutzungsdauer t_Ld"), |r| r.design_life),
    from_zero("secondLaneTraffic", ("Second lane vehicles per year", "Fahrzeuge zweiter Fahrstreifen je Jahr"), |r| r.second_lane_traffic),
    from_zero("secondLaneWeight", ("Second lane mean weight Q_m2", "Mittleres Gewicht zweiter Fahrstreifen Q_m2"), |r| r.second_lane_weight),
    from_zero("lambda1", ("Damage factor λ_1 (from the curve)", "Schädigungsbeiwert λ_1 (aus Kurve)"), |r| r.lambda_1),
    from_zero("lambdaMax", ("Upper limit λ_max (0 = none)", "Obergrenze λ_max (0 = keine)"), |r| r.lambda_max),
    from_zero("plateThickness", ("Plate thickness t", "Blechdicke t"), |r| r.plate_thickness),
    from_zero("deckThickness", ("Orthotropic deck plate thickness t_d (0 = no deck)", "Fahrbahnblechdicke t_d (0 = keine Fahrbahnplatte)"), |r| r.deck_thickness),
    from_zero("troughSpacing", ("Trough spacing e (centre to centre)", "Trogabstand e (Mitte zu Mitte)"), |r| r.trough_spacing),
    from_zero("troughWidth", ("Trough width between the deck welds", "Trogbreite zwischen den Deckblechnähten"), |r| r.trough_width),
    from_zero("troughThickness", ("Trough wall thickness t_t", "Trogwanddicke t_t"), |r| r.trough_thickness),
    from_zero("crossbeamSpacing", ("Cross beam spacing a", "Querträgerabstand a"), |r| r.crossbeam_spacing),
    from_zero("surfacingThickness", ("Surfacing thickness t_s", "Belagsdicke t_s"), |r| r.surfacing_thickness),
    from_zero("wheelLoad", ("Wheel load Q_w", "Radlast Q_w"), |r| r.wheel_load),
    from_zero("wheelPatch", ("Wheel contact patch side", "Radaufstandsseite"), |r| r.wheel_patch),
];

const TOWER_LEG: &[Bound<TowerLeg>] = &[
    from_zero("forceCoefficient", ("Force coefficient c_f", "Kraftbeiwert c_f"), |r| r.force_coefficient),
    from_zero("dynamicFactor", ("Structural factor c_s·c_d", "Strukturbeiwert c_s·c_d"), |r| r.dynamic_factor),
    from_zero("slenderness", ("Member slenderness λ", "Stabschlankheit λ"), |r| r.slenderness),
    from_zero("diameter", ("Mast diameter b (0 = none)", "Maströhrchendurchmesser b (0 = keiner)"), |r| r.diameter),
    from_zero("height", ("Mast height L", "Masthöhe L"), |r| r.height),
    from_zero("bendingStiffness", ("Bending stiffness EI (N·m²)", "Biegesteifigkeit EI (N·m²)"), |r| r.bending_stiffness),
    from_zero("massPerLength", ("Mass per length m", "Masse je Länge m"), |r| r.mass_per_length),
    from_zero("strouhal", ("Strouhal number St", "Strouhal-Zahl St"), |r| r.strouhal),
    from_zero("logDecrement", ("Structural damping δ_s", "Strukturdämpfung δ_s"), |r| r.log_decrement),
    from_zero("airDensity", ("Air density ρ", "Luftdichte ρ"), |r| r.air_density),
    from_zero("meanWindSpeed", ("Mean wind speed v_0", "Mittlere Windgeschwindigkeit v_0"), |r| r.mean_wind_speed),
    from_zero("crossingRate", ("Zero-crossing rate ν_0", "Nulldurchgangsrate ν_0"), |r| r.crossing_rate),
    from_zero("designLife", ("Design life T", "Nutzungsdauer T"), |r| r.design_life),
    from_zero("kFactor", ("Mode shape factor K", "Eigenformfaktor K"), |r| r.k_factor),
    from_zero("kwFactor", ("Effective correlation length factor K_w", "Korrelationslängenfaktor K_w"), |r| r.kw_factor),
    from_zero("lateralForceCoefficient", ("Lateral force coefficient c_lat", "Querkraftbeiwert c_lat"), |r| r.lateral_force_coefficient),
    from_zero("permittedAmplitudeRatio", ("Permitted y_max/b", "Zulässige Amplitude y_max/b"), |r| r.permitted_amplitude_ratio),
    from_zero("ringMode", ("Ovalling ring mode i", "Ovalisierungsmode i"), |r| r.ring_mode),
    from_zero("shellThickness", ("Shell thickness t (ovalling)", "Schalendicke t (Ovalisierung)"), |r| r.shell_thickness),
    from_zero("guyArea", ("Guy cross-section A", "Abspannquerschnitt A"), |r| r.guy_area),
    from_zero("guyLength", ("Guy length", "Abspannlänge"), |r| r.guy_length),
];

const STEEL_PILE: &[Bound<SteelPile>] = &[
    from_zero("drivingStress", ("Driving stress σ", "Rammspannung σ"), |r| r.driving_stress),
    from_zero("embeddedLength", ("Embedded length", "Einbindelänge"), |r| r.embedded_length),
    from_zero("shaftPerimeter", ("Shaft perimeter", "Mantelumfang"), |r| r.shaft_perimeter),
    from_zero("designLife", ("Design life", "Nutzungsdauer"), |r| r.design_life),
    from_zero("wallThickness", ("Sheet pile thickness t", "Spundwandstärke t"), |r| r.wall_thickness),
    from_zero("interlockBendingFactor", ("Interlock factor β_B", "Schlossbeiwert β_B"), |r| r.interlock_bending_factor),
    from_zero("interlockStiffnessFactor", ("Interlock factor β_D", "Schlossbeiwert β_D"), |r| r.interlock_stiffness_factor),
    from_zero("sectionModulus", ("Elastic section modulus W_el", "Elastisches Widerstandsmoment W_el"), |r| r.section_modulus),
    from_zero("shearArea", ("Shear area A_v", "Schubfläche A_v"), |r| r.shear_area),
    from_zero("designMoment", ("Design moment M_Ed", "Bemessungsmoment M_Ed"), |r| r.design_moment),
    from_zero("designShear", ("Design shear V_Ed", "Bemessungsquerkraft V_Ed"), |r| r.design_shear),
    from_zero("interlockShear", ("Interlock shear V_L,Ed", "Schlossschub V_L,Ed"), |r| r.interlock_shear),
];

const CRANE_RUNWAY: &[Bound<CraneRunway>] = &[
    from_zero("wheelContactLength", ("Wheel contact length", "Radaufstandslänge"), |r| r.wheel_contact_length),
    from_zero("dispersion", ("Load dispersion length", "Lastausbreitungslänge"), |r| r.dispersion),
    above_zero("webThickness", ("Web thickness t_w", "Stegdicke t_w"), |r| r.web_thickness),
    above_zero("fy", ("Yield strength f_y", "Streckgrenze f_y"), |r| r.fy),
    above_zero("phi", ("Dynamic factor φ", "Dynamischer Faktor φ"), |r| r.phi),
    from_zero("maxWheelLoad", ("Maximum wheel load Q_r,max", "Maximale Radlast Q_r,max"), |r| r.max_wheel_load),
    from_zero("loadFactor", ("Load factor γ_Q", "Lastbeiwert γ_Q"), |r| r.load_factor),
    from_zero("railInertia", ("Rail second moment I_r", "Schienen-Flächenmoment I_r"), |r| r.rail_inertia),
    from_zero("flangeEffectiveWidth", ("Flange effective width b_eff", "Wirksame Gurtbreite b_eff"), |r| r.flange_effective_width),
    from_zero("flangeThickness", ("Flange thickness t_f", "Gurtdicke t_f"), |r| r.flange_thickness),
    from_zero("wheelEccentricity", ("Wheel eccentricity e", "Radlastausmitte e"), |r| r.wheel_eccentricity),
    from_zero("torsionConstant", ("Torsion constant I_T", "Torsionsflächenmoment I_T"), |r| r.torsion_constant),
    from_zero("railRadius", ("Wheel radius r", "Laufradradius r"), |r| r.rail_radius),
    from_zero("railContactWidth", ("Rail contact width b", "Schienenkopfbreite b"), |r| r.rail_contact_width),
    from_zero("craneNu", ("Spectrum factor ν", "Spektrumsbeiwert ν"), |r| r.crane_nu),
    from_zero("craneKq", ("Load spectrum factor k_Q", "Lastkollektivbeiwert k_Q"), |r| r.crane_kq),
    from_zero("damageExponent", ("S-N exponent m", "Wöhlerlinienexponent m"), |r| r.damage_exponent),
    from_zero("stressRange", ("Stress range Δσ", "Spannungsschwingbreite Δσ"), |r| r.stress_range),
    from_zero("detailCategoryStress", ("Detail category Δσ_C", "Kerbfall Δσ_C"), |r| r.detail_category_stress),
    from_zero("fatiguePhi", ("Fatigue dynamic factor Φ_fat", "Dynamikfaktor Ermüdung Φ_fat"), |r| r.fatigue_phi),
];

const STOREY: &[Bound<Storey>] = &[
    above_zero("height", ("Storey height h", "Geschosshöhe h"), |r| r.height),
    above_zero("verticalLoad", ("Total vertical load V_Ed", "Gesamte Vertikallast V_Ed"), |r| r.vertical_load),
    above_zero("horizontalLoad", ("Horizontal load H_Ed (fictitious)", "Horizontallast H_Ed (Ersatzlast)"), |r| r.horizontal_load),
    above_zero("drift", ("Horizontal drift δ_H,Ed", "Horizontale Kopfverschiebung δ_H,Ed"), |r| r.drift),
    above_zero("buildingHeight", ("Structure height h", "Bauwerkshöhe h"), |r| r.building_height),
    from_zero("bracingLoad", ("Sum of axial forces ΣN_Ed (bracing)", "Summe der Normalkräfte ΣN_Ed (Aussteifung)"), |r| r.bracing_load),
    from_zero("bracingLength", ("Bracing length L", "Aussteifungslänge L"), |r| r.bracing_length),
    from_zero("bracingDeflection", ("Bracing in-plane deflection δ_q", "Auslenkung der Aussteifung δ_q"), |r| r.bracing_deflection),
];

const RESTRAINT: &[Bound<Restraint>] = &[
    from_zero("intermediatePosition", ("Intermediate lateral support at x (0 = none)", "Zwischenlagerung bei x (0 = keine)"), |r| r.intermediate_position),
    from_zero("torsionalSpring", ("Continuous torsional spring c_θ", "Kontinuierliche Drehbettung c_θ"), |r| r.torsional_spring),
    from_zero("lateralSpringPosition", ("Lateral spring at x (0 = none)", "Seitliche Feder bei x (0 = keine)"), |r| r.lateral_spring_position),
    from_zero("lateralSpringStiffness", ("Lateral spring stiffness k", "Federsteifigkeit k"), |r| r.lateral_spring_stiffness),
    from_zero("designMoment", ("Maximum design moment M_y,Ed", "Maximales Bemessungsmoment M_y,Ed"), |r| r.design_moment),
    from_zero("hingeToRestraint", ("Plastic hinge to next restraint (0 = none)", "Fließgelenk bis zur nächsten Halterung (0 = keines)"), |r| r.hinge_to_restraint),
];

const BUILT_UP_MEMBER: &[Bound<BuiltUpMember>] = &[
    from_zero("chordArea", ("Chord area A_ch", "Gurtfläche A_ch"), |r| r.chord_area),
    from_zero("chordInertia", ("Chord second moment I_ch (in plane)", "Gurt-Flächenmoment I_ch (in der Ebene)"), |r| r.chord_inertia),
    from_zero("chordDistance", ("Chord distance h_0", "Gurtabstand h_0"), |r| r.chord_distance),
    from_zero("panelSpacing", ("Connection spacing a", "Abstand der Bindebleche a"), |r| r.panel_spacing),
    from_zero("battenInertia", ("Batten second moment I_b", "Bindeblech-Flächenmoment I_b"), |r| r.batten_inertia),
    from_zero("diagonalArea", ("Diagonal area A_d", "Diagonalenfläche A_d"), |r| r.diagonal_area),
    from_zero("diagonalLength", ("Diagonal length d", "Diagonalenlänge d"), |r| r.diagonal_length),
    from_zero("designAxial", ("Design axial force N_Ed", "Bemessungsnormalkraft N_Ed"), |r| r.design_axial),
    from_zero("designMoment", ("First-order moment M_Ed", "Moment nach Theorie I. Ordnung M_Ed"), |r| r.design_moment),
    from_zero("minRadius", ("Minimum radius of gyration i_min", "Kleinster Trägheitsradius i_min"), |r| r.min_radius),
    from_zero("chainSpacing", ("Connection spacing of closely spaced members", "Verbindungsabstand eng gestellter Stäbe"), |r| r.chain_spacing),
    from_zero("chordDepth", ("Chord outline depth h", "Konturhöhe h des Gurts"), |r| r.chord_depth),
    from_zero("chordWidth", ("Chord outline width b", "Konturbreite b des Gurts"), |r| r.chord_width),
    from_zero("chordFlangeThickness", ("Chord outline flange thickness t_f (wall thickness of hollow sections)", "Flanschdicke t_f der Gurtkontur (Wanddicke bei Hohlprofilen)"), |r| r.chord_flange_thickness),
    from_zero("chordWebThickness", ("Chord outline web thickness t_w", "Stegdicke t_w der Gurtkontur"), |r| r.chord_web_thickness),
];

const WELD_GROUP: &[Bound<WeldGroup>] = &[
    from_zero("throat", ("Throat thickness a", "Nahtdicke a"), |r| r.throat),
    from_zero("width", ("Group width b", "Gruppenbreite b"), |r| r.width),
    from_zero("depth", ("Group depth d", "Gruppentiefe d"), |r| r.depth),
    from_zero("steelFu", ("Ultimate strength f_u of the weaker part", "Zugfestigkeit f_u des schwächeren Teils"), |r| r.steel_fu),
    from_zero("betaW", ("Correlation factor β_w", "Korrelationsbeiwert β_w"), |r| r.beta_w),
];

const PARAMETRIC_SECTION: &[Bound<ParametricSection>] = &[
    above_zero("height", ("Height h (diameter d for CHS)", "Höhe h (Durchmesser d bei CHS)"), |r| r.height),
    from_zero("width", ("Width b", "Breite b"), |r| r.width),
    above_zero("webThickness", ("Web or wall thickness t_w", "Steg- oder Wanddicke t_w"), |r| r.web_thickness),
    from_zero("flangeThickness", ("Flange thickness t_f", "Flanschdicke t_f"), |r| r.flange_thickness),
    above_zero("tolerance", ("Tolerance against the section row (fillets)", "Toleranz gegen den Querschnitt (Ausrundungen)"), |r| r.tolerance),
];

const HOLLOW_JOINT: &[Bound<HollowJoint>] = &[
    above_zero("chordWidth", ("Chord width b_0", "Gurtbreite b_0"), |r| r.chord_width),
    above_zero("chordHeight", ("Chord height h_0", "Gurthöhe h_0"), |r| r.chord_height),
    above_zero("chordThickness", ("Chord wall thickness t_0", "Gurtwanddicke t_0"), |r| r.chord_thickness),
    above_zero("chordFy", ("Chord yield strength f_y0", "Gurtstreckgrenze f_y0"), |r| r.chord_fy),
    above_zero("brace1Width", ("Brace 1 width b_1", "Streben-1-Breite b_1"), |r| r.brace1_width),
    above_zero("brace1Height", ("Brace 1 height h_1", "Streben-1-Höhe h_1"), |r| r.brace1_height),
    above_zero("brace1Thickness", ("Brace 1 wall thickness t_1", "Streben-1-Wanddicke t_1"), |r| r.brace1_thickness),
    above_zero("brace1Angle", ("Brace 1 angle θ_1", "Streben-1-Winkel θ_1"), |r| r.brace1_angle),
    above_zero("brace2Width", ("Brace 2 width b_2", "Streben-2-Breite b_2"), |r| r.brace2_width),
    above_zero("brace2Height", ("Brace 2 height h_2", "Streben-2-Höhe h_2"), |r| r.brace2_height),
    above_zero("brace2Thickness", ("Brace 2 wall thickness t_2", "Streben-2-Wanddicke t_2"), |r| r.brace2_thickness),
    above_zero("brace2Angle", ("Brace 2 angle θ_2", "Streben-2-Winkel θ_2"), |r| r.brace2_angle),
    above_zero("braceFy", ("Brace yield strength f_yi", "Strebenstreckgrenze f_yi"), |r| r.brace_fy),
];

const JOINT_ROW: &[Bound<JointRow>] = &[
    from_zero("lever", ("Lever arm h_r to the compression centre", "Hebelarm h_r zum Druckpunkt"), |r| r.lever),
    from_zero("boltToWeb", ("Bolt to web distance m", "Schraubenabstand zum Steg m"), |r| r.bolt_to_web),
    from_zero("edgeDistance", ("Edge distance e", "Randabstand e"), |r| r.edge_distance),
    from_zero("extensionToFlange", ("Extension bolt to flange m_x", "Überstand Schraube bis Flansch m_x"), |r| r.extension_to_flange),
    from_zero("extensionEdge", ("Extension edge distance e_x", "Überstand Randabstand e_x"), |r| r.extension_edge),
    from_zero("alphaFactor", ("Yield line factor α (Fig. 6.11)", "Fließgelenkfaktor α (Bild 6.11)"), |r| r.alpha_factor),
    from_zero("pitchToPrevious", ("Pitch p to the previous row", "Teilung p zur vorigen Reihe"), |r| r.pitch_to_previous),
    from_zero("boltDiameter", ("Bolt diameter d", "Schraubendurchmesser d"), |r| r.bolt_diameter),
    from_zero("boltStressArea", ("Bolt stress area A_s", "Schraubenspannungsquerschnitt A_s"), |r| r.bolt_stress_area),
    from_zero("gripLength", ("Grip length L_b", "Klemmlänge L_b"), |r| r.grip_length),
];

const JOINT_PLATE: &[Bound<JointPlate>] = &[
    from_zero("plateHeight", ("Plate height h_p (along the bolt line)", "Blechhöhe h_p (entlang der Schraubenlinie)"), |r| r.plate_height),
    from_zero("plateWidth", ("Plate width b_p", "Blechbreite b_p"), |r| r.plate_width),
    from_zero("plateThickness", ("Plate thickness t_p", "Blechdicke t_p"), |r| r.plate_thickness),
    from_zero("plateFy", ("Plate yield strength f_y,p", "Blechstreckgrenze f_y,p"), |r| r.plate_fy),
    from_zero("plateFu", ("Plate tensile strength f_u,p", "Zugfestigkeit des Blechs f_u,p"), |r| r.plate_fu),
    from_zero("boltDiameter", ("Bolt diameter d", "Schraubendurchmesser d"), |r| r.bolt_diameter),
    from_zero("holeDiameter", ("Hole diameter d_0", "Lochdurchmesser d_0"), |r| r.hole_diameter),
    from_zero("pitch", ("Pitch p_1", "Lochabstand p_1"), |r| r.pitch),
    from_zero("gauge", ("Gauge p_2", "Lochabstand quer p_2"), |r| r.gauge),
    from_zero("endDistance", ("End distance e_1", "Randabstand e_1"), |r| r.end_distance),
    from_zero("edgeDistance", ("Edge distance e_2", "Randabstand e_2"), |r| r.edge_distance),
    from_zero("eccentricity", ("Eccentricity z of the bolt line to the support", "Exzentrizität z der Schraubenlinie zum Auflager"), |r| r.eccentricity),
    from_zero("weldThroat", ("Weld throat thickness a", "Nahtdicke a"), |r| r.weld_throat),
    from_zero("weldFu", ("Weld reference tensile strength f_u", "Bezugs-Zugfestigkeit f_u der Naht"), |r| r.weld_fu),
    from_zero("weldBetaW", ("Correlation factor β_w (Table 4.1)", "Korrelationsbeiwert β_w (Tabelle 4.1)"), |r| r.weld_beta_w),
];

const FOUNDATION_BLOCK: &[Bound<FoundationBlock>] = &[
    above_zero("blockLength", ("Block length a_2 (along the plate length)", "Blocklänge a_2 (entlang der Plattenlänge)"), |r| r.block_length),
    above_zero("blockWidth", ("Block width b_2", "Blockbreite b_2"), |r| r.block_width),
    from_zero("blockDepth", ("Block depth h (load spread height)", "Blockhöhe h (Lastausbreitungshöhe)"), |r| r.block_depth),
    above_zero("concreteFck", ("Concrete characteristic strength f_ck", "Charakteristische Betondruckfestigkeit f_ck"), |r| r.concrete_fck),
    above_zero("groutFck", ("Grout characteristic strength", "Charakteristische Festigkeit des Vergussmörtels"), |r| r.grout_fck),
    from_zero("groutThickness", ("Grout thickness t_g", "Dicke des Vergussmörtels t_g"), |r| r.grout_thickness),
    from_zero("anchorDiameter", ("Anchor diameter d", "Ankerdurchmesser d"), |r| r.anchor_diameter),
    from_zero("anchorStressArea", ("Anchor stress area A_s", "Ankerspannungsquerschnitt A_s"), |r| r.anchor_stress_area),
    from_zero("anchorEmbedment", ("Anchor embedment depth h_ef", "Verankerungstiefe h_ef"), |r| r.anchor_embedment),
    from_zero("anchorEdgeDistance", ("Anchor edge distance to the block edge", "Randabstand der Anker zum Blockrand"), |r| r.anchor_edge_distance),
];

const FATIGUE_BAND: &[Bound<FatigueBand>] = &[
    from_zero("deltaSigma", ("Stress range Δσ_i", "Spannungsschwingbreite Δσ_i"), |r| r.delta_sigma),
    from_zero("cycles", ("Number of cycles n_i", "Lastspielzahl n_i"), |r| r.cycles),
];

const FRAME_ACTION: &[Bound<FrameAction>] = &[
    share("startRatio", ("Start along bar", "Beginn am Stab"), |r| r.start_ratio),
    share("endRatio", ("End along bar", "Ende am Stab"), |r| r.end_ratio),
];

const FATIGUE_STRESS: &[Bound<FatigueStress>] = &[
    from_zero("concentration", ("Stress concentration k_f", "Spannungskonzentration k_f"), |r| r.concentration),
    from_zero("thickness", ("Plate thickness t", "Blechdicke t"), |r| r.thickness),
    above_zero("cycles", ("Number of cycles", "Lastspielzahl"), |r| r.cycles),
];

const BUCKLING_LENGTH: &[Bound<BucklingLength>] = &[
    from_zero("columnStiffnessA", ("Node A: column stiffness sum", "Knoten A: Stützensteifigkeit"), |r| r.column_stiffness_a),
    from_zero("beamStiffnessA", ("Node A: beam stiffness sum", "Knoten A: Riegelsteifigkeit"), |r| r.beam_stiffness_a),
    from_zero("columnStiffnessB", ("Node B: column stiffness sum", "Knoten B: Stützensteifigkeit"), |r| r.column_stiffness_b),
    from_zero("beamStiffnessB", ("Node B: beam stiffness sum", "Knoten B: Riegelsteifigkeit"), |r| r.beam_stiffness_b),
];

const FORMING_GAIN: &[Bound<FormingGain>] = &[
    from_zero("ultimateStrength", ("Ultimate strength f_u", "Zugfestigkeit f_u"), |r| r.ultimate_strength),
    from_zero("grossArea", ("Gross area A_g", "Bruttoquerschnitt A_g"), |r| r.gross_area),
    from_zero("usedYield", ("Yield strength used f_y,used", "Angesetzte Streckgrenze f_y,used"), |r| r.used_yield),
];

const MATERIAL_DUCTILITY: &[Bound<MaterialDuctility>] = &[
    above_zero("elongation", ("Elongation at failure", "Bruchdehnung"), |r| r.elongation),
    above_zero("ultimateStrain", ("Ultimate strain eps_u", "Gleichmaßdehnung eps_u"), |r| r.ultimate_strain),
];

const FASTENED_JOINT: &[Bound<FastenedJoint>] = &[
    above_zero("diameter", ("Fastener diameter d", "Durchmesser d"), |r| r.diameter),
    from_zero("washerDiameter", ("Washer or head diameter d_w", "Scheiben- oder Kopfdurchmesser d_w"), |r| r.washer_diameter),
    above_zero("headThickness", ("Sheet thickness t_1", "Blechdicke t_1"), |r| r.head_thickness),
    above_zero("baseThickness", ("Sheet thickness t_2", "Blechdicke t_2"), |r| r.base_thickness),
    above_zero("headStrength", ("Ultimate strength f_u,1", "Zugfestigkeit f_u,1"), |r| r.head_strength),
    above_zero("baseStrength", ("Ultimate strength f_u,2", "Zugfestigkeit f_u,2"), |r| r.base_strength),
    from_zero("endDistance", ("End distance e_1", "Randabstand e_1"), |r| r.end_distance),
    from_zero("edgeDistance", ("Edge distance e_2", "Randabstand e_2"), |r| r.edge_distance),
    from_zero("pitch", ("Pitch p_1", "Lochabstand p_1"), |r| r.pitch),
    from_zero("gauge", ("Gauge p_2", "Rissabstand p_2"), |r| r.gauge),
    from_zero("sheetWidth", ("Sheet width b", "Blechbreite b"), |r| r.sheet_width),
    from_zero("shearResistance", ("Fastener shear resistance F_v,Rd", "Abscherwiderstand F_v,Rd"), |r| r.shear_resistance),
];

/// 📇️ Every bound the checks enforce, by schema definition.
pub fn declared_bounds() -> Vec<DeclaredBound> {
    fn of<T>(definition: &'static str, bounds: &[Bound<T>]) -> Vec<DeclaredBound> {
        bounds.iter().map(|b| DeclaredBound { definition, field: b.field, name: b.name, positive: b.positive, maximum: b.maximum }).collect()
    }
    [
        of("SteelMaterial", STEEL_MATERIAL),
        of("SteelSection", STEEL_SECTION),
        of("SteelMember", STEEL_MEMBER),
        of("SteelJoint", STEEL_JOINT),
        of("FireExposure", FIRE_EXPOSURE),
        of("ColdFormedMember", COLD_FORMED_MEMBER),
        of("PlatedPanel", PLATED_PANEL),
        of("SiloShell", SILO_SHELL),
        of("TensionComponent", TENSION_COMPONENT),
        of("BridgeFatigue", BRIDGE_FATIGUE),
        of("TowerLeg", TOWER_LEG),
        of("SteelPile", STEEL_PILE),
        of("CraneRunway", CRANE_RUNWAY),
        of("Storey", STOREY),
        of("Restraint", RESTRAINT),
        of("BuiltUpMember", BUILT_UP_MEMBER),
        of("WeldGroup", WELD_GROUP),
        of("ParametricSection", PARAMETRIC_SECTION),
        of("HollowJoint", HOLLOW_JOINT),
        of("JointRow", JOINT_ROW),
        of("JointPlate", JOINT_PLATE),
        of("FoundationBlock", FOUNDATION_BLOCK),
        of("FatigueBand", FATIGUE_BAND),
        of("FrameAction", FRAME_ACTION),
        of("FatigueStress", FATIGUE_STRESS),
        of("BucklingLength", BUCKLING_LENGTH),
        of("FormingGain", FORMING_GAIN),
        of("MaterialDuctility", MATERIAL_DUCTILITY),
        of("FastenedJoint", FASTENED_JOINT),
    ]
    .concat()
}

/// 🚫️ One entry of a row that no check can use: the fields it concerns with their names, the rule it breaks and the check that reports it.
pub struct Violation {
    suffix: String,
    collection: &'static str,
    row: String,
    /// 🏷️ Path, English and German name of every field concerned; the first one is the subject.
    pub fields: Vec<(String, &'static str, &'static str)>,
    title: (String, String),
    explanation: (String, String),
    action: (String, String),
}

/// 🚫️ Appends one failed check for every number outside its bound and every impossible shape; runs after the input domain.
pub(super) fn push_input_bounds(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    for found in violations_of(document, &|_, _| true) {
        let named = |path: &str| report.checks.iter().any(|c| c.id.starts_with("en1993.input.") && c.status == CheckStatus::Fail && c.remedies.iter().any(|r| r.target.path == path));
        if found.fields.iter().all(|(path, ..)| named(path)) {
            continue;
        }
        let subject = |(path, en, de): &(String, &'static str, &'static str)| SubjectRef::new(&found.row, path.clone(), loc(en, de));
        let check = CheckResult::assess(format!("en1993.input.{}.{}.{}", found.collection, found.row, found.suffix), "DIN EN 1993-1-1", ClauseId::new("EN 1993", "§1", "input"), subject(&found.fields[0]), loc(&found.title.0, &found.title.1))
            .annex(annex)
            .explanation(loc(&found.explanation.0, &found.explanation.1))
            .status(CheckStatus::Fail);
        report.push(found.fields.iter().fold(check, |check, field| check.remedy(Remedy::advisory(subject(field), loc(&found.action.0, &found.action.1)))).build());
    }
    document.sections.iter().for_each(|section| {
        compare_area(report, annex, section);
        compare_section_values(report, annex, section);
    });
}

/// 📐️ The deviation of the entered area from the area of the plates beyond which a section is questioned; a limit of this program. Every section of the catalogue and of the examples stays below 0.5 %.
pub const AREA_DEVIATION: f64 = 0.05;

/// 📐️ The smallest and the largest area (m²) the dimensions of a section allow: exact for I sections with their fillets and for circular tubes, between sharp and strongly rounded corners for rectangular tubes, with and without the root fillet for angles; `None` for dimensions that give no section.
pub fn area_of_dimensions(s: &SteelSection) -> Option<(f64, f64)> {
    let mut faults = Vec::new();
    impossible_section(&mut faults, s);
    if !faults.is_empty() || ![s.h, s.b, s.tw, s.tf].iter().all(|v| v.is_finite() && *v > 0.0) || !(s.r.is_finite() && s.r >= 0.0) {
        return None;
    }
    let (t, corner) = (s.tf.max(s.tw), 4.0 - std::f64::consts::PI);
    Some(match s.kind {
        SectionKind::RolledI | SectionKind::WeldedI => {
            let area = 2.0 * s.b * s.tf + (s.h - 2.0 * s.tf) * s.tw + corner * s.r * s.r;
            (area, area)
        }
        SectionKind::Hss => {
            let sharp = 2.0 * t * (s.h + s.b - 2.0 * t);
            (sharp - corner * 5.0 * t * t, sharp)
        }
        SectionKind::Chs => {
            let area = std::f64::consts::PI * (s.h - t) * t;
            (area, area)
        }
        SectionKind::Angle => {
            let legs = t * (s.h + s.b - t);
            (legs, legs + corner / 4.0 * s.r * s.r)
        }
    })
}

/// 📐️ Questions a section whose entered area contradicts its plates: a plate thickness with a slipped comma can still fit into the outline.
fn compare_area(report: &mut CheckReport, annex: AnnexChoice, s: &SteelSection) {
    let Some((least, most)) = area_of_dimensions(s).filter(|_| s.area.is_finite() && s.area > 0.0) else { return };
    if s.area >= least * (1.0 - AREA_DEVIATION) && s.area <= most * (1.0 + AREA_DEVIATION) {
        return;
    }
    let plates = if s.area < least { least } else { most };
    let deviation = (s.area / plates - 1.0) * 100.0;
    let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
    let subject = |leaf: &str, en: &str, de: &str| SubjectRef::new(&s.id, format!("sections[id={}].{leaf}", s.id), loc(en, de));
    let remedy = |leaf: &str, en: &str, de: &str| Remedy::advisory(subject(leaf, en, de), loc(&format!("Compare with the section table and correct if wrong: {en}."), &format!("Mit der Profiltabelle vergleichen und bei Fehler berichtigen: {de}.")));
    report.push(
        CheckResult::assess(format!("en1993.input.sections.{}.area", s.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993", "§1", "input"), subject("area", "Cross-sectional area A", "Querschnittsfläche A"), loc("Area does not match the dimensions", "Fläche passt nicht zu den Abmessungen"))
            .annex(annex)
            .explanation(loc(
                &format!("The entered area is {:.1} cm², the plates h, b, t_w, t_f and r give {:.1} cm² ({deviation:+.1} %). One of the entries is probably wrong; the checks use the smaller area.", s.area * 1e4, plates * 1e4),
                &format!("Eingegeben ist die Fläche {} cm², aus h, b, t_w, t_f und r ergeben sich {} cm² ({} %). Vermutlich ist eine der Eingaben falsch; die Nachweise verwenden die kleinere Fläche.", german(s.area * 1e4), german(plates * 1e4), semio_s_plugin_norm_compliance::german_number(format_args!("{deviation:+.1}"))),
            ))
            .status(CheckStatus::Warning)
            .remedy(remedy("area", "Cross-sectional area A", "Querschnittsfläche A"))
            .remedy(remedy("tf", "Flange thickness t_f", "Flanschdicke t_f"))
            .remedy(remedy("tw", "Web thickness t_w", "Stegdicke t_w"))
            .build(),
    );
}

/// 🏷️ A section value: its field, its English and German name, the unit it is shown in with the factor from SI, the entered value and the value of the plates.
pub type SectionValue = (&'static str, &'static str, &'static str, &'static str, f64, f64, f64);

/// 📐️ The largest section values the dimensions allow, as `(field, English, German, unit, factor, entered, from the plates)`: I sections with their fillets, tubes with sharp corners; nothing for angles, whose principal axes the entries mix, and for sections that cannot be built. I_t of I sections with the fillets by El Darwish and Johnston (from memory; within 0.6 % of the catalogue). A_v,z of rolled sections has a check of its own (6.2.6(3)).
pub fn section_values_of_dimensions(s: &SteelSection) -> Vec<SectionValue> {
    if area_of_dimensions(s).is_none() || s.kind == SectionKind::Angle {
        return Vec::new();
    }
    let (h, b, tw, tf, r, pi) = (s.h, s.b, s.tw, s.tf, s.r, std::f64::consts::PI);
    let t = tf.max(tw);
    let [iy, iz, w_y, w_z] = match s.kind {
        SectionKind::RolledI | SectionKind::WeldedI => {
            let hw = h - 2.0 * tf;
            let fillet = (1.0 - pi / 4.0) * r * r;
            let centre = (10.0 - 3.0 * pi) / (12.0 - 3.0 * pi) * r;
            let own = (1.0 / 3.0 - pi / 16.0 - 1.0 / (9.0 * (4.0 - pi))) * r.powi(4);
            let (z, y) = (hw / 2.0 - centre, tw / 2.0 + centre);
            [
                (b * h.powi(3) - (b - tw) * hw.powi(3)) / 12.0 + 4.0 * (own + fillet * z * z),
                (2.0 * tf * b.powi(3) + hw * tw.powi(3)) / 12.0 + 4.0 * (own + fillet * y * y),
                b * tf * (h - tf) + tw * hw * hw / 4.0 + 4.0 * fillet * z,
                tf * b * b / 2.0 + hw * tw * tw / 4.0 + 4.0 * fillet * y,
            ]
        }
        SectionKind::Hss => {
            let (hi, bi) = (h - 2.0 * t, b - 2.0 * t);
            [(b * h.powi(3) - bi * hi.powi(3)) / 12.0, (h * b.powi(3) - hi * bi.powi(3)) / 12.0, (b * h * h - bi * hi * hi) / 4.0, (h * b * b - hi * bi * bi) / 4.0]
        }
        _ => {
            let inner = h - 2.0 * t;
            let (i, w) = (pi * (h.powi(4) - inner.powi(4)) / 64.0, (h.powi(3) - inner.powi(3)) / 6.0);
            [i, i, w, w]
        }
    };
    let width = if s.kind == SectionKind::Chs { h } else { b };
    let mut values = vec![
        ("iy", "second moment of area I_y", "Flächenmoment I_y", "cm⁴", 1e8, s.iy, iy),
        ("iz", "second moment of area I_z", "Flächenmoment I_z", "cm⁴", 1e8, s.iz, iz),
        ("wElY", "elastic modulus W_el,y", "elastisches Widerstandsmoment W_el,y", "cm³", 1e6, s.w_el_y, 2.0 * iy / h),
        ("wElZ", "elastic modulus W_el,z", "elastisches Widerstandsmoment W_el,z", "cm³", 1e6, s.w_el_z, 2.0 * iz / width),
        ("wPlY", "plastic modulus W_pl,y", "plastisches Widerstandsmoment W_pl,y", "cm³", 1e6, s.w_pl_y, w_y),
        ("wPlZ", "plastic modulus W_pl,z", "plastisches Widerstandsmoment W_pl,z", "cm³", 1e6, s.w_pl_z, w_z),
    ];
    let (hw, area) = (h - 2.0 * tf, area_of_dimensions(s).map_or(0.0, |(_, most)| most));
    let (twist, shear_z, shear_y) = match s.kind {
        SectionKind::RolledI | SectionKind::WeldedI => {
            let share = -0.042 + 0.2204 * tw / tf + 0.1355 * r / tf - 0.0865 * r * tw / (tf * tf) - 0.0725 * (tw / tf).powi(2);
            let core = ((tf + r).powi(2) + (r + tw / 4.0) * tw) / (2.0 * r + tf);
            let twist = 2.0 / 3.0 * b * tf.powi(3) * (1.0 - 0.63 * tf / b) + hw * tw.powi(3) / 3.0 + 2.0 * share * core.powi(4);
            (twist, 1.2 * hw * tw, 2.0 * b * tf)
        }
        SectionKind::Hss => {
            let (deep, wide) = (h - t, b - t);
            (2.0 * t * (deep * wide).powi(2) / (deep + wide), area * h / (h + b), area * b / (h + b))
        }
        _ => (2.0 * iy, 2.0 * area / pi, 2.0 * area / pi),
    };
    values.push(("it", "torsion constant I_t", "Torsionsflächenmoment I_t", "cm⁴", 1e8, s.it, twist));
    if s.kind != SectionKind::RolledI {
        values.push(("shearAreaZ", "shear area A_v,z", "Schubfläche A_v,z", "cm²", 1e4, s.shear_area_z, shear_z));
    }
    values.push(("shearAreaY", "shear area A_v,y", "Schubfläche A_v,y", "cm²", 1e4, s.shear_area_y, shear_y));
    if part_1_1::is_i_section(s.kind) {
        values.push(("iw", "warping constant I_w", "Wölbflächenmoment I_w", "cm⁶", 1e12, s.iw, iz * (h - tf).powi(2) / 4.0));
    }
    values
}

/// 📐️ The entered section values that are clearly larger than the dimensions allow.
pub fn larger_section_values(s: &SteelSection) -> Vec<SectionValue> {
    section_values_of_dimensions(s).into_iter().filter(|(.., entered, plates)| entered.is_finite() && *plates > 0.0 && *entered > plates * (1.0 + AREA_DEVIATION)).collect()
}

/// 📐️ Leaves the section open when an entered value is clearly larger than its dimensions allow, as after a change of the height or the flange alone; the checks then use the smaller value (see [`super::governing_dimensions`]).
fn compare_section_values(report: &mut CheckReport, annex: AnnexChoice, s: &SteelSection) {
    let larger = larger_section_values(s);
    let Some((leaf, en, de, ..)) = larger.first().copied() else { return };
    let subject = |leaf: &str, en: &str, de: &str| SubjectRef::new(&s.id, format!("sections[id={}].{leaf}", s.id), loc(en, de));
    let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
    let list = |shown: &dyn Fn(f64) -> String, name: fn(&SectionValue) -> &'static str, instead: &str| larger.iter().map(|value| format!("{} {} {} {instead} {}", name(value), shown(value.5 * value.4), value.3, shown(value.6 * value.4))).collect::<Vec<_>>().join("; ");
    let check = CheckResult::assess(format!("en1993.input.sections.{}.values", s.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993", "§1", "input"), subject(leaf, en, de), loc("Section values larger than the dimensions allow", "Querschnittswerte größer als die Abmessungen erlauben"))
        .annex(annex)
        .explanation(loc(
            &format!("Entered instead of calculated from h, b, t_w, t_f and r: {}. The checks use the smaller values until both agree.", list(&|v| format!("{v:.1}"), |v| v.1, "instead of")),
            &format!("Eingegeben statt aus h, b, t_w, t_f und r berechnet: {}. Bis beides übereinstimmt, verwenden die Nachweise die kleineren Werte.", list(&german, |v| v.2, "statt")),
        ))
        .status(CheckStatus::UnverifiedBasis);
    report.push(larger.iter().fold(check, |check, (leaf, en, de, ..)| check.remedy(Remedy::advisory(subject(leaf, en, de), loc(&format!("Compare with the section table and correct if wrong: {en}."), &format!("Mit der Profiltabelle vergleichen und bei Fehler berichtigen: {de}."))))).build());
}

/// 🚫️ Every unusable entry of the rows `wanted(collection, id)` admits.
pub fn violations_of(document: &En1993Snapshot, wanted: &dyn Fn(&str, &str) -> bool) -> Vec<Violation> {
    let mut found = Vec::new();
    let out = &mut found;
    each(out, wanted, "materials", STEEL_MATERIAL, &document.materials, |r| &r.id);
    each(out, wanted, "sections", STEEL_SECTION, &document.sections, |r| &r.id);
    each(out, wanted, "members", STEEL_MEMBER, &document.members, |r| &r.id);
    each(out, wanted, "joints", STEEL_JOINT, &document.joints, |r| &r.id);
    for detail in document.fatigue_details.iter().filter(|detail| wanted("fatigueDetails", &detail.id)) {
        for band in &detail.spectrum {
            violations(out, "fatigueDetails", &detail.id, &format!("spectrum[id={}].", band.id), FATIGUE_BAND, band);
        }
    }
    each(out, wanted, "fireExposures", FIRE_EXPOSURE, &document.fire_exposures, |r| &r.id);
    each(out, wanted, "coldFormedMembers", COLD_FORMED_MEMBER, &document.cold_formed_members, |r| &r.id);
    each(out, wanted, "platedPanels", PLATED_PANEL, &document.plated_panels, |r| &r.id);
    each(out, wanted, "siloShells", SILO_SHELL, &document.silo_shells, |r| &r.id);
    each(out, wanted, "tensionComponents", TENSION_COMPONENT, &document.tension_components, |r| &r.id);
    each(out, wanted, "bridgeFatigue", BRIDGE_FATIGUE, &document.bridge_fatigue, |r| &r.id);
    each(out, wanted, "towerLegs", TOWER_LEG, &document.tower_legs, |r| &r.id);
    each(out, wanted, "piles", STEEL_PILE, &document.piles, |r| &r.id);
    each(out, wanted, "craneRunways", CRANE_RUNWAY, &document.crane_runways, |r| &r.id);
    each(out, wanted, "storeys", STOREY, &document.storeys, |r| &r.id);
    each(out, wanted, "restraints", RESTRAINT, &document.restraints, |r| &r.id);
    each(out, wanted, "builtUpMembers", BUILT_UP_MEMBER, &document.built_up_members, |r| &r.id);
    each(out, wanted, "weldGroups", WELD_GROUP, &document.weld_groups, |r| &r.id);
    each(out, wanted, "parametricSections", PARAMETRIC_SECTION, &document.parametric_sections, |r| &r.id);
    each(out, wanted, "hollowJoints", HOLLOW_JOINT, &document.hollow_joints, |r| &r.id);
    each(out, wanted, "jointRows", JOINT_ROW, &document.joint_rows, |r| &r.id);
    each(out, wanted, "jointPlates", JOINT_PLATE, &document.joint_plates, |r| &r.id);
    each(out, wanted, "foundationBlocks", FOUNDATION_BLOCK, &document.foundation_blocks, |r| &r.id);
    each(out, wanted, "frameActions", FRAME_ACTION, &document.frame_actions, |r| &r.id);
    each(out, wanted, "fatigueStresses", FATIGUE_STRESS, &document.fatigue_stresses, |r| &r.id);
    each(out, wanted, "bucklingLengths", BUCKLING_LENGTH, &document.buckling_lengths, |r| &r.id);
    each(out, wanted, "formingGains", FORMING_GAIN, &document.forming_gains, |r| &r.id);
    each(out, wanted, "materialDuctility", MATERIAL_DUCTILITY, &document.material_ductility, |r| &r.id);
    each(out, wanted, "fastenedJoints", FASTENED_JOINT, &document.fastened_joints, |r| &r.id);
    for section in document.sections.iter().filter(|r| wanted("sections", &r.id)) {
        impossible_section(out, section);
    }
    found
}

fn each<T>(out: &mut Vec<Violation>, wanted: &dyn Fn(&str, &str) -> bool, collection: &'static str, bounds: &[Bound<T>], rows: &[T], id: fn(&T) -> &String) {
    for row in rows.iter().filter(|row| wanted(collection, id(row))) {
        violations(out, collection, id(row), "", bounds, row);
    }
}

fn violations<T>(out: &mut Vec<Violation>, collection: &'static str, id: &str, at: &str, bounds: &[Bound<T>], row: &T) {
    for bound in bounds {
        let value = (bound.read)(row);
        if bound.holds(value) {
            continue;
        }
        let (field, name, rule) = (bound.field, bound.name, bound.rule());
        out.push(Violation {
            suffix: format!("bound.{at}{field}"),
            collection,
            row: id.to_owned(),
            fields: vec![(format!("{collection}[id={id}].{at}{field}"), name.0, name.1)],
            title: (format!("Input out of range: {}", name.0), format!("Eingabe außerhalb des zulässigen Bereichs: {}", name.1)),
            explanation: (
                format!("{} {}, but {value} is entered; the checks that read it are not valid.", name.0, rule.0),
                format!("{} {}, aber {} ist eingegeben; die Nachweise, die den Wert lesen, sind nicht gültig.", name.1, rule.1, semio_s_plugin_norm_compliance::german_number(value)),
            ),
            action: (format!("Correct the input. {} {}.", name.0, rule.0), format!("Eingabe korrigieren. {} {}.", name.1, rule.1)),
        });
    }
}

/// 📐️ A section whose plates do not fit into its outline: two flanges with their fillets as deep as the section, a web with its fillets as wide as the flange, a hollow section without a hollow or a leg as thick as it is wide.
fn impossible_section(out: &mut Vec<Violation>, s: &SteelSection) {
    let wall = s.tf.max(s.tw);
    if !([s.h, s.b, s.tw, s.tf].iter().all(|v| v.is_finite() && *v > 0.0) && s.r.is_finite() && s.r >= 0.0) {
        return;
    }
    let (depth, width) = match s.kind {
        SectionKind::RolledI | SectionKind::WeldedI => (2.0 * (s.tf + s.r), s.tw + 2.0 * s.r),
        SectionKind::Hss => (2.0 * wall, 2.0 * wall),
        SectionKind::Chs => (2.0 * wall, 0.0),
        SectionKind::Angle => (wall, wall),
    };
    let field = |leaf: &str, en: &'static str, de: &'static str| (format!("sections[id={}].{leaf}", s.id), en, de);
    let rounded = matches!(s.kind, SectionKind::RolledI | SectionKind::WeldedI) && s.r > 0.0;
    let fillet = || rounded.then(|| field("r", "Root radius r", "Ausrundungsradius r"));
    let (flange, web) = (field("tf", "Flange thickness t_f", "Flanschdicke t_f"), field("tw", "Web thickness t_w", "Stegdicke t_w"));
    let single = !matches!(s.kind, SectionKind::RolledI | SectionKind::WeldedI);
    let depths = [Some(flange.clone()), single.then(|| web.clone()), Some(field("h", "Section depth h", "Querschnittshöhe h")), fillet()];
    let widths = [Some(web), single.then_some(flange), Some(field("b", "Flange width b", "Flanschbreite b")), fillet()];
    for (suffix, needed, outline, fields, en, de) in [("shape.depth", depth, s.h, depths, "depth h", "Höhe h"), ("shape.width", width, s.b, widths, "width b", "Breite b")] {
        if needed < outline {
            continue;
        }
        let mm = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value * 1e3));
        out.push(Violation {
            suffix: suffix.to_owned(),
            collection: "sections",
            row: s.id.clone(),
            fields: fields.into_iter().flatten().collect(),
            title: ("Impossible section shape".to_owned(), "Unmögliche Querschnittsform".to_owned()),
            explanation: (
                format!("The plates with their fillets need {:.1} mm, but the {en} is only {:.1} mm; the checks of this section are not valid.", needed * 1e3, outline * 1e3),
                format!("Die Bleche mit ihren Ausrundungen brauchen {} mm, die {de} beträgt aber nur {} mm; die Nachweise dieses Querschnitts sind nicht gültig.", mm(needed), mm(outline)),
            ),
            action: (format!("Correct the plate thickness or the {en}."), format!("Blechdicke oder {de} korrigieren.")),
        });
    }
}
