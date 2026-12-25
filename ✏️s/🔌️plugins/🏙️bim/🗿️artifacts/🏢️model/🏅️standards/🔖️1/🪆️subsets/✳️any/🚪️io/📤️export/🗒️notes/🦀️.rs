//! 🗒️ What an exporter left out or assumed, as a code with arguments. The words are resolved in the language of the reader at the edge (a
//! download report, a diagnostic); equal notes are grouped and the report is bounded.

use std::collections::BTreeMap;

/// 📏️ The most lines a report spells out before it counts the rest.
pub const MAXIMUM_LINES: usize = 40;
/// 📏️ The most subjects one line names before it counts the rest.
pub const MAXIMUM_SUBJECTS: usize = 8;

/// 🗒️ One note of an exporter: a `code` of [`SKIPPED`] about the item `subject` of the kind `kind`, or a `code` of [`NOTES`] (`kind` empty).
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Note {
    pub code: String,
    pub kind: String,
    pub subject: String,
    pub args: Vec<String>,
}

impl Note {
    /// 🌱️ A note that says all it has to say in its arguments.
    pub fn new(code: &str) -> Self {
        Self { code: code.to_string(), ..Self::default() }
    }

    /// 🚫️ The item `subject` of the kind `kind` was not written, for the reason `code`.
    pub fn skipped(kind: &str, subject: &str, code: &str) -> Self {
        Self { code: code.to_string(), kind: kind.to_string(), subject: subject.to_string(), args: Vec::new() }
    }

    /// ➕️ The note with one more argument.
    pub fn arg(mut self, value: impl Into<String>) -> Self {
        self.args.push(value.into());
        self
    }

    /// 🔎️ Whether the note has this code and is about `subject` (as its item or as one of its arguments).
    pub fn is(&self, code: &str, subject: &str) -> bool {
        self.code == code && (self.subject == subject || self.args.iter().any(|arg| arg == subject))
    }
}

/// 🏷️ The kinds of items a note names: code, English, German.
pub const KINDS: &[(&str, &str, &str)] = &[
    ("slab", "slab", "Decke"),
    ("roof", "roof", "Dach"),
    ("mep-element", "MEP element", "TGA-Element"),
    ("column", "column", "Stütze"),
    ("beam", "beam", "Träger"),
    ("building", "building", "Gebäude"),
    ("storey", "storey", "Geschoss"),
    ("space", "space", "Raum"),
    ("wall", "wall", "Wand"),
    ("opening", "opening", "Öffnung"),
    ("attach", "attachment", "Anschluss"),
    ("template", "template", "Vorlage"),
    ("conditions", "conditions", "Raumbedingungen"),
    ("ceiling", "ceiling", "Unterdecke"),
    ("ramp", "ramp", "Rampe"),
    ("properties", "properties", "Eigenschaften"),
    ("classification", "classification", "Klassifizierung"),
    ("wall-sweep", "wall sweep", "Wandprofil"),
    ("component", "component", "Bauteil"),
    ("stair", "stair", "Treppe"),
    ("railing", "railing", "Geländer"),
    ("curtain-wall", "curtain wall", "Vorhangfassade"),
    ("dimension", "dimension", "Bemassung"),
    ("tag", "tag", "Beschriftung"),
    ("text-note", "text note", "Textnotiz"),
    ("leader", "leader", "Hinweislinie"),
    ("support", "support", "Auflager"),
    ("load", "load", "Last"),
    ("element", "element", "Element"),
    ("window", "window", "Fenster"),
    ("door", "door", "Tür"),
    ("floor", "floor", "Boden"),
];
/// 🚫️ The reasons an item is not written: code, English, German.
pub const SKIPPED: &[(&str, &str, &str)] = &[
    ("storey-missing", "its storey is missing", "ihr Geschoss fehlt"),
    ("storey-type-solid-missing", "its storey, type or inferred solid is missing", "Geschoss, Typ oder berechneter Körper fehlt"),
    ("storey-layout-missing", "its storey or layout is missing", "Geschoss oder Grundriss fehlt"),
    ("storey-or-room-missing", "its storey is missing or no room is inferred", "Geschoss fehlt oder kein Raum ist berechnet"),
    ("storey-not-written", "its storey is not written", "das Geschoss wird nicht geschrieben"),
    ("site-missing", "its site is missing", "das Grundstück fehlt"),
    ("building-missing", "its building is missing", "das Gebäude fehlt"),
    ("no-thickness-or-boundary", "it has no thickness or boundary", "weder Dicke noch Umriss"),
    ("no-thickness-height-length", "it has no thickness, height or length", "Dicke, Höhe oder Länge fehlt"),
    ("sloped-solid-missing", "its sloped solid is not inferred", "der geneigte Körper ist nicht berechnet"),
    ("solid-missing", "its solid is not inferred", "der Körper ist nicht berechnet"),
    ("solid-or-run-missing", "its solid or run is not inferred", "Körper oder Verlauf ist nicht berechnet"),
    ("solid-or-type-missing", "its solid is not inferred or its type is missing", "Körper ist nicht berechnet oder Typ fehlt"),
    ("solid-empty", "its solid is empty", "der Körper ist leer"),
    ("family-solid-empty", "its family-profile solid is empty", "der Profilkörper der Familie ist leer"),
    ("attached-body-empty", "its attached body is empty", "der angeschlossene Körper ist leer"),
    ("not-inferred", "it is not inferred", "nicht berechnet"),
    ("family-missing-or-profile", "its family is missing or a profile", "die Familie fehlt oder ist ein Profil"),
    ("no-extent", "its section or path has no extent", "Querschnitt oder Pfad ohne Ausdehnung"),
    ("path-no-length", "its path has no length", "der Pfad hat keine Länge"),
    ("profile-or-height", "its profile or height is not positive", "Profil oder Höhe ist nicht positiv"),
    ("profile-or-length", "its profile or length is not positive", "Profil oder Länge ist nicht positiv"),
    ("tilted-section", "its tilted section is not a polygon", "der geneigte Querschnitt ist kein Polygon"),
    ("outline-unresolved", "its outline is not resolved ({0})", "der Umriss ist nicht aufgelöst ({0})"),
    ("footprint-collapses", "its footprint collapses", "der Grundriss fällt zusammen"),
    ("face-collapses", "its face collapses", "die Fläche fällt zusammen"),
    ("no-run", "it has no run", "kein Verlauf"),
    ("run-no-body", "a run has no body", "ein Verlauf hat keinen Körper"),
    ("host-wall-no-layout", "its host wall has no layout", "die tragende Wand hat keinen Grundriss"),
    ("host-not-written", "its host is not a written wall", "der Träger ist keine geschriebene Wand"),
    ("curtain-host-not-written", "its curtain host was not written", "die tragende Vorhangfassade wurde nicht geschrieben"),
    ("curtain-host-layout-missing", "its curtain host layout is not inferred", "der Grundriss der tragenden Vorhangfassade ist nicht berechnet"),
    ("host-frame-missing", "its host frame is not inferred", "das Bezugssystem des Trägers ist nicht berechnet"),
    ("host-thickness", "its host thickness is not positive", "die Dicke des Trägers ist nicht positiv"),
    ("type-or-size", "its type is missing or its size is not positive", "Typ fehlt oder Grösse ist nicht positiv"),
    ("target-not-exported", "its target is not part of the export", "das Ziel ist nicht Teil des Exports"),
    ("space-not-exported", "the space is not part of the export", "der Raum ist nicht Teil des Exports"),
    ("element-not-exported", "the element is not part of the export", "das Element ist nicht Teil des Exports"),
    ("holder-not-exported", "the holder is not part of the export", "der Träger ist nicht Teil des Exports"),
    ("no-property", "it defines no property", "definiert keine Eigenschaft"),
    ("system-not-in-library", "the system {0} is not in the library", "das System {0} ist nicht in der Bibliothek"),
    ("code-not-in-system", "the code {0} is no entry of {1}", "der Code {0} ist kein Eintrag von {1}"),
    ("draws-nothing", "it draws nothing (an anchor has no geometry or the element is missing)", "zeichnet nichts (ein Anker hat keine Geometrie oder das Element fehlt)"),
    ("view-missing", "its view is not there", "die Ansicht fehlt"),
    ("view-draws-nothing", "its view draws nothing", "die Ansicht zeichnet nichts"),
    ("building-not-written", "its building is not written", "das Gebäude wird nicht geschrieben"),
    ("view-no-plane", "its view has no plane", "die Ansicht hat keine Ebene"),
    ("view-cuts-no-storey", "its view cuts no storey", "die Ansicht schneidet kein Geschoss"),
    ("storey-off-site", "storey {0} is not part of a building on a site", "Geschoss {0} gehört zu keinem Gebäude auf einem Grundstück"),
    ("support-name-blank", "its name is blank", "der Name ist leer"),
    ("support-offset-not-finite", "its offset is not finite", "der Versatz ist nicht endlich"),
    ("support-unrestrained", "it restrains no degree of freedom", "es hält keinen Freiheitsgrad fest"),
    ("structural-member-missing", "its structural member does not exist", "das Tragwerksteil fehlt"),
    ("point-station-range", "its station is not between zero and one", "die Station liegt nicht zwischen null und eins"),
    ("line-range", "its range does not increase inside zero and one", "der Bereich steigt nicht innerhalb von null und eins"),
    ("area-member", "an area load requires a wall or slab", "eine Flächenlast braucht eine Wand oder Decke"),
    ("load-case-missing", "its load case does not exist", "der Lastfall fehlt"),
    ("load-values-invalid", "its name or vectors are not valid", "Name oder Vektoren sind ungültig"),
    ("support-member-no-geometry", "the member it supports has no analytical geometry", "das gelagerte Tragwerksteil hat keine Berechnungsgeometrie"),
    ("load-member-no-geometry", "its member has no analytical geometry", "das Tragwerksteil hat keine Berechnungsgeometrie"),
];
/// 📝️ The notes that are whole sentences: code, English, German.
pub const NOTES: &[(&str, &str, &str)] = &[
    ("classification-code-twice", "classification {0}: the code {1} is listed twice", "Klassifizierung {0}: der Code {1} steht zweimal"),
    ("classification-parent-missing", "classification {0}: the parent of {1} is no entry of the table", "Klassifizierung {0}: der Oberbegriff von {1} ist kein Eintrag der Tabelle"),
    ("structural-needs-ifc4", "Structural analysis hooks require IFC4.", "Angaben zur Tragwerksanalyse erfordern IFC4."),
    ("distributed-support", "Distributed support {0} is represented by boundary point connections in IFC4; solver JSON retains the exact range.", "Das verteilte Auflager {0} wird in IFC4 durch Randpunkte dargestellt; das Solver-JSON behält den genauen Bereich."),
    ("area-load-moments", "Area load {0} moments are retained only in solver JSON.", "Die Momente der Flächenlast {0} stehen nur im Solver-JSON."),
    ("gbxml-space-storey-missing", "space {0}: its storey is missing", "Raum {0}: das Geschoss fehlt"),
    ("space-no-air-change", "space {0}: it states no air change rate, so no infiltration is written", "Raum {0}: ohne Luftwechselrate wird keine Infiltration geschrieben"),
    ("surface-degenerate", "surface {0}: its polygon is degenerate", "Fläche {0}: das Polygon ist entartet"),
    ("surface-unrated-uncovered", "surface {0}: no building element with a construction covers it, so it has no U-value", "Fläche {0}: kein Bauteil mit Aufbau deckt sie ab, daher kein U-Wert"),
    ("type-unrated-no-layers", "{0} type {1} has no layers, so its surfaces have no U-value", "{0}-Typ {1} hat keine Schichten, daher haben seine Flächen keinen U-Wert"),
    ("type-unrated-incomplete-layer", "{0} type {1} has a layer without a material, thickness or thermal conductivity, so its surfaces have no U-value", "{0}-Typ {1} hat eine Schicht ohne Material, Dicke oder Wärmeleitfähigkeit, daher haben seine Flächen keinen U-Wert"),
    ("energy-space-other-site", "space {0} stands in a building on another site or turned differently and is not written: the energy model has one site and one north", "Raum {0} steht auf einem anderen Grundstück oder anders ausgerichtet und wird nicht geschrieben: das Energiemodell hat ein Grundstück und eine Nordrichtung"),
    ("curtain-behind-partition", "{0}: a curtain wall behind a partition is not written: the engine exposes every fenestration to the weather", "{0}: eine Vorhangfassade hinter einer Trennwand wird nicht geschrieben: die Berechnung setzt jede Verglasung dem Wetter aus"),
    ("no-thermal-data", "{0}: the {1} {2} has no thermal data and is not written", "{0}: {1} {2} hat keine thermischen Daten und wird nicht geschrieben"),
    ("holder-no-layers", "{0}: its holder {1} has no layer stack in the model and it is not written", "{0}: der Träger {1} hat im Modell keinen Schichtaufbau, die Fläche wird nicht geschrieben"),
    ("fenestration-merged", "{0}: the {1} {2} is merged into its wall, because the engine exposes every fenestration to the weather and its wall is not a written exterior surface", "{0}: {1} {2} geht in der Wand auf, weil die Berechnung jede Verglasung dem Wetter aussetzt und die Wand keine geschriebene Aussenfläche ist"),
    ("window-no-g-value", "{0}: the window {1} has no g-value and lets no sun in", "{0}: das Fenster {1} hat keinen g-Wert und lässt keine Sonne herein"),
    ("visible-transmittance", "windows without a visible transmittance have their solar heat gain coefficient written as visible transmittance", "bei Fenstern ohne Lichttransmissionsgrad wird der g-Wert als Lichttransmissionsgrad geschrieben"),
    ("no-neighbour-surface", "{0}: no surface of its neighbour faces it, so it is written adiabatic and the heat through it is lost", "{0}: keine Fläche des Nachbarn liegt gegenüber, sie wird adiabat geschrieben und der Wärmestrom entfällt"),
    ("energy-no-air-change", "{0}: the space states no air change rate, so no infiltration is written", "{0}: der Raum nennt keine Luftwechselrate, es wird keine Infiltration geschrieben"),
    ("space-floats", "{0}: the space states no conditions and floats freely", "{0}: der Raum hat keine Bedingungen und bleibt frei schwebend"),
    ("schedule-not-hours", "{0}: the schedule '{1}' is not a window of hours (for example Office 08-18) and the loads run all year", "{0}: der Zeitplan '{1}' ist kein Stundenfenster (zum Beispiel Büro 08-18), die Lasten laufen ganzjährig"),
    ("no-ventilation", "{0}: the ventilation of a space that is neither heated nor cooled is not written", "{0}: die Lüftung eines weder beheizten noch gekühlten Raums wird nicht geschrieben"),
    ("more-notes", "{0} further notes are not listed", "{0} weitere Hinweise sind nicht aufgeführt"),
];

fn text(table: &'static [(&str, &str, &str)], code: &str, german: bool) -> Option<&'static str> {
    table.iter().find(|row| row.0 == code).map(|row| if german { row.2 } else { row.1 })
}

/// 🔤️ The argument that tells two notes of one group apart, and the argument that names a kind of item.
fn roles(code: &str) -> (usize, Option<usize>) {
    match code {
        "classification-code-twice" | "classification-parent-missing" => (1, None),
        "type-unrated-no-layers" | "type-unrated-incomplete-layer" => (1, Some(0)),
        "no-thermal-data" | "fenestration-merged" => (0, Some(1)),
        _ => (0, None),
    }
}

fn filled(template: &str, args: &[String]) -> String {
    args.iter().enumerate().fold(template.to_string(), |text, (index, arg)| text.replace(&format!("{{{index}}}"), arg))
}

fn listed(subjects: &[&str]) -> String {
    let mut list = subjects.iter().take(MAXIMUM_SUBJECTS).copied().collect::<Vec<_>>().join(", ");
    if subjects.len() > MAXIMUM_SUBJECTS {
        list.push_str(&format!(", +{}", subjects.len() - MAXIMUM_SUBJECTS));
    }
    list
}

fn line(note: &Note, subjects: &[&str], german: bool) -> String {
    let mut args = note.args.clone();
    let sentence = if note.kind.is_empty() {
        let (subject, kind) = roles(&note.code);
        if let Some(arg) = kind.and_then(|index| args.get_mut(index)) {
            if let Some(name) = text(KINDS, arg, german) {
                *arg = name.to_string();
            }
        }
        if let Some(arg) = args.get_mut(subject) {
            *arg = listed(subjects);
        }
        filled(text(NOTES, &note.code, german).unwrap_or(&note.code), &args)
    } else {
        let kind = text(KINDS, &note.kind, german).unwrap_or(&note.kind);
        format!("{kind} {}: {}", listed(subjects), filled(text(SKIPPED, &note.code, german).unwrap_or(&note.code), &args))
    };
    if subjects.len() > 1 { format!("{sentence} (×{})", subjects.len()) } else { sentence }
}

/// 📋️ The lines of a report in German or English: one line per group of notes that differ only in their subject, at most
/// [`MAXIMUM_LINES`] lines and one more that counts the groups left out.
pub fn render(notes: &[Note], german: bool) -> Vec<String> {
    let mut groups: Vec<(&Note, Vec<&str>)> = Vec::new();
    let mut known: BTreeMap<Note, usize> = BTreeMap::new();
    for note in notes {
        let mut key = note.clone();
        let subject = if note.kind.is_empty() {
            key.args.get_mut(roles(&note.code).0).map(|arg| {
                arg.clear();
                note.args[roles(&note.code).0].as_str()
            })
        } else {
            key.subject.clear();
            Some(note.subject.as_str())
        };
        let index = *known.entry(key).or_insert_with(|| {
            groups.push((note, Vec::new()));
            groups.len() - 1
        });
        groups[index].1.push(subject.unwrap_or_default());
    }
    let mut lines: Vec<String> = groups.iter().take(MAXIMUM_LINES).map(|(note, subjects)| line(note, subjects, german)).collect();
    if groups.len() > MAXIMUM_LINES {
        lines.push(line(&Note::new("more-notes").arg((groups.len() - MAXIMUM_LINES).to_string()), &[&(groups.len() - MAXIMUM_LINES).to_string()], german));
    }
    lines
}

/// 🌐️ One note in both languages, for a reader whose language is not known.
pub fn bilingual(note: &Note) -> String {
    let notes = std::slice::from_ref(note);
    format!("{}\n{}", render(notes, false).concat(), render(notes, true).concat())
}
