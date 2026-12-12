#!/usr/bin/env python3
"""🗑️ Generate the removeWorkshopMachine browser scenario on the Timber Beam demo: remove an unused and a used machine through the Workshop row menu."""
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J = m["S"], m["step"], m["J"]
ROW = lambda label: "(async()=>{const e=await window.__h.seek(%s);if(!e)throw new Error('no row %s');e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return JSON.stringify([r.x+Math.min(40,r.width/2),r.y+r.height/2])})()" % (J(label), label)
MENU = lambda item: "(async()=>{const e=await window.__h.until(()=>[...document.querySelectorAll('[role=menuitem]')].find(e=>e.innerText.replace(/^\\s*\\d+\\s*/,'').trim().startsWith(%s)),8000,'menu item %s');const r=e.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()" % (J(item), item)
STEP_ROW = "(async()=>{const h=window.__h;const e=await h.until(()=>h.rowStart('Crosscut To Length'),30000,'step row');return h.ptr(e)})()"
SECTION = "const sec=async(name)=>{await window.__m.only(name);const l=await h.allLabels();const i=l.indexOf(name);const heads=['METAL','CONCRETE','ROBOTIC','WOOD','CAPABILITY'].map(x=>l.indexOf(x)).filter(x=>x>i);return l.slice(i+1,heads.length?Math.min(...heads):l.length)};"
DEMO_MACHINES = ["Generic Saw", "Generic Drill", "Generic Attacher", "Circular Saw", "Table Saw", "Band Saw", "Chain Saw", "Drill Press", "CNC Router", "Doweling Jig", "Screw Gun"]
UNCHANGED = "const s=h.steps();h.ok(s&&s.n===4&&Math.abs(s.vol-0.174)<1e-3,'document changed '+h.json(s));"

def removal(tag, machine, removed=()):
    kept = [x for x in DEMO_MACHINES if x != machine and x not in removed]
    step(tag + "a open the Workshop and right-click the installed %s row" % machine, "await h.panel('Workshop');await h.until(()=>window.__m.installed().includes(%s),30000,'installed row');return 'r'" % J(machine), pointer=ROW(machine), button=2, settleMs=1200)
    step(tag + "b the row menu offers Remove Machine", "const items=[...document.querySelectorAll('[role=menuitem]')].map(e=>e.innerText.replace(/^\\s*\\d+\\s*/,'').trim());h.ok(items.some(i=>i.startsWith('Remove Machine')),'menu items '+h.json(items));return h.json(items)")
    step(tag + "c click Remove Machine", "return 'm'", pointer=MENU("Remove Machine"), settleMs=1500)
    step(tag + "d %s leaves the installed machines, the other %d demo machines stay and the document is unchanged" % (machine, len(kept)),
         "const inst=await h.until(()=>{const i=window.__m.installed();return i.includes(%s)?null:i},30000,'machine removed');for(const x of %s)h.ok(inst.includes(x),'kept '+x+' in '+h.json(inst));h.ok(%s.every(x=>!inst.includes(x)),'removed machines stay removed '+h.json(inst));" % (J(machine), J(kept), J(list(removed))) + UNCHANGED + "return h.json(inst)", capture=True, minCanvasPixels=200)
    step(tag + "e the wood section of the Workshop offers %s for installation again" % machine, SECTION + "let wood=[];for(let i=0;i<20&&!wood.includes(%s);i++){wood=await sec('WOOD');await h.wait(500)}h.ok(wood.includes(%s),'wood section '+h.json(wood));return h.json(wood)" % (J(machine), J(machine)), timeoutMs=60000)
    step(tag + "f the Catalogue drops every %s capability" % machine, "await h.panel('Catalogue');await window.__m.openRoot();await h.until(()=>h.labels().some(l=>l.includes(' — ')),30000,'catalogue');await h.until(()=>!h.labels().some(l=>l.replace(/^[⚠✕] /,'').startsWith(%s)),30000,'capability gone');return h.json(h.labels().filter(l=>l.includes(' — ')))" % J(machine + " — "), timeoutMs=60000)

S.clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');const d=await window.__m.doc();h.ok(Math.abs(d.steps.vol-0.174)<1e-3,'demo '+h.json(d));return h.json(d)")
step("RM0 the Catalogue lists Chain Saw — Rough Cut and the Workshop installs all demo machines", "await h.panel('Catalogue');await h.until(()=>h.labels().some(l=>/^(✕ |⚠ )?Chain Saw — Rough Cut$/.test(l)),30000,'chain saw capability');await h.panel('Workshop');await h.until(()=>h.find('Chain Saw'),30000,'workshop rows');const inst=window.__m.installed();for(const x of %s)h.ok(inst.includes(x),'installed '+x+' in '+h.json(inst));return h.json(inst)" % J(DEMO_MACHINES), timeoutMs=60000)
step("RM1 the wood section does not offer the installed Chain Saw", SECTION + "const wood=await sec('WOOD');h.ok(!wood.includes('Chain Saw')&&wood.includes('Nail Gun'),'wood section '+h.json(wood));return h.json(wood)", timeoutMs=60000)
removal("RM2", "Chain Saw")
step("RM3 select the Crosscut To Length step: Inspection names its origin machine and capability", "await h.panel('Artifact');return 's'", pointer=STEP_ROW, settleMs=1500)
step("RM3b Inspection shows Machine: Circular Saw and Capability: Crosscut", "await h.panel('Inspection');await h.until(()=>/Capability/.test(document.body.innerText),20000,'inspection fields');const t=document.body.innerText;for(const re of [/Machine:?\\s*Circular Saw/,/Capability:?\\s*Crosscut/])h.ok(re.test(t),'inspection '+re+' :: '+t.replace(/\\n/g,'|').slice(0,700));return 'ok'")
removal("RM4", "Circular Saw", ["Chain Saw"])
step("RM5 the step survives the removal of its machine", "await h.panel('Artifact');await h.until(()=>h.rowStart('Crosscut To Length'),30000,'step row survives');" + UNCHANGED + "return 'survives'", pointer=STEP_ROW, settleMs=1500, timeoutMs=60000)
step("RM5b Inspection of the step falls back to the raw origin ids", "await h.panel('Inspection');await h.until(()=>/Capability/.test(document.body.innerText),20000,'inspection fields');const t=document.body.innerText;for(const re of [/Machine:?\\s*circularSaw/,/Capability:?\\s*crosscut/])h.ok(re.test(t),'inspection '+re+' :: '+t.replace(/\\n/g,'|').slice(0,700));return 'ok'", timeoutMs=60000)
step("RM6 install Circular Saw again through its WOOD row in the Workshop", "const r=await window.__m.install('Circular Saw','WOOD');const inst=window.__m.installed();h.ok(inst.includes('Circular Saw'),'installed list '+h.json(inst));return h.json([r,inst])", timeoutMs=90000)
step("RM7 the reinstalled catalog machine resolves the step origin again and judges it against the 300 mm beam", "await h.panel('Inspection');await h.until(()=>/Machine:?\\s*Circular Saw/.test(document.body.innerText),30000,'origin resolves again');const t=document.body.innerText.replace(/\\s+/g,' ');for(const re of [/Capability:? Crosscut/,/Rules:? Placement blocked/,/✕ Error: The stock is taller than the maximum cutting depth\\. \\(needs ≤ 65mm, have 300mm\\)/])h.ok(re.test(t),'inspection '+re+' :: '+t.slice(0,900));" + UNCHANGED + "return 'ok'", timeoutMs=60000, capture=True, minCanvasPixels=200)
m["save"]("process-actions-remove-workshop-machine.json")
