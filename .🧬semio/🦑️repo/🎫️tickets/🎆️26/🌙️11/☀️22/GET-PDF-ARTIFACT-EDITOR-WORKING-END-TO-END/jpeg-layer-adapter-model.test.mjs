import assert from 'node:assert/strict';
import { LayerAdapter } from './jpeg-layer-adapter-model.mjs';
function decoder(fail = false) {
  return { index: 0, calls: 0, cancelled: false,
    demand() { return { work: 3, capacity: this.index === 0 ? 8 : 0 }; },
    step() { this.calls++; this.index++; return { work: 3, capacity: this.index === 1 ? 8 : 0, released: 0, error: fail && this.index === 2, done: !fail && this.index === 3, image: 'complete-pixels' }; },
    cancel() { this.cancelled = true; },
    closeDemand() { return { work: 1, release: this.index ? 8 : 0 }; },
    close() { return { work: 1, release: this.index ? 8 : 0, done: true }; }
  };
}
const grant = { work: 3, capacity: 8 }, close = { work: 1, release: 8 };
{
  const d = decoder(), a = new LayerAdapter(d, 'source', 8);
  assert.equal(a.advance('source', { work: 2, capacity: 8 }), false); assert.equal(d.calls, 0);
  assert.throws(() => a.advance('other', grant)); assert.throws(() => a.take());
  assert.equal(a.advance('source', grant), true); assert.throws(() => a.take());
  a.advance('source', grant); a.advance('source', grant); assert.equal(a.take(), 'complete-pixels');
  assert.throws(() => a.take()); assert.equal(a.retire({ work: 0, release: 8 }), false); a.retire(close); assert.equal(a.phase, 'closed');
}
{
  const d = decoder(), a = new LayerAdapter(d, 'source', 7);
  assert.equal(a.advance('source', grant), false); assert.equal(d.calls, 0); a.cancel(); a.retire(close); assert.equal(a.retained, 0);
}
{
  const d = decoder(), a = new LayerAdapter(d, 'source', 8); a.advance('source', grant); a.cancel();
  assert.equal(d.cancelled, true); assert.throws(() => a.take()); a.retire(close); assert.equal(a.phase, 'closed');
}
{
  const d = decoder(true), a = new LayerAdapter(d, 'source', 8); a.advance('source', grant); a.advance('source', grant);
  assert.throws(() => a.take()); a.retire(close); assert.equal(a.phase, 'closed');
}
console.log('four deterministic adapter cases passed');
