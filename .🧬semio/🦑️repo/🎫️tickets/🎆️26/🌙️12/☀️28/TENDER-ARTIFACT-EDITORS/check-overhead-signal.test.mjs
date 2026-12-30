import { strict as assert } from 'node:assert';
import { test } from 'node:test';

function deferred() { let resolve; const promise = new Promise(done => { resolve = done; }); return { promise, resolve }; }
function gate() {
  let pending;
  return async (signal, recheck, acquire) => {
    while (pending) {
      if (signal.aborted) throw Error('cancelled');
      const current = pending;
      await new Promise((resolve, reject) => {
        const cancel = () => reject(Error('cancelled'));
        signal.addEventListener('abort', cancel, { once: true });
        current.promise.then(() => { signal.removeEventListener('abort', cancel); resolve(); });
      });
    }
    if (signal.aborted) throw Error('cancelled');
    if (!recheck()) return 'fallback';
    const mine = deferred(); pending = mine;
    try { return await acquire(); } finally { pending = undefined; mine.resolve(); }
  };
}

test('a waiting client can cancel without cancelling the owner', async () => {
  const run = gate(), result = deferred(), waiting = new AbortController(); let calls = 0;
  const leader = run(new AbortController().signal, () => true, async () => { calls++; return result.promise; });
  const follower = run(waiting.signal, () => true, async () => { calls++; });
  waiting.abort();
  await assert.rejects(follower, /cancelled/);
  assert.equal(calls, 1);
  result.resolve('timeout');
  assert.equal(await leader, 'timeout');
});

test('after timeout each waiter recomputes independently', async () => {
  const run = gate(), result = deferred(); let calls = 0;
  const leader = run(new AbortController().signal, () => true, async () => { calls++; return result.promise; });
  const matching = run(new AbortController().signal, () => false, async () => { calls++; });
  const smaller = run(new AbortController().signal, () => true, async () => { calls++; return 'retry'; });
  result.resolve('timeout');
  assert.equal(await leader, 'timeout');
  assert.equal(await matching, 'fallback');
  assert.equal(await smaller, 'retry');
  assert.equal(calls, 2);
});

test('a successful owner keeps its own booking until release', async () => {
  const run = gate(), release = deferred(); let calls = 0;
  const leader = run(new AbortController().signal, () => true, async () => { calls++; await release.promise; return 'released'; });
  const follower = run(new AbortController().signal, () => true, async () => { calls++; return 'own acquisition'; });
  await Promise.resolve();
  assert.equal(calls, 1);
  release.resolve();
  assert.equal(await leader, 'released');
  assert.equal(await follower, 'own acquisition');
  assert.equal(calls, 2);
});
