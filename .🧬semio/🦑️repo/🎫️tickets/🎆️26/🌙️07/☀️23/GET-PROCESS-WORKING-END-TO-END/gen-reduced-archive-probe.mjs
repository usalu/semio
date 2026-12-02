import { randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const canonical = JSON.parse(await readFile(new URL('./process-actions-historyedit.json', import.meta.url), 'utf8'));
const find = prefix => {
  const found = canonical.filter(step => step.name.startsWith(prefix));
  if (found.length !== 1) throw new Error(`Expected one step: ${prefix}`);
  return structuredClone(found[0]);
};
const dir = new URL('./🗑️generated/', import.meta.url);
await mkdir(dir, { recursive: true });
const tag = `archive-reduced-${randomUUID()}`;
const archive = fileURLToPath(new URL(`${tag}.semio-archive`, dir));
const exportStep = find('SS0 ');
const original = "return 'ok'})()";
if (!exportStep.js.endsWith(original)) throw new Error('Unexpected export assertion structure');
exportStep.js = exportStep.js.slice(0, -original.length) + "h.ok(window.__n_exp===6,'expected six exported steps: '+window.__n_exp);return 'ok'})()";
const save = find('SS1 ');
const load = find('SS2 ');
save.save.path = archive;
load.files.paths = [archive];
const steps = [canonical[0], find('HE0 '), find('HE1 '), exportStep, save, find('SS1b '), load, find('SS3a '), find('SS3b '), find('SS4 '), {
  name: 'SS5 confirm restored six steps after predecessor close',
  js: `(async()=>{const h=window.__h;await h.wait(12000);await h.actions();const s=h.steps();h.ok(s&&s.n===6&&window.__n_exp===6&&!/Loading document/.test(document.body.innerText),'restored document changed: '+h.json(s));return h.json({steps:s,exported:window.__n_exp})})()`,
  settleMs: 300,
  timeoutMs: 30000,
}];
await writeFile(new URL(`${tag}.json`, dir), `${JSON.stringify(steps, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ tag, scenario: `🗑️generated/${tag}.json`, archive }));
