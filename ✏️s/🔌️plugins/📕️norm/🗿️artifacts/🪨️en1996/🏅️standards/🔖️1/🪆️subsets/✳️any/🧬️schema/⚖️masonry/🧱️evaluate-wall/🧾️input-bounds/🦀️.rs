//! 🧾️ Input bounds of the wall evaluation: a value the snapshot schema forbids (`exclusiveMinimum: 0`, `minimum: 0`, more than four held edges) can still reach the evaluation, because a reader accepts every finite number, and would then make a demand vanish. Each such value fails here under the name the editor shows ([`field_label`]). A 0 the schema allows but that removes a demand stays open here, because it may be meant or forgotten, and so does an entry whose effect no check carries. See [`super`].

use super::*;
pub use semio_s_artifact_norm_en1996_model::input_bounds::{Bound, BoundedRow, InputBound, field_label, field_labels, chase_input_bounds, wall_input_bounds};

/// 🚫️ A failing result naming the input a demand or resistance is missing; it carries no utilisation, because nothing was compared.
pub fn missing_input(annex: AnnexChoice, id: String, subject: SubjectRef, title: LocalizedCopy, reason: LocalizedCopy, action: LocalizedCopy) -> CheckResult {
    CheckResult::assess(id, "EN 1996-1-1", clause("EN 1996-1-1", "§2", "2"), subject.clone(), title).evidence_only(CheckStatus::Fail).annex(annex).explanation(reason).remedy(Remedy::advisory(subject, action)).build()
}

/// 🚫️ The failing results of the violated bounds of one entity.
pub fn bound_failures<'a>(annex: AnnexChoice, entity: &'a str, label: &'a LocalizedCopy, bounds: Vec<InputBound>) -> impl Iterator<Item = CheckResult> + 'a {
    bounds.into_iter().filter(InputBound::violated).map(move |b| {
        let (field, value) = (b.field, b.value);
        let (en, de) = field_label(b.definition, field);
        let (en, de) = (format!("{en} ({})", b.id), format!("{de} ({})", b.id));
        let (need_en, need_de) = match b.bound {
            Bound::AboveZero => ("greater than 0".to_owned(), "größer als 0".to_owned()),
            Bound::NotNegative => ("0 or greater".to_owned(), "mindestens 0".to_owned()),
            Bound::AtMost(limit) => (format!("{limit} or less"), format!("höchstens {limit}")),
        };
        missing_input(
            annex,
            format!("en1996.input.{field}.{}", b.key),
            SubjectRef::new(entity, format!("{}.{field}", b.row), label.clone()),
            loc(&format!("{en} is {need_en}"), &format!("{de} ist {need_de}")),
            loc(&format!("{en} = {value} must be {need_en}; the checks that read it are not valid."), &format!("{de} = {} muss {need_de} sein; die Nachweise, die den Wert lesen, sind nicht gültig.", semio_s_plugin_norm_compliance::german_number(value))),
            loc(&format!("{en}: enter a value that is {need_en}."), &format!("{de}: einen Wert eingeben, der {need_de} ist.")),
        )
    })
}

/// 🕳️ An entry that leaves a demand unproven: its field and name, the path and check id suffix of its row, the reason and what to do.
struct OpenEntry {
    field: &'static str,
    name: LocalizedCopy,
    row: String,
    key: String,
    reason: LocalizedCopy,
    action: LocalizedCopy,
}

/// 🕳️ The entries of a wall that are 0 although the rest of the document expects a value, and the eccentric tendons, whose moment no check carries.
fn open_entries(wall: &MasonryWall) -> Vec<OpenEntry> {
    let named = |definition: &str, field: &str, id: &str| {
        let (en, de) = field_label(definition, field);
        loc(&format!("{en} ({id})"), &format!("{de} ({id})"))
    };
    let entry = |field: &'static str, name: LocalizedCopy, tail: &str, reason: LocalizedCopy, action: LocalizedCopy| {
        let key = tail.replace("[id=", ".").replace(']', "");
        OpenEntry { field, name, row: format!("walls[id={}]{tail}", wall.id), key: format!("{}{key}", wall.id), reason, action }
    };
    let mut out: Vec<OpenEntry> = wall
        .prestress
        .iter()
        .filter(|p| p.eccentricity_m != 0.0 && p.force_n != 0.0)
        .map(|p| {
            entry(
                "eccentricityM",
                named("WallPrestress", "eccentricityM", &p.id),
                &format!(".prestress[id={}]", p.id),
                loc(
                    &format!("Tendon eccentricity = {} m; no check carries the moment of the tendon force.", p.eccentricity_m),
                    &format!("Spanngliedausmitte = {} m; kein Nachweis erfasst das Moment der Spannkraft.", semio_s_plugin_norm_compliance::german_number(p.eccentricity_m)),
                ),
                loc("Verify the wall for the moment of the tendon force, or place the tendon centrally.", "Die Wand für das Moment der Spannkraft nachweisen oder das Spannglied mittig anordnen."),
            )
        })
        .collect();
    if wall.support_sides < 2 && wall.load_cases.iter().any(|lc| lc.q_p_wind_pa * lc.c_pe != 0.0 || lc.h_k_earth_n != 0.0) {
        let sides = wall.support_sides;
        out.push(entry(
            "supportSides",
            named("MasonryWall", "supportSides", &wall.id),
            "",
            loc(&format!("Supported sides = {sides}: the lateral checks span the wall from its foot to its head, so both have to be held; the free-standing wall is not verified under wind or earth pressure."), &format!("Gehaltene Seiten = {sides}: Die Nachweise unter Querlast spannen die Wand vom Fuß zum Kopf, beide müssen also gehalten sein; die frei stehende Wand ist unter Wind oder Erddruck nicht nachgewiesen.")),
            loc("Hold the wall at foot and head and enter at least 2 supported sides, or verify the free-standing wall separately.", "Die Wand an Fuß und Kopf halten und mindestens 2 gehaltene Seiten eingeben oder die frei stehende Wand gesondert nachweisen."),
        ));
    }
    let mut open = |zero: bool, (definition, field, id): (&str, &'static str, &str), tail: &str, lacks_en: &str, lacks_de: &str| {
        if zero {
            let name = named(definition, field, id);
            let (en, de) = (name.en.clone(), name.de.clone());
            out.push(entry(
                field,
                name,
                tail,
                loc(&format!("{en} = 0: {lacks_en}. The 0 may be meant or forgotten."), &format!("{de} = 0: {lacks_de}. Die 0 kann gewollt oder vergessen sein.")),
                loc(&format!("{en}: enter a value, or confirm that 0 is meant."), &format!("{de}: einen Wert eingeben oder bestätigen, dass 0 gemeint ist.")),
            ));
        }
    };
    let loaded = !wall.load_cases.is_empty();
    open(loaded && wall.eccentricity_top_m == 0.0, ("MasonryWall", "eccentricityTopM", &wall.id), "", "only the eccentricity of the slab bearing is counted at the wall head", "am Wandkopf zählt nur die Ausmitte des Deckenauflagers");
    open(loaded && wall.eccentricity_bottom_m == 0.0, ("MasonryWall", "eccentricityBottomM", &wall.id), "", "the wall foot is taken as loaded centrally", "der Wandfuß gilt als mittig belastet");
    open(wall.in_plane_moment_nm != 0.0 && wall.in_plane_shear_n == 0.0, ("MasonryWall", "inPlaneShearN", &wall.id), "", "an in-plane moment is entered, but no in-plane shear is verified", "ein Moment in Wandebene ist angegeben, aber keine Querkraft in Wandebene nachgewiesen");
    for p in &wall.prestress {
        open(p.force_n == 0.0, ("WallPrestress", "forceN", &p.id), &format!(".prestress[id={}]", p.id), "the tendon acts on no check", "das Spannglied wirkt in keinem Nachweis");
    }
    let bearing = !matches!(wall.wall_type, WallType::NonLoadBearing);
    for lc in &wall.load_cases {
        let row = format!(".loadCases[id={}]", lc.id);
        open(bearing && lc.g_k_slab_n == 0.0, ("WallLoadCase", "gKSlabN", &lc.id), &row, "no permanent slab load acts on the wall", "keine ständige Deckenlast wirkt auf die Wand");
        open(bearing && lc.q_k_imposed_pa == 0.0 && lc.q_k_snow_pa == 0.0, ("WallLoadCase", "qKImposedPa", &lc.id), &row, "a tributary area is entered, but neither imposed load nor snow acts on it", "eine Einzugsfläche ist angegeben, aber weder Nutzlast noch Schnee wirkt darauf");
        open(lc.c_pe != 0.0 && lc.q_p_wind_pa == 0.0, ("WallLoadCase", "qPWindPa", &lc.id), &row, "a pressure coefficient is entered, but no wind acts on the wall", "ein Druckbeiwert ist angegeben, aber kein Wind wirkt auf die Wand");
        for c in &lc.concentrated {
            open(c.force_n == 0.0, ("ConcentratedLoad", "forceN", &c.id), &format!("{row}.concentrated[id={}]", c.id), "the concentrated load acts on no check", "die Einzellast wirkt in keinem Nachweis");
        }
    }
    out
}

/// 🕳️ The open result of an entry: nothing is proven for the missing demand, and a failure proven without it stays in its own check.
fn open_result(annex: AnnexChoice, wall: &MasonryWall, entry: OpenEntry) -> CheckResult {
    let OpenEntry { field, name, row, key, reason, action } = entry;
    let subject = wall_subject(wall, &format!("{row}.{field}"));
    CheckResult::assess(format!("en1996.input.{field}.{key}"), "EN 1996-1-1", clause("EN 1996-1-1", "§2", "2"), subject.clone(), loc(&format!("{} is entered", name.en), &format!("{} ist angegeben", name.de)))
        .evidence_only(CheckStatus::UnverifiedBasis)
        .annex(annex)
        .explanation(reason)
        .remedy(Remedy::advisory(subject, action))
        .build()
}

/// 🌬️ Checks the inputs of the wall: the bounds of the schema, the entries of 0 that remove a demand and a wind pressure without its pressure coefficient.
pub(super) fn check_inputs(annex: AnnexChoice, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    out.extend(bound_failures(annex, &wall.id, &loc(&wall.label_en, &wall.label_de), wall_input_bounds(wall)));
    out.extend(open_entries(wall).into_iter().map(|entry| open_result(annex, wall, entry)));
    for lc in wall.load_cases.iter().filter(|lc| lc.q_p_wind_pa != 0.0 && lc.c_pe == 0.0) {
        out.push(missing_input(
            annex,
            format!("en1996.input.cPe.{}.loadCases.{}", wall.id, lc.id),
            wall_subject(wall, &format!("walls[id={}].loadCases[id={}].cPe", wall.id, lc.id)),
            loc("Wind pressure has a pressure coefficient", "Winddruck hat einen Druckbeiwert"),
            loc(&format!("The peak velocity pressure q_p = {:.0} Pa is entered, but c_pe = 0: the wind load is missing in every check of the wall.", lc.q_p_wind_pa), &format!("Der Böengeschwindigkeitsdruck q_p = {:.0} Pa ist angegeben, aber c_pe = 0: Die Windlast fehlt in allen Nachweisen der Wand.", lc.q_p_wind_pa)),
            loc("Enter the external pressure coefficient c_pe, or set q_p to 0 if no wind acts.", "Außendruckbeiwert c_pe eingeben oder q_p auf 0 setzen, wenn kein Wind wirkt."),
        ));
    }
}
