# 🧩️ Flow extensions / Flow-Erweiterungen

[English](#english) · [Deutsch](#deutsch)

## English

A Flow extension is one folder here. Its manifest says everything Flow shows and evaluates for it, so no file outside the folder names it.

### Create

Run in the repository root:

```sh
repo ./✏️s/🔌️plugins/🌊️flow/📦️packages/🟦️typescript/📜️script.ts extension-create <name> --en "<title>" --de "<title>" [--icon <emoji>] [--language en|de]
```

`<name>` is the extension's id: lowercase letters, digits and single hyphens, at most 32 characters. The command writes `<emoji><name>/` with every file, or nothing: it refuses an existing name and leaves no trace when cancelled. It reports each file as it writes it.

| File | Holds |
|---|---|
| `Cargo.toml` | the extension's own Cargo workspace |
| `🦀️.rs` | operators, manifest and bundle |
| `📦️packages/🦀️rust` | crate, `test` and `package` targets |
| `🧩️component` | the component built from the crate, with `[package.metadata.semio]` |
| `🌐️translations/🔣️.json` | English and German texts |
| `🧪️tests` | shared cases (`🧫️fixtures`), the Rust test and the TypeScript check |

### Declare

An operator is one declaration and one function:

```rust
immediate_operator!(
    /// ✖️ Multiplies a number by two.
    Double, |input| Ok(outputs([("doubled", number(read_number(input, "value")? * 2.0)?)]))
);
```

In `register`, describe it with an `OperatorInfo`: id `<name>.<camelCase>`, `code`, `abbreviation`, `name` and `full_name` per channel, value types, a default for optional inputs, an emoji and a palette group. An output never has the name of an input. Work that grows with its input implements `Operator` with a job, for progress and cancellation.

The written extension is a working example of every member below: a value type with converters, a slider and a choice, three displays, a template, translations and two palette groups.

`extension_manifest` takes the registry, the translations file and these members:

| Member | Declares | Example |
|---|---|---|
| operators | from the registry | `registry.register_operator(info, implementations, &["number"])` |
| schemas | value schemas of the registry | `registry.register_schema(Schema { id: "mesh".into(), module: "brep".into(), name: "Polygon Mesh".into(), icon: "emoji:🥽️".into(), summary: "Indexed polygons".into(), fields: vec![FieldSpec::new("data", ValueType::Text)] })` |
| `conversions` | the operator Flow evaluates when a wire joins two types; one direct step | `FlowConversion { from: "text".into(), to: "number".into(), operator: "<name>.parse".into() }` |
| `controls` | the control of an input: `Slider, Number, Toggle, Text, Choice, Color, Date, Button, File` with `min`, `max`, `step`, `choices`, `accept` | `FlowControl { operator: "<name>.double".into(), channel: "value".into(), kind: FlowControlKind::Slider, min: Some(0.0), max: Some(100.0), step: Some(1.0), choices: Vec::new(), accept: Vec::new() }` |
| `displays` | how an output channel, or a value type, is shown: `Text, Number, Table, Chart, Image, Color, Geometry, Tree` | `FlowDisplay { kind: FlowDisplayKind::Number, operator: Some("<name>.double".into()), channel: Some("doubled".into()), value_type: None }` |
| `templates` | a named cluster in the palette, its graph as data; its name is its translation | `FlowTemplate { id: "<name>.example".into(), tree }` with a `neural_engine::Tree` |
| translations | the file `🌐️translations/🔣️.json` | see below |

A member that is wrong or takes an id another extension owns is left out and shown as a diagnostic in the palette; the rest of the extension loads.

### Install, update, disable, remove

`package` writes the extension package. The Extensions panel installs it from a file or a URL, also while a document is open; installing the same id again updates it, and the switch disables it without removing it. The nodes of a disabled or removed extension keep their label, parameters and wires, name the missing extension and work again when it returns.

The store refuses a package without a version number (such as `1.0.0`) or without a WebAssembly component, and keeps the installed one. An extension that requires another Flow version contributes nothing and says why. A converter must take the source type on its first input and give the target type on its first output; no extension can take over an operator of Flow or of an extension that sorts before it by id.

### Translate

`🌐️translations/🔣️.json` is keyed by operator, schema and template id. Each entry may hold `name`, `summary`, `group`, `channels` and `choices`; every text has `en` and `de`, and neither is a fallback for the other.

```json
{ "<name>.double": { "name": { "en": "Double", "de": "Verdoppeln" }, "channels": { "value": { "en": "Value", "de": "Wert" } } } }
```

### Test

Add a normal, an edge and a refusal case per operator to `🧪️tests/🧫️fixtures/🔣️.json`, and compute the same cases independently in `🧪️tests/🟦️.ts`.

```sh
repo test-file ✏️s/🔌️plugins/🌊️flow/🧩️extensions/<folder>/🧪️tests/🟦️.ts
repo ./✏️s/🔌️plugins/🌊️flow/🧩️extensions/<folder>/📦️packages/🦀️rust/📜️script.ts test
```

### Preview

```sh
repo dev playground flow react prototype
```

The catalogue finds the extension by its folder. The public playground of `🏢️semio-tech/🎡️play` lists its components by hand in its `📋️project.json`; add the extension there to publish it.

## Deutsch

Eine Flow-Erweiterung ist ein Ordner hier. Ihr Manifest sagt alles, was Flow für sie anzeigt und auswertet; keine Datei außerhalb des Ordners nennt sie.

### Anlegen

Im Wurzelverzeichnis des Repositorys ausführen:

```sh
repo ./✏️s/🔌️plugins/🌊️flow/📦️packages/🟦️typescript/📜️script.ts extension-create <name> --en "<Titel>" --de "<Titel>" [--icon <Emoji>] [--language en|de]
```

`<name>` ist die Kennung der Erweiterung: Kleinbuchstaben, Ziffern und einzelne Bindestriche, höchstens 32 Zeichen. Der Befehl schreibt `<Emoji><name>/` mit allen Dateien oder gar nichts: Einen vorhandenen Namen lehnt er ab, und nach einem Abbruch bleibt nichts zurück. Er meldet jede Datei, sobald er sie schreibt.

| Datei | Enthält |
|---|---|
| `Cargo.toml` | den eigenen Cargo-Workspace der Erweiterung |
| `🦀️.rs` | Operatoren, Manifest und Bündel |
| `📦️packages/🦀️rust` | Crate und die Ziele `test` und `package` |
| `🧩️component` | die aus der Crate gebaute Komponente mit `[package.metadata.semio]` |
| `🌐️translations/🔣️.json` | englische und deutsche Texte |
| `🧪️tests` | gemeinsame Fälle (`🧫️fixtures`), den Rust-Test und die Gegenprobe in TypeScript |

### Deklarieren

Ein Operator ist eine Deklaration und eine Funktion (Beispiel oben). In `register` beschreibt ihn ein `OperatorInfo`: Kennung `<name>.<camelCase>`, je Kanal `code`, `abbreviation`, `name` und `full_name`, Werttypen, ein Vorgabewert für optionale Eingänge, ein Emoji und eine Gruppe der Palette. Ein Ausgang trägt nie den Namen eines Eingangs. Arbeit, die mit der Eingabe wächst, implementiert `Operator` mit einem Job, damit es Fortschritt und Abbruch gibt.

Die angelegte Erweiterung ist ein lauffähiges Beispiel für jeden Bestandteil: ein Werttyp mit Umwandlern, ein Regler und eine Auswahl, drei Anzeigen, eine Vorlage, Übersetzungen und zwei Gruppen der Palette.

`extension_manifest` nimmt die Registry, die Übersetzungsdatei und diese Bestandteile (Beispiele in der englischen Tabelle):

| Bestandteil | Deklariert |
|---|---|
| operators, schemas | Operatoren und Wertschemata der Registry |
| `conversions` | den Operator, den Flow auswertet, wenn eine Verbindung zwei Typen verbindet; nur ein direkter Schritt |
| `controls` | das Bedienelement eines Eingangs: `Slider, Number, Toggle, Text, Choice, Color, Date, Button, File` mit `min`, `max`, `step`, `choices`, `accept` |
| `displays` | die Darstellung eines Ausgabekanals oder Werttyps: `Text, Number, Table, Chart, Image, Color, Geometry, Tree` |
| `templates` | benannte Cluster in der Palette, der Graph als Daten; der Name ist ihre Übersetzung |
| translations | die Datei `🌐️translations/🔣️.json` |

Ein fehlerhafter Bestandteil oder eine Kennung, die einer anderen Erweiterung gehört, wird ausgelassen und in der Palette als Diagnose angezeigt; der Rest der Erweiterung wird geladen.

### Installieren, aktualisieren, deaktivieren, entfernen

`package` schreibt das Erweiterungspaket. Das Erweiterungen-Panel installiert es aus einer Datei oder einer URL, auch während ein Dokument geöffnet ist; dieselbe Kennung erneut zu installieren aktualisiert sie, und der Schalter deaktiviert sie, ohne sie zu entfernen. Die Knoten einer deaktivierten oder entfernten Erweiterung behalten Beschriftung, Parameter und Verbindungen, nennen die fehlende Erweiterung und arbeiten wieder, sobald sie zurückkehrt.

Der Store lehnt ein Paket ohne Versionsnummer (wie `1.0.0`) oder ohne WebAssembly-Komponente ab und behält das installierte. Eine Erweiterung, die eine andere Flow-Version verlangt, steuert nichts bei und sagt warum. Ein Umwandler muss am ersten Eingang den Quelltyp annehmen und am ersten Ausgang den Zieltyp liefern; keine Erweiterung kann einen Operator von Flow oder einer nach Kennung früheren Erweiterung übernehmen.

### Übersetzen

`🌐️translations/🔣️.json` ist nach Kennungen von Operatoren, Schemata und Vorlagen geordnet. Jeder Eintrag kann `name`, `summary`, `group`, `channels` und `choices` enthalten; jeder Text hat `en` und `de`, keines ist Ersatz für das andere.

### Testen

Je Operator einen Normalfall, einen Randfall und eine Ablehnung in `🧪️tests/🧫️fixtures/🔣️.json` eintragen und dieselben Fälle in `🧪️tests/🟦️.ts` unabhängig berechnen.

```sh
repo test-file ✏️s/🔌️plugins/🌊️flow/🧩️extensions/<Ordner>/🧪️tests/🟦️.ts
repo ./✏️s/🔌️plugins/🌊️flow/🧩️extensions/<Ordner>/📦️packages/🦀️rust/📜️script.ts test
```

### Vorschau

```sh
repo dev playground flow react prototype
```

Der Katalog findet die Erweiterung über ihren Ordner. Der öffentliche Playground in `🏢️semio-tech/🎡️play` führt seine Komponenten von Hand in seiner `📋️project.json`; dort ergänzen, um die Erweiterung zu veröffentlichen.
