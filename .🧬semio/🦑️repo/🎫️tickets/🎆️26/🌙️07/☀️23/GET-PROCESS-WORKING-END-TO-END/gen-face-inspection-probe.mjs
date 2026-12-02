import { randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';

const canonical = JSON.parse(await readFile(new URL('./process-actions-history.json', import.meta.url), 'utf8'));
const end = canonical.findIndex(step => step.name.startsWith('S7 '));
if (end < 0 || !canonical[end].pointer || !canonical.some(step => step.name.startsWith('S4 '))) throw new Error('Missing canonical selection prerequisites');
const extra = [
  {
    name: 'D1 record exact face and stock projection',
    js: `(async()=>{const h=window.__h;const selection=()=>{const value=document.querySelector('.semio-world-3d-host')?.dataset.selectionJson;return value?JSON.parse(value):null};const s=await h.until(()=>{const v=selection();return v?.componentIds?.length===1?v:null},30000,'selected face');const id=s.componentIds[0];h.ok(s.selectionMode==='face'&&s.activeObjectId==='beam'&&Number.isInteger(id)&&s.selectedIds?.length===1&&s.selectedIds[0]==='beam.face.'+id,'face and stock projection '+h.json(s));window.__faceProbe=s;return h.json(s)})()`,
    settleMs: 300,
  },
  {
    name: 'D2 record inspector for selected face',
    js: `(async()=>{await window.__insp();await window.__h.wait(1500);window.__faceInspector=window.__h.text();return JSON.stringify({face:window.__faceProbe,inspector:window.__faceInspector})})()`,
    settleMs: 300,
  },
  {
    name: 'D3 clear selected face and its projection',
    js: `(async()=>{const h=window.__h;await h.actions();await h.click('Clear Selection');const s=await h.until(()=>{const raw=document.querySelector('.semio-world-3d-host')?.dataset.selectionJson;const v=raw&&JSON.parse(raw);return v&&!(v.selectedIds?.length)&&!(v.componentIds?.length)?v:null},30000,'cleared face selection');return h.json(s)})()`,
    settleMs: 300,
  },
  {
    name: 'D4 require stock association in face inspection',
    js: `(()=>{window.__h.ok(/ID: beam/.test(window.__faceInspector),'face inspector does not identify stock: '+window.__faceInspector);return 'stock association visible'})()`,
    settleMs: 300,
  },
];
const dir = new URL('./🗑️generated/', import.meta.url);
await mkdir(dir, { recursive: true });
const name = `face-inspection-${randomUUID()}.json`;
await writeFile(new URL(name, dir), `${JSON.stringify([...canonical.slice(0, end + 1), ...extra], null, 2)}\n`, { flag: 'wx' });
console.log(`🗑️generated/${name}`);
