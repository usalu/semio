const assert = require('node:assert/strict');
const { EventEmitter, once } = require('node:events');
const fs = require('node:fs');
const { setTimeout: delay } = require('node:timers/promises');
const Ajv = require('ajv');

const cases = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const valid = new Ajv().compile({
  type: 'object',
  additionalProperties: {
    type: 'object',
    required: ['actions', 'observed'],
    additionalProperties: false,
    properties: {
      actions: { type: 'array', items: { enum: ['range', 'outcome', 'legacy', 'next', 'wait'] } },
      observed: { type: 'array', items: { enum: ['range', 'outcome', 'timeout'] } }
    }
  }
});
assert(valid(cases), JSON.stringify(valid.errors));

async function replay(actions) {
  const events = new EventEmitter();
  const ordinary = [];
  const ranges = new Set();
  const observed = [];
  let waiter;
  async function wait(milliseconds) {
    const controller = new AbortController();
    try {
      if (!ranges.size && !ordinary.length && milliseconds) {
        const wake = once(events, 'ready', { signal: controller.signal });
        await Promise.race([wake, delay(milliseconds)]);
      }
      if (ranges.size) {
        observed.push('range');
        ranges.clear();
      } else {
        observed.push(ordinary.shift() ?? 'timeout');
      }
    } finally {
      controller.abort();
    }
  }
  for (const action of actions) {
    switch (action) {
      case 'range':
        ranges.add(Symbol());
        events.emit('ready');
        break;
      case 'outcome':
        ordinary.push('outcome');
        events.emit('ready');
        break;
      case 'legacy':
        observed.push(...ordinary.splice(0));
        break;
      case 'next':
        await waiter;
        await wait(0);
        break;
      case 'wait':
        waiter = wait(30);
        break;
    }
  }
  await waiter;
  return observed;
}

(async () => {
  for (const [name, { actions, observed }] of Object.entries(cases)) {
    assert.deepEqual(await replay(actions), observed, name);
  }
  console.log(Object.keys(cases).length + ' native range readiness cases passed');
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
