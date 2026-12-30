import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';

type Scenario = { name:string; selected:string[]; staged:string[]; failed:string[]; disabledStore:string[]; dependencies:Record<string,string[]>; expectedPublished:string[]; expectedHeld:string[] };
const cases:Scenario[] = JSON.parse(readFileSync(new URL('./wgpu-browser-partial-admission.cases.json', import.meta.url), 'utf8'));
function solve(c:Scenario) {
  const staged = new Set(c.staged), unavailable = new Set([...c.failed, ...c.disabledStore]);
  const published = new Set<string>(), held = new Set<string>();
  for (const root of c.selected) {
    const closure = new Set<string>(), visiting = new Set<string>();
    function visit(id:string):boolean {
      if (unavailable.has(id) || !staged.has(id) || visiting.has(id)) return false;
      if (closure.has(id)) return true;
      visiting.add(id);
      if (!(c.dependencies[id] ?? []).every(visit)) return false;
      visiting.delete(id); closure.add(id); return true;
    }
    if (visit(root)) for (const id of closure) published.add(id); else held.add(root);
  }
  return { published:[...published].sort(), held:[...held].sort() };
}
for (const c of cases) assert.deepEqual(solve(c), { published:[...c.expectedPublished].sort(), held:[...c.expectedHeld].sort() }, c.name);
console.log(`partial-admission oracle: ${cases.length} cases passed`);
