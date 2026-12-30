#!/usr/bin/env python3
"""🐍️ Independent model of the verdict on a test file the command answered with no result (standard library only): reads `{"rows":[...]}` on stdin and prints, per row, the expected gate status, whether the live tree is asked, why a red is refused or excused and which texts the gate lines must contain, in English and German."""
import json
import sys

TEXTS = {
    "en": {"unverified": "this is not a verdict on the change", "stage": "green on the live tree: caused by this stage", "excused": "fails on the live tree too without a named test", "excused-named": "red on the live tree too", "refused": "No rule of", "crashed": "boom", "named": "1 failing test(s)", "silent": "ended with exit {exit} and printed no readable result"},
    "de": {"unverified": "das ist kein Urteil über die Änderung", "stage": "auf dem Live-Baum grün: von dieser Stage verursacht", "excused": "scheitert auch auf dem Live-Baum ohne benannten Test", "excused-named": "auch auf dem Live-Baum rot", "refused": "Keine Regel von", "crashed": "boom", "named": "1 fehlschlagende(r) Test(s)", "silent": "endete mit Exit {exit} und gab kein lesbares Ergebnis aus"},
}


def judge(row):
    if row["overlay"] == "passed":
        return {"gate": "passed", "liveAsked": False, "why": None, "contains": []}
    if row["overlay"].startswith("silent-"):
        said = TEXTS[row["language"]]["silent"].replace("{exit}", row["overlay"][len("silent-"):])
        return {"gate": "unverified", "liveAsked": False, "why": None, "contains": [said, "boom"]}
    named = row["overlay"] == "named"
    own = TEXTS[row["language"]]["named" if named else row["overlay"]]
    if row["live"] == "lost":
        return {"gate": "unverified", "liveAsked": True, "why": "unverified", "contains": [own, TEXTS[row["language"]]["unverified"]]}
    if row["live"] == "passed" or (row["live"] == "named") != named:
        return {"gate": "failed", "liveAsked": True, "why": "stage", "contains": [own, TEXTS[row["language"]]["stage"]]}
    return {"gate": "passed", "liveAsked": True, "why": "excused", "contains": [TEXTS[row["language"]]["excused-named" if named else "excused"]]}


document = json.load(sys.stdin)
print(json.dumps([judge(row) for row in document["rows"]], ensure_ascii=False))
