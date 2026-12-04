/** 🧰️ Stages a mounted Process History provenance edit through an installed capability. */
import { readFileSync, writeFileSync } from "node:fs";

const read = (name) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const history = read("./process-actions-historyedit.json");
const machines = read("./process-actions-machines-all.json");
const initial = machines.filter(({ name }) => name === "wait for the initial document" || /^M0 document loaded$/.test(name));
const historySetup = history.filter(({ name }) => /^HE0 demo loaded/.test(name));
const placement = machines.filter(({ name }) => /^W\.05(?:0|La2?|Lb|I|a|b2?|c) /.test(name));
const drillInstall = machines.filter(({ name }) => /^W\.04I install Drill Press /.test(name));
if (initial.length !== 2 || historySetup.length !== 1 || placement.length !== 9 || drillInstall.length !== 1)
  throw Error("Missing authored Process setup, Drill Press installation, or CNC Pocket placement steps");
const caseSteps = [
  ...initial.slice(0, 1), ...historySetup, ...initial.slice(1),
  ...placement.slice(0, 4), ...drillInstall, ...placement.slice(4),
  {
    name: "HC1 inspect the placed Pocket and remember the stable step and stock",
    js: String.raw`(async()=>{
      const h=window.__h;
      window.__capBefore=await h.stepsNow(s=>s.n===1&&Number.isFinite(s.vol)&&s.vol>0,45000,'one finite Pocket result');
      await h.panel('Artifact'); await h.until(()=>h.find('Pocket'),30000,'Pocket step'); await h.click('Pocket');
      await h.panel('Inspection');
      const fields=await h.until(()=>{
        const text=document.body.innerText.split('Inspection').pop();
        const step=text.match(/(?:^|\n)ID:\s*([^\s]+)/)?.[1];
        return step&&/Machine:?\s*cncRouter\b/.test(text)&&/Capability:?\s*pocket\b/.test(text)?{step,text}:null;
      },30000,'Pocket belongs to the installed CNC Router');
      window.__capStepId=fields.step;
      return h.json({step:fields.step,machine:'cncRouter',capability:'pocket',before:window.__capBefore});
    })()`,
    timeoutMs: 120000,
  },
  {
    name: "HC2a open Workshop before selecting installed capability",
    js: String.raw`(async()=>{await window.__h.panel('Workshop');return 'Workshop'})()`,
  },
  {
    name: "HC2b select the Drill Press Bore row in Workshop",
    js: String.raw`(async()=>'Drill Press Bore selected')()`,
    pointer: String.raw`(async()=>{
      const h=window.__h;
      const identity='capability:10:drillPressbore';
      const row=await h.until(()=>[...document.querySelectorAll('[data-slot=tree-item-row]')]
        .find(node=>node.id.endsWith(identity)&&/\bBore\b/.test(node.innerText)),30000,'installed Drill Press Bore row');
      row.scrollIntoView({block:'center'});
      const r=row.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2]);
    })()`,
    timeoutMs: 65000,
  },
  {
    name: "HC3 use the selected capability to retarget the original Create step pair",
    js: String.raw`(async()=>{
      const h=window.__h,he=window.__he;
      await h.panel('History'); await he.beginEdit('newest');
      const use=await h.until(()=>document.querySelector('button[id$=".origin.capabilityId.useSelection"]'),30000,'capability Use selection control');
      h.ok(!use.disabled&&use.getAttribute('aria-disabled')!=='true','installed capability selection was refused');
      use.click();
      await h.until(()=>{const accept=document.querySelector('[id$="framework.history.editor.accept"]');return accept&&!accept.disabled&&accept.getAttribute('aria-disabled')!=='true'},30000,'paired capability edit makes draft acceptable');
      await he.press('ui.timeTravel.accept'); await he.stageIs('reviewing');
      await h.until(()=>/Ready to finalize/.test(he.status()||''),60000,'paired provenance replays');
      return h.json({stage:he.stage(),status:he.status()});
    })()`,
    timeoutMs: 240000,
  },
  {
    name: "HC4 commit and verify the same step, same volume, and Drill Press Bore provenance",
    js: String.raw`(async()=>{
      const h=window.__h,he=window.__he;
      await he.press('shell.time-travel.finalize'); await he.stageIs('choosing',30000);
      const dialog=await h.until(()=>he.dlg(),20000,'finalize dialog');
      he.type(dialog.querySelector('input#name'),'Capability provenance retarget'); await h.wait(500);
      const create=he.dbtn(dialog,'New alternative');h.ok(create&&!create.disabled,'cannot commit capability alternative');
      create.click(); await he.noBand(180000);
      const after=await h.stepsNow(s=>s.n===1&&Number.isFinite(s.vol)&&!s.preview,60000,'same one-step stock after commit');
      const before=window.__capBefore;
      h.ok(Math.abs(after.vol-before.vol)<=1e-6*Math.max(1e-9,Math.abs(before.vol)), 'provenance changed stock volume '+h.json({before,after}));
      await h.panel('Artifact'); await h.until(()=>h.find('Pocket'),30000,'same Pocket step'); await h.click('Pocket');
      await h.panel('Inspection');
      const fields=await h.until(()=>{
        const text=document.body.innerText.split('Inspection').pop();
        const step=text.match(/(?:^|\n)ID:\s*([^\s]+)/)?.[1];
        return step===window.__capStepId&&/Machine:?\s*drillPress\b/.test(text)&&/Capability:?\s*bore\b/.test(text)?text:null;
      },45000,'same step now has Drill Press Bore provenance');
      return h.json({step:window.__capStepId,machine:'drillPress',capability:'bore',before,after,inspection:fields});
    })()`,
    timeoutMs: 340000,
  },
];
const output = process.argv[2];
if (!output) throw Error("Expected generated scenario path");
writeFileSync(output, JSON.stringify(caseSteps, null, 2) + "\n");
