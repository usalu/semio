const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { createActor, createMachine } = require('xstate');
const law = JSON.parse(readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/⌨️entry.json', 'utf8'));
const machine = createMachine({
  initial: 'chrome',
  states: {
    chrome: { on: { FORWARD: 'window', REVERSE: 'ink' } },
    window: { on: { FORWARD: 'ink', REVERSE: 'chrome' } },
    ink: { on: { FORWARD: 'chrome', REVERSE: 'window' } },
  },
});
for (const test of law.cases) {
  const actor = createActor(machine, { snapshot: machine.resolveState({ value: test.from }) }).start();
  actor.send({ type: test.direction.toUpperCase() });
  assert.equal(actor.getSnapshot().value, test.to);
  actor.stop();
}
process.stdout.write(JSON.stringify(law.cases) + '\n');
