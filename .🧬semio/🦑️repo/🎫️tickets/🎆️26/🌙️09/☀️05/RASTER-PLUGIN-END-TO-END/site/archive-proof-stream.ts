export type Identity = { instance: string; document: string; witness: string };
export type Scope = Identity & { operation: string; generation: number };
type Scoped = { scope: Scope };
type Request = { scope: Scope };
export interface CoveragePort {
  begin(input: Identity & { frameCount: number; totalBytes: number }): Promise<Scoped>;
  append(input: Request & { ordinal: number; offset: number; total: number; bytes: Uint8Array }): Promise<Scoped>;
  seal(input: Request): Promise<Scoped>;
  poll(input: Request): Promise<Scoped & { state: 'pending' | 'running' | 'ready' | 'cancelled' | 'fault' }>;
  read(input: Request & { offset: number; maximumItems: number }): Promise<Scoped & { offset: number; indices: readonly number[]; nextOffset: number; done: boolean }>;
  cancel(input: Request): Promise<Scoped>;
  acknowledge(input: Request): Promise<Scoped>;
}
type Options = { appendBytes?: number; outputIndicesPerPage?: number; signal?: AbortSignal; maxPolls?: number };
const positiveInteger = (n: number, max: number) => Number.isSafeInteger(n) && n > 0 && n <= max;
const equal = (a: Scope, b: Scope) => a.instance === b.instance && a.document === b.document && a.witness === b.witness && a.operation === b.operation && a.generation === b.generation;
const check = (scope: Scope, response: Scoped) => { if (!response || !response.scope || !equal(scope, response.scope)) throw Error('stale coverage scope'); };
const aborted = (signal?: AbortSignal) => { if (signal?.aborted) throw Error('coverage aborted'); };

export async function readCoverage(port: CoveragePort, identity: Identity, frames: readonly Uint8Array[], options: Options = {}): Promise<readonly number[]> {
  const appendBytes = options.appendBytes ?? 65536, pageSize = options.outputIndicesPerPage ?? 4096, maxPolls = options.maxPolls ?? 1000;
  if (!positiveInteger(appendBytes, 65536) || !positiveInteger(pageSize, 4096) || !positiveInteger(maxPolls, 100000) || !identity.instance || !identity.document || !identity.witness) throw Error('invalid coverage request');
  aborted(options.signal);
  const copies = frames.map(frame => { if (!(frame instanceof Uint8Array)) throw Error('invalid frame'); return frame.slice(); });
  const totalBytes = copies.reduce((sum, frame) => sum + frame.length, 0);
  if (!Number.isSafeInteger(totalBytes)) throw Error('coverage input overflow');
  const result = await port.begin({ ...identity, frameCount: copies.length, totalBytes });
  const admitted = result?.scope;
  if (!admitted || admitted.instance !== identity.instance || admitted.document !== identity.document || admitted.witness !== identity.witness || !admitted.operation || !Number.isSafeInteger(admitted.generation) || admitted.generation < 0) throw Error('invalid coverage admission');
  const scope = Object.freeze({ ...admitted });
  const request = { scope }; let retired = false;
  const pollTerminal = async (signal?: AbortSignal) => {
    for (let n = 0; n < maxPolls; n++) {
      aborted(signal);
      const response = await port.poll(request); check(scope, response);
      if (response.state === 'ready' || response.state === 'cancelled' || response.state === 'fault') return response.state;
      if (response.state !== 'pending' && response.state !== 'running') throw Error('invalid coverage state');
    }
    throw Error('coverage poll limit');
  };
  try {
    aborted(options.signal);
    for (let ordinal = 0; ordinal < copies.length; ordinal++) {
      const frame = copies[ordinal];
      for (let offset = 0; offset < frame.length || (offset === 0 && frame.length === 0); offset += appendBytes) {
        aborted(options.signal);
        check(scope, await port.append({ scope, ordinal, offset, total: frame.length, bytes: frame.slice(offset, offset + appendBytes) }));
      }
    }
    aborted(options.signal); check(scope, await port.seal(request));
    aborted(options.signal);
    const state = await pollTerminal(options.signal); aborted(options.signal);
    if (state !== 'ready') throw Error('coverage unavailable');
    const indices: number[] = []; let previous = -1;
    for (;;) {
      aborted(options.signal);
      const page = await port.read({ scope, offset: indices.length, maximumItems: pageSize }); check(scope, page);
      if (page.offset !== indices.length || !Array.isArray(page.indices) || page.indices.length > pageSize || page.nextOffset !== page.offset + page.indices.length || typeof page.done !== 'boolean' || (!page.done && page.indices.length === 0)) throw Error('invalid coverage page');
      for (const index of page.indices) {
        if (!Number.isSafeInteger(index) || index <= previous || index >= copies.length) throw Error('invalid coverage index');
        indices.push(index); previous = index;
      }
      if (page.done) break;
    }
    aborted(options.signal); check(scope, await port.acknowledge(request)); retired = true;
    aborted(options.signal); return indices;
  } catch (error) {
    if (!retired) {
      try { check(scope, await port.cancel(request)); await pollTerminal(); check(scope, await port.acknowledge(request)); }
      catch (cleanup) { throw new AggregateError([error, cleanup], 'coverage failed and retirement failed'); }
    }
    throw error;
  }
}
