#!/usr/bin/env python3
"""📥 Generate the P4 browser scenario `range-import`: each case of the shared fixture `range-diagnostic.json` is imported as a `.semio-archive` (written by `range-archives-run.sh`, native test `viewer_writes_range_diagnostic_archives_for_the_browser`) holding a saw whose Kerf is the case value; Inspection of the machine must show the fixture's English diagnostic exactly for the cases that declare one, and the German text after switching the language.

A case whose archive the native writer recorded as refused (`process-range-N.refused`) is asserted as a refusal notice instead.
"""
import json
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J, fileinput = m["S"], m["step"], m["J"], m["fileinput"]
fixture = json.loads((ticket.parents[6] / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/range-diagnostic.json").read_text(encoding="utf-8"))
language = next(s for s in json.loads((ticket / "process-actions-locale.json").read_text(encoding="utf-8")) if s["name"].startswith("L1 choose German"))
ARCHIVES = ticket / "🗑️generated/range-archives"
INSPECT = "await h.panel('Workshop');await h.until(()=>h.find('Generic Saw'),30000,'saw row');h.find('Generic Saw').click();await h.wait(1200);await h.panel('Inspection');await h.until(()=>document.querySelector('input[aria-label=Label]'),20000,'inspection label');if(!document.querySelector('input[aria-label=\"Kerf (mm)\"]')){const b=h.find('CUT');if(b)b.click()}await h.until(()=>document.querySelector('input[aria-label=\"Kerf (mm)\"]'),20000,'kerf input');"


def line(case, key):
    d = case["diagnostic"]
    return fixture["texts"][key].replace("{label}", fixture["parameter"]["label"][key]).replace("{operator}", d["operator"]).replace("{bound}", d["bound"]).replace("{value}", d["value"])


S.clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
last = None
for index, case in enumerate(fixture["cases"]):
    archive = "🗑️generated/range-archives/process-range-%d.semio-archive" % index
    refused = (ARCHIVES / ("process-range-%d.refused" % index)).exists()
    name = "I%d %s" % (index, case["name"])
    step(name + ": Import Document opens the file request", "const b=window.__fileReq.length;await h.actions();await h.click('Import Document…');await window.__pickFile('semio-archive',b);return h.json(window.__fileReq.slice(b))", timeoutMs=60000)
    S[-1]["files"] = {"selectorJs": fileinput("semio-archive"), "paths": [archive]}
    if refused:
        step(name + ": the import is refused with a notice", "const n=await h.until(()=>{const x=h.notices();return x.length?x:null},60000,'refusal notice');return h.json(n)", timeoutMs=90000)
        continue
    mm = round(case["value"] * 1000, 6)
    expect = "must show " + line(case, "en") if case["diagnostic"] else "must show no range diagnostic"
    body = INSPECT + """
const want=%s,input=()=>document.querySelector('input[aria-label="Kerf (mm)"]');
await h.until(()=>Math.abs(+input().value-want)<1e-3,60000,'imported kerf '+want+' have '+input().value);
const text=()=>document.body.innerText.replace(/\\s+/g,' ');
const expected=%s;
if(expected)await h.until(()=>text().includes(expected),30000,'diagnostic '+expected);else{await h.wait(1500);h.ok(!text().includes('is out of range'),'unexpected diagnostic in '+text().slice(0,600))}
return h.json({kerf:+input().value,expected});""" % (mm, J(line(case, "en") if case["diagnostic"] else None))
    step(name + " (" + expect + ")", body, timeoutMs=150000)
    if case["diagnostic"]:
        last = case
S.append(dict(language, name="DE0 choose German using the labeled Settings language control"))
step("DE1 the same imported document shows the fixture's German diagnostic", "const expected=%s;await h.until(()=>document.body.innerText.replace(/\\s+/g,' ').includes(expected),30000,'German diagnostic '+expected);return expected" % J(line(last, "de")), timeoutMs=60000)
m["save"]("process-actions-range-import.json")
