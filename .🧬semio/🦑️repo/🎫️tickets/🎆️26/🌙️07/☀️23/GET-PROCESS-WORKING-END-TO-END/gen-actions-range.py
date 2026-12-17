#!/usr/bin/env python3
"""📐 Generate the P4 browser scenario `range`: Inspection of the Table Saw Rip Cut Kerf against the shared fixture `range-diagnostic.json` (native twin: `range_diagnostics_match_the_shared_fixture`).

The inspector clamps every committed edit into the parameter bounds (`parameter_constrained`), so the browser can never hold an out-of-range value: each fixture case is typed in millimetres and must end clamped, never as a stored out-of-range value, and the diagnostic line of the fixture template must not appear. Cases whose diagnostic is null must be kept exactly (snapped to the step).
"""
import json
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J, load, en = m["S"], m["step"], m["J"], m["load"], m["en"]
fixture = json.loads((ticket.parents[6] / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/range-diagnostic.json").read_text(encoding="utf-8"))
kerf = next(p for mc in load("wood")[1] if en(mc["label"]) == "Table Saw" for c in mc["capabilities"] if en(c["label"]) == "Rip Cut" for p in c["parameters"] if p["id"] == "kerf")
BOUNDS = {"min": kerf["min"] * 1000, "max": kerf["max"] * 1000, "step": kerf["step"] * 1000}
LABEL = "Kerf (mm)"
PATTERNS = ["is out of range", "außerhalb des Bereichs"]
INS = "await h.panel('Workshop');await h.until(()=>h.find('Table Saw'),30000,'row');h.find('Table Saw').click();await h.wait(1200);await h.panel('Inspection');await h.until(()=>document.querySelector('input[aria-label=Label]'),20000,'inspection label');await window.__m.params('RIP');await h.until(()=>document.querySelector('input[aria-label=%s]'),20000,'kerf input');" % J(LABEL).replace('"', '\\"')
S.clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
step("R1 Inspection of the Table Saw lists Kerf in millimetres within the capability bounds", INS + "const b=%s;const v=+document.querySelector('input[aria-label=\"Kerf (mm)\"]').value;h.ok(v>=b.min-1e-6&&v<=b.max+1e-6,'kerf '+v+' outside '+h.json(b));window.__r={b,start:v};return h.json({b,v})" % J(BOUNDS), timeoutMs=90000)
for index, case in enumerate(fixture["cases"], start=2):
    typed = round(case["value"] * 1000, 6)
    expect = "diagnostic %s" % json.dumps(case["diagnostic"], ensure_ascii=False) if case["diagnostic"] else "in range"
    body = """
const b=window.__r.b,typed=%s;const input=()=>document.querySelector('input[aria-label="Kerf (mm)"]');
const snap=x=>{const c=Math.min(b.max,Math.max(b.min,x));return Math.min(b.max,Math.max(b.min,b.min+Math.round((c-b.min)/b.step)*b.step))};
const want=snap(typed);h.setInput(input(),typed);
await h.until(()=>Math.abs(+input().value-want)<1e-3,20000,'kerf committed as '+want+' have '+input().value);await h.wait(1500);
const got=+input().value;h.ok(got>=b.min-1e-6&&got<=b.max+1e-6,'stored value escaped the bounds '+got);
const text=document.body.innerText.replace(/\\s+/g,' ');
for(const p of %s)h.ok(!text.includes(p),'a stored value cannot be out of range, yet the page shows '+p);
return h.json({case:%s,typed,got,want,fixture:%s});""" % (typed, J(PATTERNS), J(case["name"]), J(expect))
    step("R%d %s: typing %g mm is committed clamped to the bounds and snapped to the step (fixture: %s)" % (index, case["name"], typed, expect), body, timeoutMs=60000)
step("R%d the fixture's German template names the same rule as the English one" % (len(fixture["cases"]) + 2), "const t=%s;h.ok(t.en.includes('{operator}')&&t.de.includes('{operator}')&&t.en.includes('{bound}')&&t.de.includes('{bound}')&&t.en.includes('{value}')&&t.de.includes('{value}'),'templates '+h.json(t));return 'ok'" % J(fixture["texts"]))
step("R%d restore the Kerf and leave the document unchanged" % (len(fixture["cases"]) + 3), "const input=document.querySelector('input[aria-label=\"Kerf (mm)\"]');h.setInput(input,window.__r.start);await h.until(()=>Math.abs(+document.querySelector('input[aria-label=\"Kerf (mm)\"]').value-window.__r.start)<1e-3,20000,'kerf restored');await h.actions();const s=h.steps();h.ok(s.n===4,'steps '+h.json(s));return h.json(s)", timeoutMs=60000)
m["save"]("process-actions-range.json")
