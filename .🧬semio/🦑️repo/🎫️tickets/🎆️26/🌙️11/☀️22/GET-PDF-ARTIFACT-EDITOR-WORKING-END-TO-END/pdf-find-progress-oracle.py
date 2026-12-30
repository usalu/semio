"""🔊️ Independent formatting witness for search progress in both editor languages."""
import json
import sys
from pathlib import Path
from string import Template

pending = {
    "en": ("Searching…", Template("Searching, $scanned of $total pages scanned")),
    "de": ("Suche läuft…", Template("Suche läuft, $scanned von $total Seiten durchsucht")),
}
empty = {"en": "No matches", "de": "Keine Treffer"}
partial = {
    "en": Template("$hits matches – searching, page $scanned of $total"),
    "de": Template("$hits Treffer – Suche läuft, Seite $scanned von $total"),
}

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for case in cases:
    for language in ("en", "de"):
        if case["hits"]:
            actual = partial[language].substitute(case)
        elif case["scanned"] >= case["total"]:
            actual = empty[language]
        elif case["scanned"]:
            actual = pending[language][1].substitute(case)
        else:
            actual = pending[language][0]
        assert actual == case[language], (case, language, actual)
print(f"Independent localized progress oracle passed {2 * len(cases)} cases")
