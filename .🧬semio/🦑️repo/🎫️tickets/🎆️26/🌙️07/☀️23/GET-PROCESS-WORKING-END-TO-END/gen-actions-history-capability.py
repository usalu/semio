"""🧬 Generates `process-actions-history-capability.json`: a Band Saw Curve Cut placed on imported STEP stock is retargeted to the installed Table Saw Rip Cut through a History provenance edit, keeping its stable step id and stock volume. Reads the generated `historyedit` and `machines-all` scenarios for the authored setup and placement steps."""
exec(open('actions-lib.py').read())
import json
import re
def authored(name):
    return json.load(open('process-actions-%s.json' % name, encoding='utf-8'))
history = authored('historyedit')
machines = authored('machines-all')
initial = [s for s in machines if s['name'] == 'wait for the initial document' or s['name'] == 'M0 document loaded']
setup = [s for s in history if s['name'].startswith('HE0 demo loaded')]
placement = [s for s in machines if re.match(r'^W\.05(?:0|La2?|Lb|I|a|b2?|c) ', s['name'])]
drill = [s for s in machines if re.match(r'^W\.04I install Table Saw ', s['name'])]
assert len(initial) == 2 and len(setup) == 1 and len(placement) == 9 and len(drill) == 1, 'missing authored Process setup, Table Saw installation, or Band Saw Curve Cut placement steps'
S.extend([initial[0], setup[0], initial[1], *placement[:4], drill[0], *placement[4:]])
step("HC1 inspect the placed Curve Cut and remember the stable step and stock","""
window.__capBefore=await h.stepsNow(s=>s.n===1&&Number.isFinite(s.vol)&&s.vol>0,45000,'one finite Curve Cut result');
await h.panel('Artifact');await h.until(()=>h.find('Curve Cut'),30000,'Curve Cut step');await h.click('Curve Cut');
await h.panel('Inspection');
const fields=await h.until(()=>{
  const text=document.body.innerText.split('Inspection').pop();
  const step=text.match(/(?:^|\\n)ID:\\s*([^\\s]+)/)?.[1];
  return step&&/Machine:?\\s*Band Saw\\b/.test(text)&&/Capability:?\\s*Curve Cut\\b/.test(text)?{step,text}:null;
},30000,'Curve Cut belongs to the installed Band Saw');
window.__capStepId=fields.step;
return h.json({step:fields.step,machine:'Band Saw',capability:'Curve Cut',before:window.__capBefore});
""", timeoutMs=120000)
step("HC2a open Workshop before selecting installed capability","await h.panel('Workshop');return 'Workshop'")
S.append({"name": "HC2b select the Table Saw Rip Cut row in Workshop", "js": "(async()=>'Table Saw Rip Cut selected')()",
 "pointer": """(async()=>{const h=window.__h;const identity='capability:8:tableSawrip';const row=await h.until(()=>[...document.querySelectorAll('[data-slot=tree-item-row]')].find(node=>node.id.endsWith(identity)&&/\\bRip Cut\\b/.test(node.innerText)),30000,'installed Table Saw Rip Cut row');row.scrollIntoView({block:'center'});const r=row.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()""",
 "timeoutMs": 65000, "settleMs": 300})
step("HC3 use the selected capability to retarget the original Create step pair","""
const he=window.__he;
await h.panel('History');await he.beginEdit('newest');
const use=await h.until(()=>document.querySelector('button[id$=".origin.capabilityId.useSelection"]'),30000,'capability Use selection control');
h.ok(!use.disabled&&use.getAttribute('aria-disabled')!=='true','installed capability selection was refused');
use.click();
await h.until(()=>{const accept=document.querySelector('[id$="framework.history.editor.accept"]');return accept&&!accept.disabled&&accept.getAttribute('aria-disabled')!=='true'},30000,'paired capability edit makes draft acceptable');
await he.press('ui.timeTravel.accept');await he.stageIs('reviewing');
await h.until(()=>/Ready to finalize/.test(he.status()||''),60000,'paired provenance replays');
return h.json({stage:he.stage(),status:he.status()});
""", timeoutMs=240000)
step("HC4 commit and verify the same step, same volume, and Table Saw Rip Cut provenance","""
const he=window.__he;
await he.press('shell.time-travel.finalize');await he.stageIs('choosing',30000);
const dialog=await h.until(()=>he.dlg(),20000,'finalize dialog');
he.type(dialog.querySelector('input#name'),'Capability provenance retarget');await h.wait(500);
const create=he.dbtn(dialog,'New alternative');h.ok(create&&!create.disabled,'cannot commit capability alternative');
create.click();await he.noBand(180000);
const after=await h.stepsNow(s=>s.n===1&&Number.isFinite(s.vol)&&!s.preview,60000,'same stock volume after commit');
const before=window.__capBefore;
h.ok(Math.abs(after.vol-before.vol)<=1e-6*Math.max(1e-9,Math.abs(before.vol)),'provenance changed stock volume '+h.json({before,after}));
await h.panel('Artifact');await h.until(()=>h.find('Curve Cut'),30000,'same Curve Cut step');await h.click('Curve Cut');
await h.panel('Inspection');
const fields=await h.until(()=>{
  const text=document.body.innerText.split('Inspection').pop();
  const step=text.match(/(?:^|\\n)ID:\\s*([^\\s]+)/)?.[1];
  return step===window.__capStepId&&/Machine:?\\s*Table Saw\\b/.test(text)&&/Capability:?\\s*Rip Cut\\b/.test(text)?text:null;
},45000,'same step now has Table Saw Rip Cut provenance');
return h.json({step:window.__capStepId,machine:'Table Saw',capability:'Rip Cut',before,after,inspection:fields});
""", timeoutMs=340000)
save("process-actions-history-capability.json")
