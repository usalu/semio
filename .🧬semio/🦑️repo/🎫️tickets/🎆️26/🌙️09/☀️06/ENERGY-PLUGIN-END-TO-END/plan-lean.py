"""Writes ~/.frz/energy-lean: the profile schema of the given tree with energy's component in the list of components that link lean (lto off), as the other hub
components do, and the list file beside it; with `live` the same line goes into the live file. usage: python3 -I plan-lean.py <sealed tree> [live]"""
import os, sys
F = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json"
here = os.path.dirname(os.path.abspath(__file__))
def add(text):
    if '"semio-hub-energy-component"' in text: return text
    lines = text.split("\n")
    at = next(i for i, line in enumerate(lines) if line.strip() == '"semio-hub-flow-component",')
    assert lines[at - 1].strip() == '"semio-hub-draw-component",'
    lines.insert(at, lines[at].replace("semio-hub-flow-component", "semio-hub-energy-component"))
    return "\n".join(lines)
base, out = sys.argv[1], os.path.expanduser("~/.frz/energy-lean")
text = open(os.path.join(base, F), encoding="utf-8").read()
new = add(text)
assert new != text
os.makedirs(os.path.dirname(os.path.join(out, F)), exist_ok=True)
open(os.path.join(out, F), "w", encoding="utf-8").write(new)
open(os.path.join(here, "plan-lean.list"), "w", encoding="utf-8").write(F + "\n")
if "live" in sys.argv[2:]:
    live = os.path.join(here.split("/.🧬semio/")[0], F)
    current = open(live, encoding="utf-8").read()
    open(live, "w", encoding="utf-8").write(add(current))
    print("live line added")
