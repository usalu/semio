"""🥇️ Writes `top.json`: the most seen one-language sentences in both languages, to be applied after the turn-8 groups.

Run from the root of a tree in which `core`, `build`, `codes`, `exits` and `receipts` are applied (or a copy of it);
`--live` names the tree whose line numbers the table below was read from (default: the current one)."""
import json, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules"
after = pathlib.Path.cwd() / M
before = pathlib.Path(sys.argv[sys.argv.index("--live") + 1]) / M if "--live" in sys.argv else after
INVOCATION = "invocation.voice()"
PROCESS = "semio_framework_repo_outcome::Voice::of_process(&[])"
T = "⌨️cli/🧭️repo-cli/🚦️verbs/"
P = "🎛️dashboard/⚙️preferences/"


def same(prefix, numbers, en, de):
    return [(prefix, number, en, de) for number in numbers]


PATH = ("missing section path", "Abschnittspfad fehlt")
CONTROL = ("{name} needs a cancellable process", "{name} braucht einen abbrechbaren Prozess")
TWICE = ("--repo is given twice", "--repo ist doppelt angegeben")
PLATFORM = ("The replica runs on macOS, Linux and Windows, not on {other}", "Die Replik läuft auf macOS, Linux und Windows, nicht auf {other}")
RUNTIME = [
    (252, "The runtime must lie outside the replaceable tools partition.", "Die Laufzeit muss außerhalb der austauschbaren Werkzeugpartition liegen."),
    (808, "Cannot bind the runtime registry to this checkout.", "Die Laufzeitregistratur lässt sich nicht an diese Arbeitskopie binden."),
    (916, "Waiting for the runtime failed: {error}", "Das Warten auf die Laufzeit ist fehlgeschlagen: {error}"),
    (923, "The runtime cannot be started: {error}", "Die Laufzeit lässt sich nicht starten: {error}"),
]

V = [
    (T + "🎫️ticket-verbs", 36, "The goal is missing. Name it with --goal <goal-id>.", "Das Ziel fehlt. Mit --goal <goal-id> angeben."),
    (T + "🎫️ticket-verbs", 65, "The ticket path is missing (use YYYY/MM/DD/SLUG or the flags).", "Der Ticketpfad fehlt (JJJJ/MM/TT/SLUG oder die Schalter verwenden)."),
    (T + "🎫️ticket-verbs", 107, "The ticket path is missing.", "Der Ticketpfad fehlt."),
    (T + "🎫️ticket-verbs", 126, "The ticket path must have the form YYYY/MM/DD/SLUG.", "Der Ticketpfad muss die Form JJJJ/MM/TT/SLUG haben."),
    (T + "🎫️ticket-verbs", 196, "The ticket status is open or closed.", "Der Ticketstatus ist open (offen) oder closed (geschlossen)."),
    (T + "🎫️ticket-verbs", 205, "A dated ticket path is required.", "Ein Ticketpfad mit Datum ist nötig."),
    (T + "🎫️ticket-verbs", 208, "Give the ticket path or --slug.", "Den Ticketpfad oder --slug angeben."),
    (T + "🎫️ticket-verbs", 215, "Give the whole ticket date, or --slug alone.", "Entweder das ganze Ticketdatum oder nur --slug angeben."),
    (T + "📁️artifact-verbs", 20, "The source or the target is missing.", "Quelle oder Ziel fehlt."),
    (T + "📁️artifact-verbs", 62, "The file or the name is missing.", "Datei oder Name fehlt."),
    (T + "📁️artifact-verbs", 76, "The file or the names are missing.", "Datei oder Namen fehlen."),
    (T + "📁️artifact-verbs", 85, "The file or the name is missing.", "Datei oder Name fehlt."),
    (T + "📁️artifact-verbs", 96, "The source, the target section or the target file is missing.", "Quelle, Zielabschnitt oder Zieldatei fehlt."),
    (T + "📁️artifact-verbs", 110, "The source file, the source section or the target file is missing.", "Quelldatei, Quellabschnitt oder Zieldatei fehlt."),
    *same(T + "📁️artifact-verbs", (136, 148, 189), *PATH),
    (T + "📁️artifact-verbs", 198, "The file, the section or the target file is missing.", "Datei, Abschnitt oder Zieldatei fehlt."),
    (T + "📁️artifact-verbs", 213, "Unknown sync target: {}", "Unbekanntes Synchronisationsziel: {}"),
    (T + "📊️code-metric-verbs/📚️documents", 89, "Technology not found: {name}", "Technologie nicht gefunden: {name}"),
    (T + "🔁️replica-verbs/↩️undo", 15, *PLATFORM),
    (T + "🔁️replica-verbs/🪪️identity", 20, *PLATFORM),
    (T + "🔁️replica-verbs/🪪️identity", 31, "The fleet topology declares no group {group}.", "Die Flottentopologie nennt keine Gruppe {group}."),
    (T + "🌱️replica-join-verbs/🌱️seed-join", 43, "There is no replica store at {}.", "Unter {} liegt kein Replikspeicher."),
    (T + "🔌️gateway-verbs", 19, "The variables are not valid JSON: {error}", "Die Variablen sind kein gültiges JSON: {error}"),
    (T + "🏗️provision-verbs", 10, *CONTROL),
    (T + "🗂️workspace-command-verbs", 11, *CONTROL),
    (T + "🗂️workspace-command-verbs", 34, *CONTROL),
    (T + "🛠️workspace-tool-verbs", 7, *CONTROL),
    (T + "🛠️workspace-tool-verbs", 14, "The build mode is prototype or release.", "Der Build-Modus ist prototype oder release."),
    (T + "🧩️system-verbs/🔄️update", 27, "Unknown update target: {target}", "Unbekanntes Aktualisierungsziel: {target}"),
    (T + "🧩️system-verbs/🔄️update", 38, "Name exactly one directory, or directories.", "Genau eine Verzeichnisangabe ist nötig (directory oder directories)."),
    (T + "🧩️system-verbs/🔄️update", 43, "Invalid package path: {path}", "Ungültiger Paketpfad: {path}"),
    (T + "🧩️system-verbs/🔄️update", 53, "The package lies outside the checkout: {}", "Das Paket liegt außerhalb der Arbeitskopie: {}"),
    (T + "🧩️system-verbs/🔄️update", 97, "The package report exceeds its size limit.", "Der Paketbericht überschreitet seine Größengrenze."),
    (T + "🧩️system-verbs/🔄️update", 109, "Invalid NuGet package or version.", "Ungültiges NuGet-Paket oder ungültige Version."),
    (T + "🧩️system-verbs/🔄️update", 123, "The package was moved outside the checkout.", "Das Paket wurde aus der Arbeitskopie hinausverschoben."),
    (T + "🧩️system-verbs/🔄️update", 144, "Name exactly one update target.", "Genau ein Aktualisierungsziel angeben."),
    (T + "🧰️verb-support", 70, "The client is missing. Use --client <value>, a --<client-name> flag or the positional argument. Allowed: {}", "Der Client fehlt. --client <Wert>, einen Schalter --<Clientname> oder das Stellungsargument verwenden. Erlaubt: {}"),
    (T + "🧰️verb-support", 74, "The model is missing. Use --llm <value>, a --<llm-name> flag or the positional argument. Allowed: {}", "Das Modell fehlt. --llm <Wert>, einen Schalter --<Modellname> oder das Stellungsargument verwenden. Erlaubt: {}"),
    ("⌨️cli/🧭️repo-cli/🎮️command-framework", 360, "The flag {arg} needs a value.", "Der Schalter {arg} braucht einen Wert."),
    ("⌨️cli/🧭️repo-cli", 332, "Scanning the local remote cache failed: {error}", "Die Prüfung des lokalen Remote-Caches ist fehlgeschlagen: {error}"),
    *[("⌨️cli/🧭️repo-cli/🏃️script-runtime", number, en, de) for number, en, de in RUNTIME],
    ("⌨️cli/🧭️repo-cli/🚪️entrypoint", 345, *TWICE),
    ("⌨️cli/🧭️repo-cli/🚪️entrypoint", 347, "Expected: mcp [kind] [--repo <directory>] [--dry-run]", "Erwartet: mcp [Profil] [--repo <Verzeichnis>] [--dry-run]"),
    ("⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp", 21, *TWICE),
    ("⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧒️process", 39, "The registered tool cannot be recorded: {error}", "Das registrierte Werkzeug lässt sich nicht protokollieren: {error}"),
    (P[:-1], 67, "A preference event or change must be a JSON object.", "Ein Einstellungsereignis oder eine Änderung muss ein JSON-Objekt sein."),
    (P[:-1], 81, "The preference change is empty.", "Die Einstellungsänderung ist leer."),
    (P[:-1], 82, "Invalid value for {key}: {value}", "Ungültiger Wert für {key}: {value}"),
    (P[:-1], 85, "At least one key binding must be named.", "Mindestens eine Tastenbelegung muss genannt sein."),
    *same(P[:-1], (125, 134, 207), "The preference journal is larger than 1 MiB.", "Das Einstellungsprotokoll ist größer als 1 MiB."),
    (P[:-1], 138, "Preference events need consecutive revisions at version 1.", "Einstellungsereignisse brauchen fortlaufende Revisionen in Version 1."),
    (P[:-1], 239, "--{key} needs a path.", "--{key} braucht einen Pfad."),
    (P[:-1], 240, "--{key} takes no value.", "--{key} nimmt keinen Wert an."),
    (P[:-1], 241, "Unknown dashboard option --{key}", "Unbekannte Dashboard-Option --{key}"),
    (P[:-1], 321, "preferences takes show or set.", "preferences nimmt show oder set an."),
    (P + "⌨️keymap", 35, "Unknown modifier {head:?} in the key {text:?}", "Unbekannte Zusatztaste {head:?} in der Taste {text:?}"),
    (P + "⌨️keymap", 41, "A key is never empty.", "Eine Taste ist nie leer."),
    (P + "⌨️keymap", 42, "Write the space bar as `space`, not {text:?}.", "Die Leertaste als `space` schreiben, nicht als {text:?}."),
    (P + "⌨️keymap", 43, "The key {text:?} is a control character.", "Die Taste {text:?} ist ein Steuerzeichen."),
    (P + "⌨️keymap", 60, "A letter with Ctrl cannot also take Shift.", "Ein Buchstabe mit Strg kann nicht zusätzlich Umschalt haben."),
    (P + "⌨️keymap", 61, "Shift applies to letters and named keys; write the shifted character itself.", "Umschalt gilt für Buchstaben und benannte Tasten; sonst das Zeichen selbst schreiben."),
    (P + "⌨️keymap", 66, "Ctrl applies to letters and the space bar.", "Strg gilt für Buchstaben und die Leertaste."),
    (P + "⌨️keymap", 68, "A terminal sends this Ctrl letter as Tab, Enter or Backspace.", "Ein Terminal sendet diesen Strg-Buchstaben als Tab, Eingabe oder Rücktaste."),
    (P + "⌨️keymap", 213, "{text:?} only types a character; the prefix needs Ctrl, Alt or a named key.", "{text:?} tippt nur ein Zeichen; das Präfix braucht Strg, Alt oder eine benannte Taste."),
    (P + "⌨️keymap", 221, "A binding needs at least one key, or its action cannot be reached.", "Eine Belegung braucht mindestens eine Taste, sonst ist ihre Aktion unerreichbar."),
    (P + "⌨️keymap", 226, "{text:?} is listed twice.", "{text:?} steht doppelt da."),
    (P + "🌐️language", 40, "The language prompt needs three bounded bilingual lines.", "Die Sprachfrage braucht drei begrenzte zweisprachige Zeilen."),
]

K = "🎛️dashboard/🎛️console/🧠️kernel"
G = "🎛️dashboard/🎮️registry/🚀️resolve-and-launch"
I = "🎛️dashboard/🎮️registry/🪪️command-identity"
C = "🎛️dashboard/📎️connection"
RUNNING = ("already running", "läuft bereits")
CANCELLED = ("Start cancelled", "Start abgebrochen")
GREETING = ("invalid daemon greeting", "ungültige Begrüßung des Daemons")
EMPTY = ("command id {text:?} has an empty part", "Die Befehls-ID {text:?} hat einen leeren Teil")
V += [
    (K, 61, "resource history read cancelled", "Lesen des Ressourcenverlaufs abgebrochen"),
    (K, 169, "invalid dashboard token", "ungültiges Dashboard-Zugriffstoken"),
    (K, 331, "start web for local controls", "Für die lokale Steuerung zuerst web starten"),
    (K + "/🎮️control", 128, "invalid command", "ungültiger Befehl"),
    (K + "/🎮️control", 152, "process changed", "Der Prozess hat sich geändert"),
    (K + "/🎮️control", 165, *RUNNING),
    (K + "/🎮️control", 191, "missing dev URL", "Die Adresse des Entwicklungsservers fehlt"),
    (K + "/🛠️development", 72, *CANCELLED),
    (K + "/🛠️development", 88, *CANCELLED),
    (K + "/🛠️development", 100, "Invalid development launch", "Ungültiger Entwicklungsstart"),
    (K + "/🛠️development", 104, "Development task identity conflict", "Konflikt der Entwicklungsaufgaben-ID"),
    (K + "/🛠️development", 105, *RUNNING),
    (K + "/🛠️development", 108, "Invalid daemon launch result", "Ungültiges Startergebnis des Daemons"),
    (I, 39, "command id {text:?} must be one word", "Die Befehls-ID {text:?} muss ein einziges Wort sein"),
    (I, 40, "command id {text:?} needs a kind or a project before `:`", "Die Befehls-ID {text:?} braucht vor dem `:` eine Art oder ein Projekt"),
    (I, 41, *EMPTY),
    (I, 61, *EMPTY),
    (I, 114, "a quote is never closed", "Ein Anführungszeichen wird nie geschlossen"),
    (C, 135, *GREETING),
    (C, 142, "daemon greeting timed out", "Die Begrüßung des Daemons dauerte zu lange"),
    (C, 165, *GREETING),
    (C, 218, "connection queue poisoned", "Die Warteschlange der Verbindung ist nach einem Fehler unbrauchbar"),
    (C, 239, "unknown daemon frame", "unbekannter Datenblock vom Daemon"),
    (C, 273, "dashboard daemon connection unavailable", "Die Verbindung zum Dashboard-Daemon ist nicht verfügbar"),
    (C, 318, "dashboard daemon disconnected", "Der Dashboard-Daemon hat die Verbindung getrennt"),
]

PLAIN = re.compile(r'"(?:[^"\\]|\\.)*"')


def closing(text, start):
    """🔚️ The index after the parenthesis that closes the one opened at `start`, strings skipped."""
    depth, at = 0, start
    while at < len(text):
        if text[at] == '"':
            at += 1
            while text[at] != '"':
                at += 2 if text[at] == "\\" else 1
        elif text[at] == "(":
            depth += 1
        elif text[at] == ")":
            depth -= 1
            if not depth:
                return at + 1
        at += 1
    raise ValueError(text)


def rewrite(line, voice, en, de):
    """✍️ One line with its sentence replaced by `voice.say(en, de)`, format arguments kept."""
    quote = lambda value: '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'
    macro = re.search(r"\b(eprintln|println|writeln)!\(", line)
    if macro:
        end = closing(line, macro.end() - 1)
        inside = line[macro.end(): end - 1]
        stream = ""
        if macro[1] == "writeln":
            stream, inside = inside.split(", ", 1)
            stream += ", "
        literal = re.match(r'"(?:[^"\\]|\\.)*"', inside)
        rest = inside[literal.end():]
        both = f"{quote(en)}, {quote(de)}" if not rest and "{" not in en else f"&format!({quote(en)}{rest}), &format!({quote(de)}{rest})"
        return line[: macro.end()] + stream + f'"{{}}", {voice}.say({both})' + line[end - 1:]
    formatted = re.search(r'\bformat!\("', line)
    if formatted:
        end = closing(line, formatted.end() - 2)
        literal = re.match(r'"(?:[^"\\]|\\.)*"', line[formatted.end() - 1:])
        rest = line[formatted.end() - 1 + literal.end(): end - 1]
        return line[: formatted.start()] + f"{voice}.say(&format!({quote(en)}{rest}), &format!({quote(de)}{rest}))" + line[end:]
    found = next(literal for literal in PLAIN.finditer(line) if len(re.findall(r"[A-Za-z]{2,}", literal[0])) > 1 and " " in literal[0])
    text = f"{voice}.say({quote(en)}, {quote(de)})"
    captured = "{" in en
    if captured:
        text = f"{voice}.say(&format!({quote(en)}), &format!({quote(de)}))"
    tail = line[found.end():]
    tail = re.sub(r"^\.(to_owned|to_string)\(\)", "", tail)
    before_it = line[: found.start()]
    if re.search(r"\b(invalid|Err)\($", before_it) and tail.startswith(")") and before_it.endswith("Err("):
        text += ".into()" if not tail.startswith(".into()") else ""
    return before_it + text + tail


edits, problems, files = [], [], set()
for name, number, en, de in V:
    relative = name + "/🦀️.rs"
    old = (before / relative).read_text(encoding="utf8").split("\n")[number - 1]
    lines = (after / relative).read_text(encoding="utf8").split("\n")
    if old not in lines:
        problems.append(f"{relative}:{number}: the line is gone after turn 8: {old.strip()[:90]}")
        continue
    heads = [at for at in range(lines.index(old), -1, -1) if re.match(r"\s*(pub(\([a-z]+\))? )?fn ", lines[at])]
    voice = INVOCATION if heads and re.search(r"\binvocation: &(mut )?Invocation", lines[heads[0]]) else PROCESS
    try:
        new = rewrite(old, voice, en, de)
    except Exception as error:  # noqa: BLE001
        problems.append(f"{relative}:{number}: {type(error).__name__}: {old.strip()[:90]}")
        continue
    files.add(relative)
    if not any(edit["file"] == relative and edit["old"] == old for edit in edits):
        edits.append({"file": relative, "whole": True, "old": old, "new": new, "count": lines.count(old)})

blocker = T + "🚧️blocker-verbs/🦀️.rs"
source = (after / blocker).read_text(encoding="utf8")
both = re.search(r"fn both\(english: &str, german: &str\) -> String \{\n.*?\n\}", source, re.S)
edits.append({"file": blocker, "old": both[0], "new": "fn both(english: &str, german: &str) -> String {\n    " + PROCESS + ".say(english, german)\n}", "count": 1})
files.add(blocker)

sys.path.insert(0, str(here))
from owners import owners  # noqa: E402

owned = owners()
crates = set()
for relative in files:
    found = owned.get(after / relative, set())
    if not found:
        problems.append(f"{relative}: no crate reaches it")
    crates |= {str(manifest.relative_to(after)) for manifest in found}
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "top.json").write_text(json.dumps({"edits": edits, "crates": sorted(crates)}, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
print(len(V), "places,", len(edits), "edits,", len(crates), "manifests")
print(*problems, sep="\n")
