const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { createActor, createMachine } = require('xstate');
const fixture = JSON.parse(readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/♿️focus.json', 'utf8'));
const machine = createMachine({
  initial: 'unfocused',
  states: {
    unfocused: { on: { FOCUS: { target: 'focused', guard: ({ event }) => event.target === 'current' } } },
    focused: { on: { BLUR: { target: 'unfocused', guard: ({ event }) => event.target === 'current' } } },
  },
});
const actual = fixture.cases.map(({ event, target }) => {
  const actor = createActor(machine).start();
  if (event === 'blur') actor.send({ type: 'FOCUS', target: 'current' });
  actor.send({ type: event.toUpperCase(), target });
  const result = { event, target, accepted: target === 'current', focused: actor.getSnapshot().value === 'focused' };
  actor.stop();
  return result;
});
assert.deepEqual(actual, fixture.cases);
process.stdout.write(JSON.stringify(actual) + '\n');
