"""🗣️ Makes the remaining English-only strings of procedural 2D/3D and the flow windows bilingual: no layout authors a window title, and input and unreadable-file refusals publish en + de fault notices: bilingual-strings.py <tree>... ; refuses a tree that lacks an anchor, and writes nothing to it then."""
import json, os, re, sys

P = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/"
S = "/🏅️standards/🔖️1/🪆️subsets/✳️any/"
G2, G3 = P + "🌀️generation2d" + S, P + "🧊️generation3d" + S
F = "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" + S
PLAYBOOK = "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🦀️.rs"
VIEW, EDIT, GENERATE = "👁️viewer/🎭️modes/👁️view/🦀️.rs", "✏️editor/🎭️modes/✏️edit/🦀️.rs", "✏️editor/🎭️modes/🧬️generate/🦀️.rs"
SWI = G3 + "✏️editor/🎮️commands/🎚️set-widget-input/"
DISPATCH = G3 + "✏️editor/🎮️dispatch/🦀️.rs"
IMPORT = G3 + "✏️editor/🎮️commands/📥️import-document/🦀️.rs"
REQUEST = G3 + "✏️editor/🎮️commands/📂️import-document-request/🦀️.rs"
SCHEMA = G3 + "🧬️schema/🦀️.rs"
CRATE = "semio_s_artifact_procedural_3d_set_widget_input"

WORDS = """A referenced vertex cannot be removed|Ein referenzierter Eckpunkt kann nicht entfernt werden
Asset is in use|Das Asset wird verwendet
Asset table is invalid|Die Asset-Tabelle ist ungültig
Attribute fields have no move destination|Attributfelder haben kein Verschiebeziel
Boolean input must be true or false|Eine boolesche Eingabe muss wahr oder falsch sein
Choose a Construct Mesh input or its connected source|Wählen Sie eine Eingabe von „Netz konstruieren“ oder deren verbundene Quelle
Choose a PNG or JPEG texture|Wählen Sie eine PNG- oder JPEG-Textur
Choose a boolean value|Wählen Sie einen booleschen Wert
Choose a canonical list index|Wählen Sie einen gültigen Listenindex
Choose a canonical material field|Wählen Sie ein gültiges Materialfeld
Choose a coordinate to edit|Wählen Sie eine zu bearbeitende Koordinate
Choose a finite material value|Wählen Sie einen endlichen Materialwert
Choose a list item|Wählen Sie ein Listenelement
Choose a material field|Wählen Sie ein Materialfeld
Choose a mesh coordinate, face or attribute|Wählen Sie eine Netzkoordinate, eine Fläche oder ein Attribut
Choose a mesh destination|Wählen Sie ein Ziel im Netz
Choose a mesh list|Wählen Sie eine Netzliste
Choose a mesh list item|Wählen Sie ein Element der Netzliste
Choose a mesh list operation|Wählen Sie eine Netzlisten-Aktion
Choose a mesh source|Wählen Sie eine Netzquelle
Choose a non-negative integer index|Wählen Sie einen nicht negativen ganzzahligen Index
Choose a plane origin or normal coordinate|Wählen Sie eine Koordinate des Ebenenursprungs oder der Normalen
Choose a primitive material field|Wählen Sie ein einfaches Materialfeld
Choose a primitive mesh field|Wählen Sie ein einfaches Netzfeld
Choose a primitive mesh field to edit|Wählen Sie ein einfaches Netzfeld zum Bearbeiten
Choose a registered variable type|Wählen Sie einen registrierten Variablentyp
Choose a structured mesh field|Wählen Sie ein strukturiertes Netzfeld
Choose a texture table|Wählen Sie eine Texturtabelle
Choose a unique asset name|Wählen Sie einen eindeutigen Asset-Namen
Choose a unique attribute name|Wählen Sie einen eindeutigen Attributnamen
Choose an artifact-owned export format|Wählen Sie ein Exportformat dieses Artefakts
Choose an asset|Wählen Sie ein Asset
Choose an asset field|Wählen Sie ein Asset-Feld
Choose an attribute|Wählen Sie ein Attribut
Choose an attribute action|Wählen Sie eine Attribut-Aktion
Choose an attribute domain|Wählen Sie eine Attribut-Domäne
Choose an attribute type|Wählen Sie einen Attributtyp
Choose an editable mesh list|Wählen Sie eine bearbeitbare Netzliste
Choose an existing asset|Wählen Sie ein vorhandenes Asset
Choose an existing attribute|Wählen Sie ein vorhandenes Attribut
Choose an existing material|Wählen Sie ein vorhandenes Material
Choose an existing mesh source|Wählen Sie eine vorhandene Netzquelle
Choose an existing primitive attribute sample|Wählen Sie einen vorhandenen einfachen Attributwert
Choose an existing widget|Wählen Sie einen vorhandenen Knoten
Choose the item destination|Wählen Sie das Ziel des Elements
Collection exceeds its type or size bounds|Die Sammlung überschreitet ihre Typ- oder Größengrenzen
Collection item type does not match its port|Der Elementtyp der Sammlung passt nicht zum Anschluss
Connect a compatible output to this input|Verbinden Sie einen passenden Ausgang mit dieser Eingabe
Every vertex already belongs to this face|Jeder Eckpunkt gehört bereits zu dieser Fläche
Input must be a contiguous homogeneous list|Die Eingabe muss eine lückenlose, gleichartige Liste sein
Input must be a finite number|Die Eingabe muss eine endliche Zahl sein
Input text chunk is invalid|Ein Teil des Eingabetexts ist ungültig
Input text exceeds 1 MiB|Der Eingabetext ist größer als 1 MiB
Input text page is missing or too large|Eine Seite des Eingabetexts fehlt oder ist zu groß
Invalid list operation or item index|Ungültige Listen-Aktion oder ungültiger Elementindex
Item destination is outside the list|Das Ziel des Elements liegt außerhalb der Liste
List index exceeds its bound|Der Listenindex überschreitet seine Grenze
List length does not match the port cardinality|Die Listenlänge passt nicht zur Kardinalität des Anschlusses
Mesh attribute cardinality is invalid|Die Anzahl der Netzattributwerte ist ungültig
Mesh attribute domain is invalid|Die Domäne des Netzattributs ist ungültig
Mesh attribute is invalid|Das Netzattribut ist ungültig
Mesh attribute sample is unavailable|Der Netzattributwert ist nicht verfügbar
Mesh attribute samples are invalid|Die Netzattributwerte sind ungültig
Mesh attributes are invalid|Die Netzattribute sind ungültig
Mesh destinations belong to move actions|Netzziele gehören nur zu Verschiebe-Aktionen
Mesh face index is invalid|Der Flächenindex des Netzes ist ungültig
Mesh face is invalid|Die Netzfläche ist ungültig
Mesh faces are unavailable|Die Netzflächen sind nicht verfügbar
Mesh field no longer exists|Das Netzfeld ist nicht mehr vorhanden
Mesh index is invalid|Der Netzindex ist ungültig
Mesh list actions have no primitive value|Netzlisten-Aktionen haben keinen einfachen Wert
Mesh source exceeds 16 MiB|Die Netzquelle ist größer als 16 MiB
Mesh source is invalid|Die Netzquelle ist ungültig
Mesh source must be text|Die Netzquelle muss Text sein
Mesh vertices are unavailable|Die Netz-Eckpunkte sind nicht verfügbar
Only editing an item has a coordinate|Nur das Bearbeiten eines Elements hat eine Koordinate
Only moving an item has a destination|Nur das Verschieben eines Elements hat ein Ziel
Only structured mesh fields have a path|Nur strukturierte Netzfelder haben einen Pfad
Plane input must contain a point origin and vector normal|Eine Ebene braucht einen Punkt als Ursprung und einen Vektor als Normale
Plane input must contain finite coordinates|Eine Ebene braucht endliche Koordinaten
Scalar input has no coordinates|Eine skalare Eingabe hat keine Koordinaten
Scalar input has no list operation|Eine skalare Eingabe hat keine Listen-Aktion
Select a collection input|Wählen Sie eine Sammlungseingabe
Select a supported collection type|Wählen Sie einen unterstützten Sammlungstyp
Select an operator input or a text source|Wählen Sie eine Operator-Eingabe oder eine Textquelle
Structured mesh fields use their declared path|Strukturierte Netzfelder verwenden ihren deklarierten Pfad
Texture bytes are replaced by file import|Texturdaten werden durch einen Dateiimport ersetzt
Texture coordinates are invalid|Die Texturkoordinaten sind ungültig
Texture import exceeds its bounds|Der Texturimport überschreitet seine Grenzen
Texture sampler is invalid|Der Textur-Sampler ist ungültig
Texture samplers are invalid|Die Textur-Sampler sind ungültig
The selected operator input is unavailable|Die gewählte Operator-Eingabe ist nicht verfügbar
The selected widget no longer exists|Der gewählte Knoten ist nicht mehr vorhanden
This input is connected; edit its source or disconnect it first|Diese Eingabe ist verbunden; bearbeiten Sie ihre Quelle oder trennen Sie sie zuerst
Too many input text pages|Zu viele Seiten Eingabetext
Unsupported collection type|Nicht unterstützter Sammlungstyp
Unsupported input schema|Nicht unterstütztes Eingabeschema
Unsupported item type|Nicht unterstützter Elementtyp
Variable connection port is unavailable|Der Anschluss der Variablenverbindung ist nicht verfügbar
Variable connection target is unavailable|Das Ziel der Variablenverbindung ist nicht verfügbar
Variable type does not match its connected ports|Der Variablentyp passt nicht zu den verbundenen Anschlüssen
Widget facet does not match its target or field|Die Knoteneigenschaft passt nicht zu ihrem Ziel oder Feld
Widget metadata has no list operation or coordinate|Knoten-Metadaten haben weder Listen-Aktion noch Koordinate
Widget metadata requires 1 to 256 characters|Knoten-Metadaten brauchen 1 bis 256 Zeichen
Choose an integer within the input bounds|Wählen Sie eine ganze Zahl innerhalb der Grenzen der Eingabe
Unknown list operation|Unbekannte Listen-Aktion
Choose a widget|Wählen Sie einen Knoten
Choose an input|Wählen Sie eine Eingabe
Input value is missing|Der Eingabewert fehlt
Unknown widget facet|Unbekannte Knoteneigenschaft
Choose a bounded field name|Wählen Sie einen Feldnamen innerhalb der Grenzen
{key} must be a finite number|{key} muss eine endliche Zahl sein
{key} must be text|{key} muss Text sein
{key} must be an integer from 1 to {maximum}|{key} muss eine ganze Zahl von 1 bis {maximum} sein
Center requires three coordinates|Der Mittelpunkt braucht drei Koordinaten
Center coordinates must be finite|Die Koordinaten des Mittelpunkts müssen endlich sein
Point inputs require three coordinates|Punkteingaben brauchen drei Koordinaten
Point inputs must be finite|Punkteingaben müssen endlich sein
Knife points require three coordinates|Messerpunkte brauchen drei Koordinaten
Knife points must be finite mesh coordinates|Messerpunkte müssen endliche Netzkoordinaten sein
Invalid generation field index|Ungültiger Index des Generierungsfelds
Choose a complete texture target|Wählen Sie ein vollständiges Texturziel"""
WORDS = [line.split("|") for line in WORDS.split("\n")]

FAULT_CODE = '''
//#region 🗣️InputFaults
/// 🗣️ The English template and German wording of every input refusal (`🗣️input-faults/🔣️.json`).
fn input_fault_words() -> &'static [(String, String)] {
    static WORDS: std::sync::LazyLock<Vec<(String, String)>> = std::sync::LazyLock::new(|| {
        use semio_framework_pack_json::Value;
        let table = semio_framework_pack_json::parse(include_str!("🗣️input-faults/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the input fault table parses");
        let rows = table.get("faults").and_then(Value::as_array).expect("the input fault table lists faults");
        rows.iter().map(|row| { let text = |language: &str| row.get(language).and_then(Value::as_str).expect("every input fault is worded in both languages").to_string(); (text("en"), text("de")) }).collect()
    });
    &WORDS
}

/// 🧯️ An input refusal whose notice the shell words in the viewer's language.
pub fn input_fault(reason: impl Into<String>) -> Fault { input_fault_with(&reason.into(), &[]) }

/// 🧩️ [`input_fault`] of a template with `{name}` values; a reason the table does not know is named invalid input in German.
pub fn input_fault_with(template: &str, values: &[(&str, String)]) -> Fault {
    let fill = |text: &str| values.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
    let german = input_fault_words().iter().find(|(english, _)| english == template).map_or("Die Eingabe ist ungültig.", |(_, german)| german.as_str());
    let english = fill(template);
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(semio_s_artifact_procedural_3d_model::GENERATION3D_INPUT_INVALID), english.clone()).with_param("reason.en", english).with_param("reason.de", fill(german))
}
//#endregion 🗣️InputFaults
'''

SWI_TEST = '''
/// 🗣️ LAW: every input refusal of the fixture publishes a notice worded in both languages.
#[test]
fn input_refusals_publish_an_english_and_a_german_notice() {
    use semio_framework::{Locale, Terminology};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗣️input-faults/🔣️.json")).unwrap();
    let notices = semio_framework::fault_notice_definitions(semio_s_artifact_procedural_3d_model::generation3d_document_fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&notices), Vec::new());
    for case in fixture["cases"].as_array().unwrap() {
        let values: Vec<(&str, String)> = case["values"].as_object().unwrap().iter().map(|(name, value)| (name.as_str(), value.as_str().unwrap().to_string())).collect();
        let fault = input_fault_with(case["template"].as_str().unwrap(), &values);
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let text = semio_framework::fault_notice_text(&notices, semio_s_artifact_procedural_3d_model::GENERATION3D_INPUT_INVALID, fault.params.as_deref(), Terminology::Native, locale);
            assert_eq!(text.as_deref(), case[key].as_str(), "{case}");
        }
    }
}
'''
CASES = {"cases": [
    {"template": "Choose a widget", "values": {}, "en": "Choose a widget", "de": "Wählen Sie einen Knoten"},
    {"template": "{key} must be an integer from 1 to {maximum}", "values": {"key": "cuts", "maximum": "256"}, "en": "cuts must be an integer from 1 to 256", "de": "cuts muss eine ganze Zahl von 1 bis 256 sein"},
    {"template": "This input is connected; edit its source or disconnect it first", "values": {}, "en": "This input is connected; edit its source or disconnect it first", "de": "Diese Eingabe ist verbunden; bearbeiten Sie ihre Quelle oder trennen Sie sie zuerst"},
    {"template": "trailing characters at line 1", "values": {}, "en": "trailing characters at line 1", "de": "Die Eingabe ist ungültig."}]}

def title_test():
    return '\n/// 🏷️ LAW: the layout authors no window title, so every window is named by its localized kind label.\n#[test]\nfn the_layout_authors_no_window_title() {\n    assert!(!format!("{:?}", layout()).contains("title: Some("));\n}\n'

def transform(tree):
    out, new = {}, {}
    def read(path):
        if path not in out: out[path] = open(f"{tree}/{path}", encoding="utf-8").read()
        return out[path]
    def sub(path, old, replacement, count=1):
        text = read(path)
        found = text.count(old)
        assert found == count if count else found > 0, (tree, path, found, old[:100])
        out[path] = text.replace(old, replacement)
    def titles(path):
        text = read(path)
        text, many = re.subn(r'Some\(&\[\s*(?:"[^"]*"\.into\(\),?\s*)+\]\)', "None", text)
        text, one = re.subn(r'title: Some\("[^"]*"\.into\(\)\)', "title: None", text)
        assert many + one == 1, (tree, path, "titles", many, one)
        out[path] = text
    for base in (G2, G3, F):
        for mode in (VIEW, EDIT, GENERATE): titles(base + mode)
    titles(PLAYBOOK)
    for base in (G2, G3):
        test = base + "✏️editor/🎭️modes/🧬️generate/🧪️tests/🔬️unit/🦀️.rs"
        assert "the_layout_authors_no_window_title" not in read(test), (tree, test, "already applied")
        out[test] = read(test) + title_test()

    sub(SCHEMA, 'pub const GENERATION3D_WIDGET_ADD: &str = "generation3d.widget.add";\n', 'pub const GENERATION3D_WIDGET_ADD: &str = "generation3d.widget.add";\n/// ⌨️ The refusal code of an input the editor cannot take; its `{reason}` is worded per language.\npub const GENERATION3D_INPUT_INVALID: &str = "generation3d.input.invalid";\n/// 📥️ The refusal code of a file whose bytes are not the format its name claims.\npub const GENERATION3D_IO_UNREADABLE: &str = "generation3d.io.unreadable";\n')
    sub(SCHEMA, "LazyLock<[(&str, LocalizedLabel); 4]> = std::sync::LazyLock::new(|| {\n        [\n            (GENERATION3D_CHILD_PROJECTION,", 'LazyLock<[(&str, LocalizedLabel); 6]> = std::sync::LazyLock::new(|| {\n        [\n            (GENERATION3D_INPUT_INVALID, LocalizedLabel::native("{reason}", "{reason}")),\n            (GENERATION3D_IO_UNREADABLE, LocalizedLabel::native("The file could not be read in the format its name claims.", "Die Datei konnte nicht in dem Format gelesen werden, das ihr Name angibt.")),\n            (GENERATION3D_CHILD_PROJECTION,')

    main = SWI + "🦀️.rs"
    sub(main, ".map_err(Fault::from)?.into_iter().collect()))", ".map_err(input_fault)?.into_iter().collect()))")
    sub(main, '#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]', FAULT_CODE.lstrip("\n") + '\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]')
    test = SWI + "🧪️tests/🔬️unit/🦀️.rs"
    out[test] = read(test) + SWI_TEST
    new[SWI + "🗣️input-faults/🔣️.json"] = json.dumps({"faults": [{"en": en, "de": de} for en, de in WORDS]}, ensure_ascii=False, indent=2) + "\n"
    new[SWI + "🧪️tests/🧫️fixtures/🗣️input-faults/🔣️.json"] = json.dumps(CASES, ensure_ascii=False, indent=2) + "\n"

    text = read(DISPATCH)
    text, plain = re.subn(r'Fault::from\("((?!original reply)[^"]*)"\)', lambda m: f'set_widget_input::input_fault("{m[1]}")', text)
    text, keyed = re.subn(r'Fault::from\(format!\("(\{key\} must be (?:a finite number|text))"\)\)', lambda m: f'set_widget_input::input_fault_with("{m[1]}", &[("key", key.to_string())])', text)
    text, ranged = re.subn(r'Fault::from\(format!\("(\{key\} must be an integer from 1 to \{maximum\})"\)\)', lambda m: f'set_widget_input::input_fault_with("{m[1]}", &[("key", key.to_string()), ("maximum", maximum.to_string())])', text)
    assert (keyed, ranged) == (2, 1) and plain >= 15, (tree, "dispatch", plain, keyed, ranged)
    out[DISPATCH] = text
    sub(DISPATCH, '.ok_or_else(|| set_widget_input::input_fault("Input value is missing"))?).map_err(Fault::from)?', '.ok_or_else(|| set_widget_input::input_fault("Input value is missing"))?).map_err(set_widget_input::input_fault)?')

    for path in (IMPORT, REQUEST):
        sub(path, 'Fault::from("Choose a complete texture target")', f'{CRATE}::input_fault("Choose a complete texture target")')
    sub(IMPORT, ".map_err(Fault::from)?", f".map_err({CRATE}::input_fault)?", 2)
    sub(REQUEST, ".map_err(Fault::from)?", f".map_err({CRATE}::input_fault)?", 1)
    sub(IMPORT, 'import_fault("generation3d.io.import", error.to_string())', "import_fault(semio_s_artifact_procedural_3d_model::GENERATION3D_IO_UNREADABLE, error.to_string())", 0)

    known = {en for en, _ in WORDS}
    used = set(re.findall(r'(?:Err\(|ok_or\(|ok_or_else\(\|\|\s*(?:format!\()?|map_err\(\|[a-z_]*\|\s*(?:format!\()?)"((?:[^"\\]|\\.)*)"', out[main].split("//#region 🗣️InputFaults")[0]))
    used |= set(re.findall(r'input_fault(?:_with)?\("([^"]*)"', out[DISPATCH] + out[IMPORT] + out[REQUEST]))
    assert not used - known, (tree, "unworded input refusals", sorted(used - known))
    return out, new

results = {tree: transform(tree) for tree in sys.argv[1:]}
for tree, (out, new) in results.items():
    for path, text in {**out, **new}.items():
        os.makedirs(os.path.dirname(f"{tree}/{path}"), exist_ok=True)
        open(f"{tree}/{path}", "w", encoding="utf-8").write(text)
    print("done", tree, len(out), "changed", len(new), "new")
