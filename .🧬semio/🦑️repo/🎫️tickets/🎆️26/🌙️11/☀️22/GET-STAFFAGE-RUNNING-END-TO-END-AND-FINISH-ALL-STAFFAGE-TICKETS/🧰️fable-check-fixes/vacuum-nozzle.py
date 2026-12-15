"""🧹 Makes the floor nozzle of `vacuum-cleaner` a contact of its poses and clips instead of a permanent support, by hand: in the clip `run-and-park` the nozzle is carried over the canister between parking and vacuuming (up to 0.44 m above the floor from 1 to 5 s and from 605 to 609 s, see `anchor-track.ts`), so its contact spans are right and `structure.supports` was wrong. Removes the anchor from `structure.supports` and its support solid from the structure list of every scale (a support solid names an anchor of `structure.supports`), and corrects the texts. Edits the text in place and refuses a file that already carries the change.
Usage: `python3 vacuum-nozzle.py <asset document json>`."""
import json
import sys

from spans import children, drop, retext, span

TEXTS = [
    ("structure.assumptions.0.en", "A rigid body rolling on two wheels, a caster and the nozzle; the hose is a flexible chain.", "A rigid body rolling on two wheels and a twin caster, its permanent supports; the hose is a flexible chain. The floor nozzle is no permanent support: it rests on the floor in every pose and while vacuuming, and is carried over the canister between parking and vacuuming, so every pose and clip names its contact."),
    ("structure.assumptions.0.de", "Ein starrer Körper auf zwei Rädern, einer Rolle und der Düse; der Schlauch ist eine flexible Kette.", "Ein starrer Körper auf zwei Rädern und einer Doppellenkrolle, seinen dauerhaften Auflagern; der Schlauch ist eine flexible Kette. Die Bodendüse ist kein dauerhaftes Auflager: sie liegt in jeder Pose und beim Saugen auf dem Boden und wird zwischen Parken und Saugen über den Kessel gehoben, daher nennt jede Pose und jeder Clip ihren Kontakt."),
    ("volumes.50.decisions.2.en", "supports are a contact strip under both tyres, the caster tread and the two bristle strips;", "supports are a contact strip under both tyres and the caster tread, while the nozzle, which is lifted between parking and vacuuming, has none;"),
    ("volumes.50.decisions.2.de", "Auflager sind ein Kontaktstreifen unter beiden Reifen, die Lauffläche der Lenkrolle und die zwei Borstenleisten;", "Auflager sind ein Kontaktstreifen unter beiden Reifen und die Lauffläche der Lenkrolle, die Düse, die zwischen Parken und Saugen angehoben wird, hat keines;"),
    ("volumes.100.decisions.1.en", "the supports under tyres, roller and bristles and four masses.", "the supports under tyres and roller and four masses."),
    ("volumes.100.decisions.1.de", "die Auflager unter Reifen, Rolle und Borsten und vier Massen.", "die Auflager unter Reifen und Rolle und vier Massen."),
]

file = sys.argv[1]
text = open(file, encoding="utf8").read()
before = json.loads(text)
at = span(text, "asset")[0]
for path, value in [("structure.supports", "nozzle-contact"), *[(f"volumes.{scale}.structure", "support-nozzle-contact") for scale in (50, 100, 200, 500)]]:
    found = [(s, e) for _, s, e in children(text, span(text, path, at)[0]) if (json.loads(text[s:e]) if text[s] == '"' else json.loads(text[s:e])["id"]) == value]
    assert len(found) == 1, (path, len(found))
    text = drop(text, *found[0])
for path, old, new in TEXTS:
    text = retext(text, path, old, new, at)
after = json.loads(text)
assert after["asset"]["structure"]["supports"] == ["wheel-left-contact", "wheel-right-contact", "caster-left-contact", "caster-right-contact"]
for scale in ("50", "100", "200", "500"):
    was, now = before["asset"]["volumes"][scale], after["asset"]["volumes"][scale]
    assert now["structure"] == [solid for solid in was["structure"] if solid["id"] != "support-nozzle-contact"] and now["body"] == was["body"] and now["thermal"] == was["thermal"]
assert all(after["asset"][key] == before["asset"][key] for key in after["asset"] if key not in ("structure", "volumes"))
open(file, "w", encoding="utf8").write(text)
print("nozzle is a contact, no permanent support:", file)
