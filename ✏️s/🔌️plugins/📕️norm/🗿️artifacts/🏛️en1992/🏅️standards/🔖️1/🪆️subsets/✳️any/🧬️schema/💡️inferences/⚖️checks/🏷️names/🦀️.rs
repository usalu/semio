//! 🏷️ Names of the document fields and rows in the texts of the checks and the scene: the labels of the editor without closing remarks such as "(0 = not given)", so that no sentence shows a stored field name. A law compares them with the editor. See [`super`].

use super::l;
use semio_s_plugin_norm_compliance::LocalizedCopy;

/// 🏷️ The path of every field a text can name, with `[]` for the rows of a list, and its label in English and German.
pub const FIELDS: &[(&str, &str, &str)] = &[
    ("annex", "National annex", "Nationaler Anhang"),
    ("reliabilityClass", "Reliability class RC", "Zuverlässigkeitsklasse RC"),
    ("designWorkingLifeYears", "Design working life", "Geplante Nutzungsdauer"),
    ("deltaCDev", "Cover allowance Δc_dev", "Vorhaltemaß Δc_dev"),
    ("cementType", "Cement type class", "Zementart-Klasse"),
    ("concreteGrades", "Concrete grades", "Betonfestigkeitsklassen"),
    ("concreteGrades[].fCk", "Characteristic strength f_ck", "Charakteristische Festigkeit f_ck"),
    ("reinforcementGrades", "Reinforcing steel grades", "Betonstahlgüten"),
    ("reinforcementGrades[].fYk", "Yield strength f_yk", "Streckgrenze f_yk"),
    ("reinforcementGrades[].eS", "Modulus E_s", "Elastizitätsmodul E_s"),
    ("reinforcementGrades[].ductility", "Ductility class", "Duktilitätsklasse"),
    ("reinforcementGrades[].k", "Ductility ratio k=f_t/f_yk", "Duktilitätsverhältnis k=f_t/f_yk"),
    ("reinforcementGrades[].epsUk", "Ultimate strain ε_uk", "Bruchdehnung ε_uk"),
    ("prestressSteels", "Prestressing steels", "Spannstähle"),
    ("prestressSteels[].fPk", "Tensile strength f_pk", "Zugfestigkeit f_pk"),
    ("prestressSteels[].fP01k", "0.1% proof stress f_p0,1k", "0,1%-Dehngrenze f_p0,1k"),
    ("members", "Members", "Bauteile"),
    ("members[].kind", "Member kind", "Bauteilart"),
    ("members[].concreteGradeId", "Concrete grade", "Betonklasse"),
    ("members[].reinforcementGradeId", "Reinforcement grade", "Betonstahlgüte"),
    ("members[].prestressSteelId", "Prestressing steel", "Spannstahl"),
    ("members[].exposure", "Exposure class", "Expositionsklasse"),
    ("members[].width", "Width b", "Breite b"),
    ("members[].height", "Height h", "Höhe h"),
    ("members[].effectiveDepth", "Effective depth d", "Statische Nutzhöhe d"),
    ("members[].cover", "Concrete cover c", "Betondeckung c"),
    ("members[].span", "Span l", "Spannweite l"),
    ("members[].support", "Support condition", "Lagerungsbedingung"),
    ("members[].bucklingLength", "Buckling length l_0", "Knicklänge l_0"),
    ("members[].longitudinal", "Longitudinal bars", "Längsbewehrung"),
    ("members[].longitudinal[].diameter", "Bar diameter Ø", "Stabdurchmesser Ø"),
    ("members[].longitudinal[].count", "Bar count", "Stabanzahl"),
    ("members[].longitudinal[].position", "Layer position", "Lage"),
    ("members[].longitudinal[].anchorageLength", "Anchorage length l_bd", "Verankerungslänge l_bd"),
    ("members[].longitudinal[].lapLength", "Lap length l_0", "Übergreifungslänge l_0"),
    ("members[].longitudinal[].bondCondition", "Bond condition", "Verbundbedingung"),
    ("members[].longitudinal[].aggregateSize", "Max. aggregate size", "Größtkorndurchmesser"),
    ("members[].longitudinal[].lapShare", "Lapped share of bars", "Gestoßener Anteil der Stäbe"),
    ("members[].stirrups", "Stirrups", "Bügel"),
    ("members[].stirrups.diameter", "Stirrup diameter", "Bügeldurchmesser"),
    ("members[].stirrups.spacing", "Stirrup spacing s", "Bügelabstand s"),
    ("members[].stirrups.legs", "Stirrup legs", "Bügelschenkel"),
    ("members[].punching", "Punching", "Durchstanzen"),
    ("members[].punching.columnWidth", "Column width c_1", "Stützenbreite c_1"),
    ("members[].punching.columnDepth", "Column depth c_2", "Stützentiefe c_2"),
    ("members[].punching.columnPosition", "Column position", "Stützenlage"),
    ("members[].punching.asw", "Punching reinforcement A_sw per perimeter", "Durchstanzbewehrung A_sw je Dübelkreis"),
    ("members[].punching.betaMethod", "Load increase factor β", "Lasterhöhungsfaktor β"),
    ("members[].punching.momentC1", "Unbalanced column moment M_Ed,1", "Stützenmoment M_Ed,1"),
    ("members[].punching.momentC2", "Unbalanced column moment M_Ed,2", "Stützenmoment M_Ed,2"),
    ("members[].prestress", "Prestress", "Vorspannung"),
    ("members[].prestress.force", "Prestress force P_m0", "Vorspannkraft P_m0"),
    ("members[].prestress.area", "Tendon area A_p", "Spannstahlfläche A_p"),
    ("members[].prestress.eccentricity", "Eccentricity e", "Exzentrizität e"),
    ("members[].prestress.lossRatio", "Long-term loss ratio", "Langzeitverlustanteil"),
    ("members[].fire", "Fire exposure", "Brandbeanspruchung"),
    ("members[].fire.rating", "Fire resistance rating", "Feuerwiderstandsklasse"),
    ("members[].fire.axisDistance", "Axis distance a", "Achsmaß a"),
    ("members[].fire.slabSystem", "Slab fire table system", "Platten-Brandschutzsystem"),
    ("members[].actions", "Characteristic actions", "Charakteristische Einwirkungen"),
    ("members[].actions[].kind", "Action kind", "Einwirkungsart"),
    ("members[].actions[].category", "ψ category", "ψ-Kategorie"),
    ("members[].actions[].source", "Effect source", "Schnittgrößenquelle"),
    ("members[].actions[].gKLine", "Permanent line load g_k", "Ständige Streckenlast g_k"),
    ("members[].actions[].qKLine", "Variable line load q_k", "Veränderliche Streckenlast q_k"),
    ("members[].actions[].pointForce", "Point force", "Einzellast"),
    ("members[].actions[].mK", "Characteristic moment M_k", "Charakteristisches Moment M_k"),
    ("members[].actions[].nK", "Characteristic axial N_k", "Charakteristische Normalkraft N_k"),
    ("members[].actions[].vK", "Characteristic shear V_k", "Charakteristische Querkraft V_k"),
    ("members[].actions[].tK", "Characteristic torsion T_k", "Charakteristische Torsion T_k"),
    ("members[].actions[].vKPunch", "Characteristic punching V_k", "Charakteristische Durchstanzkraft V_k"),
    ("members[].useFem", "Use external FEM effects", "Äußere FEM-Schnittgrößen nutzen"),
    ("members[].udl", "Extra permanent UDL", "Zusätzliche ständige UDL"),
    ("members[].deflectionSensitive", "Deflection-sensitive partitions", "Durchbiegungsempfindliche Trennwände"),
    ("members[].tightness", "Tightness class", "Dichtigkeitsklasse"),
    ("members[].hdOverH", "h_D / h (liquid)", "h_D / h (Flüssigkeit)"),
    ("members[].liquidSigmaS", "Steel stress σ_s (liquid)", "Stahlspannung σ_s (Flüssigkeit)"),
    ("members[].liquidRhoPEff", "ρ_p,eff (liquid)", "ρ_p,eff (Flüssigkeit)"),
    ("members[].liquidFCtEff", "f_ct,eff (liquid)", "f_ct,eff (Flüssigkeit)"),
    ("members[].liquidSRMax", "s_r,max (liquid)", "s_r,max (Flüssigkeit)"),
    ("members[].bridgeSigmaC", "Bridge concrete stress", "Brücken-Betonspannung"),
    ("members[].bridgeDeltaSigmaS", "Bridge steel stress range", "Brücken-Stahlschwingbreite"),
    ("members[].relativeHumidity", "Relative humidity RH", "Relative Luftfeuchte RH"),
    ("members[].bearingWidth", "Bearing plate width a", "Auflagerplattenbreite a"),
    ("members[].sectionPoints", "Section outline points", "Querschnittsumriss"),
    ("members[].sectionPoints[].y", "Outline y", "Umriss y"),
    ("members[].sectionPoints[].z", "Outline z", "Umriss z"),
    ("members[].bars", "Explicit bars", "Einzelstäbe"),
    ("members[].bars[].layerId", "Layer id", "Lage-Id"),
    ("members[].bars[].y", "Bar position y", "Stabposition y"),
    ("members[].bars[].z", "Bar position z", "Stabposition z"),
    ("members[].bars[].diameter", "Bar diameter Ø", "Stabdurchmesser Ø"),
    ("members[].bars[].length", "Bar length", "Stablänge"),
    ("members[].bars[].bend", "Bar bend", "Stabbiegung"),
    ("members[].tendonPoints", "Tendon control points", "Spanngliedstützpunkte"),
    ("members[].tendonPoints[].x", "Tendon x along member", "Spannglied x entlang Bauteil"),
    ("members[].tendonPoints[].y", "Tendon y", "Spannglied y"),
    ("members[].tendonPoints[].z", "Tendon z", "Spannglied z"),
    ("members[].studRows", "Shear stud rows", "Dübelreihen"),
    ("members[].studRows[].angle", "Rail angle from the column x axis", "Schienenwinkel zur Stützenachse x"),
    ("members[].studRows[].count", "Studs per row", "Dübel je Reihe"),
    ("members[].studRows[].spacingFirst", "First stud distance s0 from the column face", "Abstand des ersten Dübels s0 vom Stützenrand"),
    ("members[].studRows[].spacingRadial", "Radial stud spacing s_r", "Radialer Dübelabstand s_r"),
    ("members[].studRows[].diameter", "Stud diameter", "Dübeldurchmesser"),
    ("members[].openings", "Openings near the column", "Öffnungen neben der Stütze"),
    ("members[].openings[].x", "Opening centre x", "Öffnungsmitte x"),
    ("members[].openings[].y", "Opening centre y", "Öffnungsmitte y"),
    ("members[].openings[].width", "Opening width", "Öffnungsbreite"),
    ("members[].openings[].depth", "Opening depth", "Öffnungstiefe"),
    ("anchors", "Anchors", "Dübel"),
    ("anchors[].hEf", "Effective embedment h_ef", "Wirksame Verankerungstiefe h_ef"),
    ("anchors[].cracked", "Cracked concrete", "Gerissener Beton"),
    ("anchors[].fUk", "Ultimate steel strength f_uk", "Zugfestigkeit Stahl f_uk"),
    ("anchors[].fYk", "Yield strength f_yk", "Streckgrenze f_yk"),
    ("anchors[].aS", "Steel area A_s", "Stahlquerschnitt A_s"),
    ("anchors[].d", "Anchor diameter d", "Dübeldurchmesser d"),
    ("anchors[].c1", "Edge distance c_1", "Randabstand c_1"),
    ("anchors[].fCk", "Concrete f_ck", "Beton f_ck"),
    ("anchors[].headDiameter", "Head diameter d_h", "Kopfdurchmesser d_h"),
    ("anchors[].actions", "Characteristic actions", "Charakteristische Einwirkungen"),
    ("anchors[].actions[].kind", "Action kind", "Einwirkungsart"),
    ("anchors[].actions[].category", "ψ category", "ψ-Kategorie"),
    ("anchors[].actions[].source", "Effect source", "Schnittgrößenquelle"),
    ("anchors[].actions[].gKLine", "Permanent line load g_k", "Ständige Streckenlast g_k"),
    ("anchors[].actions[].qKLine", "Variable line load q_k", "Veränderliche Streckenlast q_k"),
    ("anchors[].actions[].pointForce", "Point force", "Einzellast"),
    ("anchors[].actions[].mK", "Characteristic moment M_k", "Charakteristisches Moment M_k"),
    ("anchors[].actions[].nK", "Characteristic tension N_k", "Charakteristische Zugkraft N_k"),
    ("anchors[].actions[].vK", "Characteristic shear V_k", "Charakteristische Querkraft V_k"),
    ("anchors[].actions[].tK", "Characteristic torsion T_k", "Charakteristische Torsion T_k"),
    ("anchors[].actions[].vKPunch", "Characteristic punching V_k", "Charakteristische Durchstanzkraft V_k"),
];

/// 🧱️ The word for one row of a list, or for one part of a member, in English and German.
pub const ROWS: &[(&str, &str, &str)] = &[
    ("members", "member", "Bauteil"),
    ("anchors", "anchor", "Dübel"),
    ("placements", "placement", "Platzierung"),
    ("cases", "design case", "Bemessungsfall"),
    ("concreteGrades", "concrete grade", "Betonklasse"),
    ("reinforcementGrades", "reinforcement grade", "Betonstahlgüte"),
    ("prestressSteels", "prestressing steel", "Spannstahl"),
    ("longitudinal", "bar layer", "Stablage"),
    ("bars", "bar", "Stab"),
    ("studRows", "stud row", "Dübelreihe"),
    ("openings", "opening", "Öffnung"),
    ("sectionPoints", "outline point", "Umrisspunkt"),
    ("tendonPoints", "tendon point", "Spanngliedpunkt"),
    ("actions", "action", "Einwirkung"),
    ("stirrups", "links", "Bügel"),
    ("punching", "punching data", "Durchstanzangaben"),
    ("prestress", "prestress", "Vorspannung"),
    ("fire", "fire exposure", "Brandbeanspruchung"),
];

/// ✂️ The parts of a document path with the row ids: `members[id=B1].cover` gives `("members", Some("B1"))` and `("cover", None)`.
fn parts(path: &str) -> Vec<(&str, Option<&str>)> {
    let (mut rest, mut out) = (path, Vec::new());
    while !rest.is_empty() {
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        let (name, tail) = rest.split_at(end);
        if let Some(row) = tail.strip_prefix("[id=") {
            let (id, after) = row.split_once("].").unwrap_or((row.trim_end_matches(']'), ""));
            out.push((name, Some(id)));
            rest = after;
        } else {
            out.push((name, None));
            rest = tail.trim_start_matches(['.', '[', ']']);
        }
    }
    out
}

/// 🏷️ The label of the field at `path` without the rows it stands in; a field without a label keeps its path, which the law on the names refuses.
pub fn label(path: &str) -> LocalizedCopy {
    let general = parts(path).iter().map(|(name, id)| if id.is_some() { format!("{name}[]") } else { (*name).to_owned() }).collect::<Vec<_>>().join(".");
    FIELDS.iter().find(|(known, ..)| *known == general).map_or_else(|| l(path, path), |(_, en, de)| l(en, de))
}

/// 🏷️ The label of the field at `path` with the ids of the rows it stands in: `Bar diameter Ø (B1, bot)`.
pub fn field(path: &str) -> LocalizedCopy {
    let (label, ids) = (label(path), parts(path).into_iter().filter_map(|(_, id)| id).collect::<Vec<_>>().join(", "));
    if ids.is_empty() { label } else { l(&format!("{} ({ids})", label.en), &format!("{} ({ids})", label.de)) }
}

/// 🧱️ The row or part at `path` in words: `bar layer bot of member B1`; a list name alone gives the word for one of its rows.
pub fn row(path: &str) -> LocalizedCopy {
    let words = |language: fn(&(&str, &'static str, &'static str)) -> &'static str, of: &str| {
        let word = |(name, id): (&str, Option<&str>)| {
            let known = ROWS.iter().find(|(known, ..)| *known == name).map_or_else(|| name.to_owned(), |row| language(row).to_owned());
            id.map_or(known.clone(), |id| format!("{known} {id}"))
        };
        parts(path).into_iter().rev().map(word).collect::<Vec<_>>().join(of)
    };
    l(&words(|row| row.1, " of "), &words(|row| row.2, " von "))
}

/// 🔤️ The symbol of an action value beside a number: `T_k`; a point force has a word.
pub fn action_symbol(field: &str) -> LocalizedCopy {
    match field {
        "gKLine" => l("g_k", "g_k"),
        "qKLine" => l("q_k", "q_k"),
        "pointForce" => l("point force", "Einzellast"),
        "mK" => l("M_k", "M_k"),
        "nK" => l("N_k", "N_k"),
        "vK" => l("V_k", "V_k"),
        "tK" => l("T_k", "T_k"),
        "vKPunch" => l("punching V_k", "Durchstanzkraft V_k"),
        other => l(other, other),
    }
}
