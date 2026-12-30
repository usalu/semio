import Ajv2020 from 'ajv/dist/2020';
import schema from './🔣️.schema.json';
import policy from './🔣️.json';
import { test, expect } from 'bun:test';
import { Database } from 'bun:sqlite';
import vectors from './🗃️vectors.json';
import { readCoverage as readOwnedCoverage, ownCoverageFrames, type CoveragePort, type Scope } from './🟦️.ts';
const readCoverage = async (port: CoveragePort, identity: any, frames: readonly Uint8Array[], options?: any) => readOwnedCoverage(port, identity, ownCoverageFrames(frames, options?.signal), options);

const scope: Scope = { instance: 0, document: 'd', witness: 0, operation: 0n, generation: 18446744073709551615n };
function port(options: { indices?: number[]; wrong?: boolean; abort?: AbortController; failAck?: boolean; pages?: number[][] } = {}) {
  const calls: any[] = []; let cancelled = false;
  const reply = (extra = {}, wrong = false) => ({ scope: wrong ? { ...scope, generation: 8n } : scope, ...extra });
  const p: CoveragePort = {
    async begin(input) { calls.push(['begin', input]); return reply(); },
    async append(input) { calls.push(['append', input]); options.abort?.abort(); return reply({ acceptedBytes: input.bytes.length }); },
    async seal(input) { calls.push(['seal', input]); return reply(); },
    async poll(input) { calls.push(['poll', input]); return reply({ state: cancelled ? 'cancelled' as const : 'ready' as const }, options.wrong && !cancelled); },
    async read(input) { calls.push(['read', input]); const indices = options.pages ? options.pages[input.offset] ?? [] : options.indices ?? []; return reply({ offset: input.offset, indices, nextOffset: input.offset + indices.length, done: true }); },
    async cancel(input) { calls.push(['cancel', input]); cancelled = true; return reply(); },
    async acknowledge(input) { calls.push(['ack', input]); if (options.failAck) throw Error('ack failed'); return reply(); },
  }; return { p, calls };
}
const request = { instance: 0, document: 'd', witness: 0 };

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
  expect(appends.every(a => a.scope.operation === 0n && a.scope.generation === scope.generation)).toBe(true);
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

test('schema validates canonical stream bounds', () => { expect(new Ajv2020().validate(schema, policy)).toBe(true); });

test('oversized input is refused before admission or snapshot', async () => {
 const { p, calls }=port();
 await expect(readCoverage(p, request, Array.from({length:4097},()=>new Uint8Array(0)))).rejects.toThrow();
 const unit=new Uint8Array(1048576);
 await expect(readCoverage(p, request, Array.from({length:129},()=>unit))).rejects.toThrow();
 expect(calls).toEqual([]);
});

test('progress is delivered without an abort signal', async () => {
 const {p}=port({indices:[0]}); const states:string[]=[];
 expect(await readCoverage(p,request,[Uint8Array.of(1)],{progress:state=>states.push(state)})).toEqual([0]);
 expect(states).toEqual(['ready']);
});

test('owned exact buffers detach aliases and cannot be reused', async () => {
 const bytes=Uint8Array.of(99,1,2,3,88), alias=bytes.subarray(1,4), {p,calls}=port({indices:[0]});
 const owned=ownCoverageFrames([alias]);expect(bytes.byteLength).toBe(0);expect(alias.byteLength).toBe(0);expect(()=>alias.set([8])).toThrow();
 expect(await readOwnedCoverage(p,request,owned)).toEqual([0]);
 expect([...calls.find(c=>c[0]==='append')[1].bytes]).toEqual([1,2,3]);
 await expect(readOwnedCoverage(p,request,owned)).rejects.toThrow();
});

test('rejects invalid inspection identity, oversized frame and cancelled ownership before transfer', async () => {
 const {p}=port();
 const bytes=Uint8Array.of(1),aborted=new AbortController();aborted.abort();
 expect(()=>ownCoverageFrames([bytes],aborted.signal)).toThrow();expect(bytes.byteLength).toBe(1);
 await expect(readOwnedCoverage(p,{...request,witness:-1},ownCoverageFrames([Uint8Array.of(1)]))).rejects.toThrow();
 expect(()=>ownCoverageFrames([new Uint8Array(64*1024*1024+1)])).toThrow();
});

test('frame and authority bounds fail before admitting or detaching', async () => {
 const same=Uint8Array.of(1,2),slice=same.subarray(0,1);
 expect(()=>ownCoverageFrames([same,slice])).toThrow();expect(same.byteLength).toBe(2);
 expect(()=>ownCoverageFrames([new Uint8Array(0)])).toThrow();
 if(typeof SharedArrayBuffer!=='undefined')expect(()=>ownCoverageFrames([new Uint8Array(new SharedArrayBuffer(1))])).toThrow();
 const max=ownCoverageFrames([new Uint8Array(64*1024*1024)]);expect(max).toBeDefined();
 for(const identity of [{...request,instance:4294967296},{...request,witness:Number.MAX_SAFE_INTEGER+1},{...request,witness:0.5}]) {const {p,calls}=port();await expect(readOwnedCoverage(p,identity,ownCoverageFrames([Uint8Array.of(1)]))).rejects.toThrow();expect(calls).toEqual([]);}
});

test('invalid u64 admission never yields proof', async () => {
 for(const bad of [-1n,18446744073709551616n]) {const {p}=port();p.begin=async()=>({scope:{...scope,operation:bad}});await expect(readOwnedCoverage(p,request,ownCoverageFrames([Uint8Array.of(1)]))).rejects.toThrow();}
});

test('partial and zero acceptance resend the exact unaccepted suffix with staged progress', async () => {
 const {p,calls}=port({indices:[0]}),accept=[0,2,1,1],progress:number[]=[];
 p.append=async input=>{calls.push(['append', { ...input, bytes: input.bytes.slice() }]);const acceptedBytes=accept.shift()!;input.bytes.fill(99);return {scope,acceptedBytes};};
 expect(await readCoverage(p,request,[Uint8Array.of(1,2,3,4)],{appendBytes:4,staged:(done:number)=>progress.push(done)})).toEqual([0]);
 const db=new Database(':memory:');const oracle=[0,0,2,3].map(offset=>[offset,[...Buffer.from((db.query("select hex(substr(X'01020304', ? + 1)) as bytes").get(offset) as any).bytes,'hex')]]);db.close();
 expect(calls.filter(c=>c[0]==='append').map(c=>[c[1].offset,[...c[1].bytes]])).toEqual(oracle);
 expect(progress).toEqual([2,3,4]);
});

test('invalid acceptance and bounded no-progress cancel and acknowledge without proof', async () => {
 for(const value of [-1,0.5,NaN,3]){const {p,calls}=port();p.append=async()=>({scope,acceptedBytes:value});await expect(readCoverage(p,request,[Uint8Array.of(1,2)])).rejects.toThrow();expect(calls.map(c=>c[0]).slice(-3)).toEqual(['cancel','poll','ack']);}
 const {p,calls}=port();let count=0;p.append=async()=>{count++;return {scope,acceptedBytes:0};};await expect(readCoverage(p,request,[Uint8Array.of(1)],{maxNoProgress:2})).rejects.toThrow();expect(count).toBe(3);expect(calls.map(c=>c[0]).slice(-3)).toEqual(['cancel','poll','ack']);
});

test('abort while allocation makes no progress retires without resending', async () => {
 const abort=new AbortController(),{p,calls}=port();let count=0;p.append=async()=>{count++;setTimeout(()=>abort.abort(),0);return {scope,acceptedBytes:0};};
 await expect(readCoverage(p,request,[Uint8Array.of(1)],{signal:abort.signal})).rejects.toThrow();expect(count).toBe(1);expect(calls.map(c=>c[0]).slice(-3)).toEqual(['cancel','poll','ack']);
});

test('stale scoped partial acceptance cannot advance or return proof', async () => {
 const {p,calls}=port();p.append=async()=>({scope:{...scope,generation:1n},acceptedBytes:1});
 await expect(readCoverage(p,request,[Uint8Array.of(1,2)])).rejects.toThrow();
 expect(calls.map(c=>c[0]).slice(-3)).toEqual(['cancel','poll','ack']);
});
