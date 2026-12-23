"""🌐️ Writes the List extension translations from its operator catalogue and the German texts below."""
import json, pathlib, re

extension = pathlib.Path(__file__).resolve().parents[8] / "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list"
source = (extension / "🦀️.rs").read_text()

operators = {
    "empty": ("Leere Liste", "Eine leere Liste"), "pack": ("Verpacken", "Legt den verbundenen Wert in eine Liste"), "range": ("Bereich", "Zahlen ab einem Start mit fester Schrittweite"),
    "series": ("Reihe", "Zählt ab einem Start mit fester Schrittweite"), "repeat": ("Wiederholen", "Ein Wert viele Male"), "create": ("Liste erstellen", "Eine Liste der verbundenen Elemente"),
    "cross": ("Kreuzen", "Alle Paare zweier Listen als zwei passende Listen"), "get": ("Lesen", "Liest aufeinanderfolgende Elemente ab einem Index"), "size": ("Länge", "Wie viele Elemente eine Liste hat"),
    "first": ("Erstes", "Das erste Element"), "last": ("Letztes", "Das letzte Element"), "slice": ("Ausschnitt", "Elemente von Start bis Ende, negativ zählt vom Ende"),
    "take": ("Nehmen", "Die ersten Elemente, bei negativer Anzahl die letzten"), "drop": ("Weglassen", "Lässt die ersten Elemente weg, negativ die letzten"),
    "everyNth": ("Jedes n-te", "Jedes n-te Element ab einem Versatz"), "split": ("Teilen", "Teilt eine Liste an einem Index in zwei"), "chunk": ("Blöcke", "Teilt eine Liste in Stücke einer Größe"),
    "window": ("Fenster", "Alle Folgen benachbarter Elemente einer Größe"), "set": ("Setzen", "Ersetzt das Element an einem Index"), "append": ("Anhängen", "Fügt ein Element am Ende an"),
    "insert": ("Einfügen", "Fügt ein Element vor einem Index ein"), "remove": ("Entfernen", "Entfernt das Element an einem Index"), "concatenate": ("Verketten", "Hängt Listen aneinander"),
    "flatten": ("Abflachen", "Entfernt eine oder alle Ebenen innerer Listen"), "reverse": ("Umkehren", "Kehrt die Reihenfolge einer Liste um"), "rotate": ("Rotieren", "Schiebt Elemente von vorne nach hinten"),
    "shuffle": ("Mischen", "Zufällige Reihenfolge, die der Startwert wiederholt"), "replaceAll": ("Alle ersetzen", "Ersetzt jedes Vorkommen eines Werts"), "transpose": ("Transponieren", "Macht aus Zeilen Spalten"),
    "interleave": ("Verschränken", "Nimmt reihum ein Element jeder Liste"), "weave": ("Verweben", "Vereint zwei Listen nach einem wiederholten Muster"),
    "cull": ("Aussieben", "Behält Elemente, wo die wiederholte Maske wahr ist"), "partition": ("Aufteilen", "Teilt eine Liste nach einem Wahrheitswert je Element"),
    "dispatch": ("Verteilen", "Verteilt Elemente nach einem Muster auf zwei Listen"), "unique": ("Eindeutig", "Jeden Wert einmal"), "union": ("Vereinigung", "Die Werte beider Listen"),
    "intersection": ("Schnittmenge", "Die Werte, die in beiden Listen stehen"), "difference": ("Differenz", "Die Werte, die der anderen Liste fehlen"),
    "indexOf": ("Index von", "Wo ein Wert zuerst steht, sonst -1"), "contains": ("Enthält", "Ob ein Wert in der Liste ist"), "countOf": ("Anzahl von", "Wie oft ein Wert in der Liste ist"),
    "sort": ("Sortieren", "Sortiert Zahlen oder Texte, Gleiche bleiben geordnet"), "sortBy": ("Sortieren nach", "Sortiert nach Schlüsselliste oder Schlüssel der Elemente"),
    "groupBy": ("Gruppieren nach", "Eine Liste je Schlüssel, als Wörterbuch"), "zip": ("Paaren", "Paart die Elemente mit gleichem Index"), "unzip": ("Entpaaren", "Zerlegt eine Liste von Paaren"),
}

channels = {
    "*": ("Value", "Wert"), "list": ("List", "Liste"), "other": ("Other list", "Andere Liste"), "value": ("Value", "Wert"), "replacement": ("Replacement", "Ersatz"), "index": ("Index", "Index"),
    "count": ("Count", "Anzahl"), "start": ("Start", "Start"), "end": ("End", "Ende"), "step": ("Step", "Schritt"), "offset": ("Offset", "Versatz"), "size": ("Size", "Größe"), "amount": ("Amount", "Betrag"),
    "seed": ("Seed", "Startwert"), "pattern": ("Pattern", "Muster"), "mask": ("Mask", "Maske"), "keys": ("Keys", "Schlüssel"), "key": ("Key name", "Schlüsselname"), "deep": ("All levels", "Alle Ebenen"),
    "descending": ("Descending", "Absteigend"), "wrap": ("Wrap", "Umlaufen"), "listOut": ("Result", "Ergebnis"), "range": ("Range", "Bereich"), "reversed": ("Reversed", "Umgekehrt"), "series": ("Series", "Reihe"),
    "repeated": ("Repeated", "Wiederholt"), "created": ("New list", "Neue Liste"), "left": ("Left", "Links"), "right": ("Right", "Rechts"), "item": ("Item", "Element"), "sliced": ("Slice", "Ausschnitt"),
    "taken": ("Taken", "Genommen"), "rest": ("Rest", "Rest"), "picked": ("Picked", "Ausgewählt"), "head": ("Head", "Anfang"), "tail": ("Tail", "Ende"), "chunks": ("Chunks", "Blöcke"), "windows": ("Windows", "Fenster"),
    "joined": ("Joined", "Verkettet"), "flattened": ("Flat list", "Flache Liste"), "rotated": ("Rotated", "Rotiert"), "shuffled": ("Shuffled", "Gemischt"), "replaced": ("Replaced", "Ersetzt"),
    "transposed": ("Columns", "Spalten"), "interleaved": ("Interleaved", "Verschränkt"), "woven": ("Woven", "Verwoben"), "kept": ("Kept", "Behalten"), "matched": ("Matched", "Zutreffend"),
    "unmatched": ("Unmatched", "Unzutreffend"), "listA": ("List A", "Liste A"), "listB": ("List B", "Liste B"), "distinct": ("Distinct", "Verschieden"), "united": ("Union", "Vereinigung"),
    "common": ("Common", "Gemeinsam"), "remaining": ("Remaining", "Verbleibend"), "position": ("Position", "Position"), "found": ("Found", "Gefunden"), "occurrences": ("Occurrences", "Vorkommen"),
    "sorted": ("Sorted", "Sortiert"), "groups": ("Groups", "Gruppen"), "names": ("Group names", "Gruppennamen"), "zipped": ("Pairs", "Paare"), "firsts": ("Firsts", "Erste"), "seconds": ("Seconds", "Zweite"),
}

result = {}
pattern = r'entry!\("list\.(\w+)", "([^"]+)", "[^"]+", "[^"]+", "[^"]+", "([^"]+)", \[(.*?)\], \[(.*?)\]\)'
for operator, name, summary, inputs, outputs in re.findall(pattern, source):
    german_name, german_summary = operators[operator]
    used = re.findall(r'"([^"]+)":', inputs) + re.findall(r'"([^"]+)"', outputs)
    result["list." + operator] = {
        "name": {"en": name, "de": german_name},
        "summary": {"en": summary, "de": german_summary},
        "channels": {channel: {"en": channels[channel][0], "de": channels[channel][1]} for channel in used},
    }
assert len(result) == len(operators), sorted(set(operators) ^ {key[5:] for key in result})
(extension / "🌐️translations/🔣️.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(len(result))
