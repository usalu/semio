import json
from pathlib import Path
rows = json.loads(Path(__file__).with_name("shortcut-label-cases.json").read_text())
tokens = {"en":{"mod":"Control (Windows/Linux) or Command (Apple)","shift":"Shift","arrowleft":"Left arrow","delete":"Delete","backspace":"Backspace"},"de":{"mod":"Strg (Windows/Linux) oder Befehl (Apple)","shift":"Umschalt","arrowleft":"Pfeil links","delete":"Entf","backspace":"Rücktaste"}}
for row in rows:
    for lang in ("en", "de"):
        joiner = " or " if lang == "en" else " oder "
        actual = joiner.join(" + ".join(tokens[lang].get(part, part.upper()) for part in chord.split("+")) for chord in row["keys"].split(","))
        assert actual == row[lang], (row, lang, actual)
print(f"{len(rows) * 2} shortcut descriptions passed")
