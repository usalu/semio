import { test, expect } from 'bun:test';
import { Database } from 'bun:sqlite';
import vectors from './archive-proof-stream-vectors.json';
import { readCoverage, type CoveragePort, type Scope } from './archive-proof-stream';

const scope: Scope = { instance: 'i', document: 'd', witness: 'w', operation: 'o', generation: 7 };
function port(options: { indices?: number[]; wrong?: boolean; abort?: AbortController; failAck?: boolean; pages?: number[][] } = {}) {
  const calls: any[] = []; let cancelled = false;
  const reply = (extra = {}, wrong = false) => ({ scope: wrong ? { ...scope, generation: 8 } : scope, ...extra });
  const p: CoveragePort = {
    async begin(input) { calls.push(['begin', input]); return reply(); },
    async append(input) { calls.push(['append', input]); options.abort?.abort(); return reply(); },
    async seal(input) { calls.push(['seal', input]); return reply(); },
    async poll(input) { calls.push(['poll', input]); return reply({ state: cancelled ? 'cancelled' as const : 'ready' as const }, options.wrong && !cancelled); },
    async read(input) { calls.push(['read', input]); const indices = options.pages ? options.pages[input.offset] ?? [] : options.indices ?? []; return reply({ offset: input.offset, indices, nextOffset: input.offset + indices.length, done: true }); },
    async cancel(input) { calls.push(['cancel', input]); cancelled = true; return reply(); },
    async acknowledge(input) { calls.push(['ack', input]); if (options.failAck) throw Error('ack failed'); return reply(); },
  }; return { p, calls };
}
const request = { instance: 'i', document: 'd', witness: 'w' };

test('neutral covered vectors agree with SQLite and return only after acknowledgement', async () => {
  const db = new Database(':memory:');
  for (const v of vectors.cases.filter((v) => v.outcome === 'ready' && v.frames)) {
    db.run('drop table if exists frames'); db.run('create table frames (ordinal integer, covered integer)');
    for (const f of v.frames!) db.run('insert into frames values (?, ?)', [f.ordinal, +f.covered]);
    const oracle = db.query('select ordinal from frames where covered = 1 order by ordinal').all().map((row: any) => row.ordinal);
    expect(v.covered).toEqual(oracle);
    const { p, calls } = port({ indices: oracle });
    expect(await readCoverage(p, request, v.frames!.map(f => Uint8Array.from(Buffer.from(f.hex, 'hex'))))).toEqual(oracle);
    expect(calls.at(-1)[0]).toBe('ack');
  }
  db.close();
});

test('exact byte extents and contiguous ordered pages carry the retained scope', async () => {
  const backing = Uint8Array.from([99, 1, 2, 3, 4, 5, 88]);
  const { p, calls } = port({ indices: [1] });
  expect(await readCoverage(p, request, [backing.subarray(1, 6), Uint8Array.of(9)], { appendBytes: 2 })).toEqual([1]);
  const appends = calls.filter(c => c[0] === 'append').map(c => c[1]);
  expect(appends.map(a => [a.ordinal, a.offset, a.total, [...a.bytes]])).toEqual([[0,0,5,[1,2]],[0,2,5,[3,4]],[0,4,5,[5]],[1,0,1,[9]]]);
  expect(appends.every(a => JSON.stringify(a.scope) === JSON.stringify(scope))).toBe(true);
});

test('abort drains cancellation to terminal and acknowledges before rejecting', async () => {
  const abort = new AbortController(); const { p, calls } = port({ abort });
  await expect(readCoverage(p, request, [Uint8Array.of(1,2,3)], { appendBytes: 1, signal: abort.signal })).rejects.toThrow();
  expect(calls.map(c => c[0])).toEqual(['begin','append','cancel','poll','ack']);
});

test('invalid indices, stale scope and failed retirement never produce positive proof', async () => {
  for (const options of [{indices:[1,1]}, {indices:[1,0]}, {indices:[2]}, {indices:[-1]}, {indices:[0.5]}, {indices:[0], wrong:true}, {indices:[0], failAck:true}]) {
    const { p } = port(options); await expect(readCoverage(p, request, [Uint8Array.of(1),Uint8Array.of(2)])).rejects.toThrow();
  }
});

test('oversized response is refused and retired', async () => {
  const { p, calls } = port({ indices: [0,1] });
  await expect(readCoverage(p, request, [Uint8Array.of(1),Uint8Array.of(2)], { outputIndicesPerPage: 1 })).rejects.toThrow();
  expect(calls.map(c => c[0]).slice(-3)).toEqual(['cancel','poll','ack']);
});

test('multiple pages require contiguous offsets and acknowledge only after final page', async () => {
  const { p, calls } = port();
  p.read = async input => { calls.push(['read', input]); return { scope, offset: input.offset, indices: [input.offset], nextOffset: input.offset + 1, done: input.offset === 1 }; };
  expect(await readCoverage(p, request, [Uint8Array.of(1), Uint8Array.of(2)], { outputIndicesPerPage: 1 })).toEqual([0,1]);
  expect(calls.map(c => c[0]).slice(-3)).toEqual(['read','read','ack']);
});

test('abort during pending poll cancels and retires', async () => {
  const abort = new AbortController(); const { p, calls } = port(); let cancelled = false;
  p.cancel = async input => { calls.push(['cancel', input]); cancelled = true; return { scope }; };
  p.poll = async input => { calls.push(['poll', input]); if (!cancelled) abort.abort(); return { scope, state: cancelled ? 'cancelled' : 'pending' }; };
  await expect(readCoverage(p, request, [Uint8Array.of(1)], { signal: abort.signal })).rejects.toThrow();
  expect(calls.map(c => c[0]).slice(-4)).toEqual(['poll','cancel','poll','ack']);
});

test('positive result remains unavailable until retirement succeeds', async () => {
  const { p } = port({ indices: [0] }); let release!: () => void; let entered!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const acknowledged = new Promise<void>(resolve => { entered = resolve; });
  p.acknowledge = async () => { entered(); await gate; return { scope }; };
  let settled = false;
  const proof = readCoverage(p, request, [Uint8Array.of(1)]).then(value => { settled = true; return value; });
  await acknowledged; await Promise.resolve(); expect(settled).toBe(false);
  release(); expect(await proof).toEqual([0]);
});
