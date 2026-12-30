//! 🏷️ What a reader sees of a row id: the sentences and drawings name the kind in words and add only the part of the id that tells the rows apart.

const KINDS: [&str; 5] = ["beam-", "girder-", "col-", "slab-", "case-"];

/// ✂️ The id without the kind in front: `beam-B1` is `B1`; an id the user chose freely stays as it is.
pub fn short(id: &str) -> &str {
    KINDS.iter().find_map(|kind| id.strip_prefix(kind)).filter(|rest| !rest.is_empty()).unwrap_or(id)
}

/// 🧱️ A row of `collection` in the middle of a sentence, in English and German: "beam B1" and "Träger B1".
pub fn member(collection: &str, id: &str) -> (String, String) {
    let (en, de) = match collection {
        "beams" => ("beam", "Träger"),
        "columns" => ("column", "Stütze"),
        "slabs" => ("slab", "Decke"),
        _ => return (short(id).to_owned(), short(id).to_owned()),
    };
    (format!("{en} {}", short(id)), format!("{de} {}", short(id)))
}

/// 🔩️ The number of a stud named after its beam: `beam-B1-stud-3` is `3`; every other id stays as it is.
pub fn stud(id: &str) -> &str {
    id.rsplit_once("-stud-").map(|(_, number)| number).filter(|number| !number.is_empty()).unwrap_or(id)
}

/// 📇️ The numbers of the document with the label the editor shows for them, without its remark on the value 0; a test compares the table with the field metadata of the editor.
pub const FIELDS: &[(&str, &str, &str)] = &[
    ("steelFYPa", "Steel yield strength f_y", "Stahlstreckgrenze f_y"),
    ("beams[].spanM", "Span", "Spannweite"),
    ("beams[].spacingM", "Beam spacing", "Trägerabstand"),
    ("beams[].steel.heightM", "Section height h", "Querschnittshöhe h"),
    ("beams[].steel.widthM", "Section width b", "Querschnittsbreite b"),
    ("beams[].steel.twM", "Web thickness t_w", "Stegdicke t_w"),
    ("beams[].steel.tfM", "Flange thickness t_f", "Flanschdicke t_f"),
    ("beams[].steel.aM2", "Area A", "Querschnittsfläche A"),
    ("beams[].steel.wPlYM3", "Plastic modulus W_pl,y", "Plastisches Widerstandsmoment W_pl,y"),
    ("beams[].steel.iYM4", "Second moment I_y", "Trägheitsmoment I_y"),
    ("beams[].steel.aVM2", "Shear area A_v", "Schubfläche A_v"),
    ("beams[].steel.rM", "Fillet radius r", "Ausrundungsradius r"),
    ("beams[].slabThicknessM", "Slab thickness", "Plattendicke"),
    ("beams[].concreteFCkPa", "Concrete f_ck", "Beton f_ck"),
    ("beams[].concreteECmPa", "Concrete E_cm", "Beton E_cm"),
    ("beams[].sheeting.heightM", "Sheeting height", "Profilblechhöhe"),
    ("beams[].sheeting.ribWidthM", "Rib width b_0", "Rippenbreite b_0"),
    ("beams[].sheeting.thicknessM", "Sheeting thickness", "Profilblechdicke"),
    ("beams[].transverseAsM2PerM", "Transverse reinforcement A_sf/s_f", "Querbewehrung A_sf/s_f"),
    ("beams[].ltbLengthM", "LTB length L_cr", "Biegedrillknicklänge L_cr"),
    ("beams[].asHoggingM2PerM", "Hogging reinforcement A_s", "Stützbewehrung A_s"),
    ("beams[].barSpacingM", "Bar spacing s", "Stababstand s"),
    ("beams[].wkLimitM", "Crack-width limit w_k", "Rissbreitengrenze w_k"),
    ("beams[].nCycles", "Fatigue cycles N", "Lastwechsel N"),
    ("beams[].adjacentSpanM", "Adjacent span L_2", "Nachbarfeld L_2"),
    ("beams[].patchBearingLengthM", "Patch load bearing length s_s", "Lasteinleitungslänge s_s"),
    ("beams[].crackedLengthFraction", "Cracked length fraction at internal supports", "Gerissener Längenanteil an Innenstützen"),
    ("beams[].studTransverseSpacingM", "Stud transverse spacing", "Bolzenquerabstand"),
    ("beams[].studEdgeDistanceM", "Stud edge distance", "Bolzenrandabstand"),
    ("beams[].transverseAsTopM2PerM", "Top transverse reinforcement per metre", "Obere Querbewehrung je Meter"),
    ("beams[].endPlateWidthM", "End plate width", "Endplattenbreite"),
    ("beams[].endPlateHeightM", "End plate height", "Endplattenhöhe"),
    ("beams[].endZoneLengthM", "End zone length of the stud group", "Endbereichslänge der Bolzengruppe"),
    ("beams[].actions[].deltaSigmaKPa", "Characteristic stress range Δσ_k", "Charakteristische Spannungsschwingbreite Δσ_k"),
    ("beams[].actions[].deltaTauKPa", "Characteristic stud Δτ_k", "Charakteristische Bolzen-Δτ_k"),
    ("beams[].actions[].xM", "Point force position x", "Position der Einzellast x"),
    ("columns[].lengthM", "Column length L", "Stützenlänge L"),
    ("columns[].outerSizeM", "Outer size D or b", "Außenmaß D bzw. b"),
    ("columns[].wallThicknessM", "Wall thickness t", "Wanddicke t"),
    ("columns[].steelAM2", "Steel area A_a", "Stahlfläche A_a"),
    ("columns[].steelFYPa", "Steel yield strength f_y", "Stahlstreckgrenze f_y"),
    ("columns[].concreteAM2", "Concrete area A_c", "Betonfläche A_c"),
    ("columns[].concreteFCkPa", "Concrete f_ck", "Beton f_ck"),
    ("columns[].reinforcementAsM2", "Reinforcement A_s", "Bewehrung A_s"),
    ("columns[].reinforcementFYkPa", "Reinforcement f_yk", "Bewehrung f_yk"),
    ("columns[].iM4", "Second moment I", "Trägheitsmoment I"),
    ("columns[].introducedForceN", "Introduced design force N_intro,Ed", "Eingeleitete Bemessungskraft N_intro,Ed"),
    ("columns[].sectionHeightM", "Encased I-section height", "Höhe des einbetonierten I-Profils"),
    ("columns[].sectionWidthM", "Encased I-section flange width", "Flanschbreite des einbetonierten I-Profils"),
    ("columns[].sectionTwM", "Encased I-section web thickness", "Stegdicke des einbetonierten I-Profils"),
    ("columns[].sectionTfM", "Encased I-section flange thickness", "Flanschdicke des einbetonierten I-Profils"),
    ("columns[].rebarCoverM", "Axis distance of the longitudinal bars from the surface", "Achsabstand der Längsbewehrung von der Oberfläche"),
    ("columns[].actions[].nKN", "Characteristic axial N_k", "Charakteristische Normalkraft N_k"),
    ("columns[].actions[].mKNm", "Characteristic moment M_k", "Charakteristisches Moment M_k"),
    ("slabs[].spanM", "Span", "Spannweite"),
    ("slabs[].sheeting.heightM", "Sheeting height", "Profilblechhöhe"),
    ("slabs[].sheeting.ribWidthM", "Rib width b_0", "Rippenbreite b_0"),
    ("slabs[].sheeting.thicknessM", "Sheeting thickness", "Profilblechdicke"),
    ("slabs[].concreteThicknessM", "Concrete thickness", "Betondicke"),
    ("slabs[].fCkPa", "Concrete f_ck", "Beton f_ck"),
    ("slabs[].actions[].deltaSigmaKPa", "Characteristic stress range Δσ_k", "Charakteristische Spannungsschwingbreite Δσ_k"),
    ("slabs[].actions[].deltaTauKPa", "Characteristic stud Δτ_k", "Charakteristische Bolzen-Δτ_k"),
    ("slabs[].actions[].xM", "Point force position x along the strip", "Position der Einzellast x entlang des Streifens"),
    ("slabs[].mFactor", "m-factor", "m-Faktor"),
    ("slabs[].kFactor", "k-factor", "k-Faktor"),
    ("slabs[].asM2PerM", "Reinforcement A_s", "Bewehrung A_s"),
    ("studs[].diameterM", "Shank diameter", "Schaftdurchmesser"),
    ("studs[].heightM", "Overall height", "Gesamthöhe"),
    ("studs[].fUPa", "Ultimate strength", "Zugfestigkeit"),
    ("insulationThicknessM", "Fire insulation thickness", "Brandschutzdämmstärke"),
];

/// 🗨️ What a reader sees of a number of the document, in English and German: the label of the field at `path`, whichever row it belongs to.
pub fn field(path: &str) -> (&'static str, &'static str) {
    let mut pattern = String::with_capacity(path.len());
    let mut within = false;
    for letter in path.chars() {
        within &= letter != ']';
        if !within {
            pattern.push(letter);
        }
        within |= letter == '[';
    }
    FIELDS.iter().find(|(known, _, _)| *known == pattern).map_or(("This entry", "Diese Eingabe"), |(_, en, de)| (*en, *de))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
