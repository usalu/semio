import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
const laws = JSON.parse(await readFile(new URL('./original-response-wake.json', import.meta.url), 'utf8'));
for (const law of laws.cases) {
  let owner = null, registered = false, ready = false, pending = 0, wakes = 0, advances = 0;
  const publish = () => { if (registered && pending && !ready) { ready = true; wakes++; } };
  for (const [action, id] of law.steps) {
    if (action === 'open') { assert.equal(owner, null, law.name); owner = id; registered = false; ready = false; pending = 0; }
    else if (action === 'cancel' && owner === id) { owner = null; registered = false; ready = false; pending = 0; }
    else if (action === 'register' && owner === id) { registered = true; publish(); }
    else if (action === 'enqueue' && owner === id) { pending++; publish(); }
    else if (action === 'take' && owner === id) { ready = false; }
    else if (action === 'read' && owner === id && pending) { pending--; advances++; }
    else if (action !== 'cancel' && action !== 'register' && action !== 'enqueue' && action !== 'take' && action !== 'read' && action !== 'reject') throw Error(action);
  }
  assert.deepEqual({ wakes, ready, pending, advances }, law.expect, law.name);
}
console.log(laws.cases.length + ' readiness scenarios passed');
