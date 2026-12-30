/** 🧮️ Retained replay-coverage stream driver over its scoped transport port. */
import policy from './🔣️.json' with { type: 'json' };

export type Identity = { instance: number; document: string; witness: number };
export type Scope = Identity & { operation: bigint; generation: bigint };
type Scoped = { scope: Scope };
type Request = { scope: Scope };
export interface CoveragePort {
  begin(input: Identity & { frameCount: number; totalBytes: number }): Promise<Scoped>;
  append(input: Request & { ordinal: number; offset: number; total: number; bytes: Uint8Array }): Promise<Scoped & { acceptedBytes: number }>;
  seal(input: Request): Promise<Scoped>;
  poll(input: Request): Promise<Scoped & { state: 'pending' | 'running' | 'ready' | 'cancelled' | 'fault' }>;
  read(input: Request & { offset: number; maximumItems: number }): Promise<Scoped & { offset: number; indices: readonly number[]; nextOffset: number; done: boolean }>;
  cancel(input: Request): Promise<Scoped>;
  acknowledge(input: Request): Promise<Scoped>;
}
type Options = { appendBytes?: number; outputIndicesPerPage?: number; signal?: AbortSignal; maxPolls?: number; maxNoProgress?: number; staged?: (acceptedBytes: number, totalBytes: number) => void; progress?: (state: 'pending' | 'running' | 'ready' | 'cancelled' | 'fault') => void };
const positiveInteger = (n: number, max: number) => Number.isSafeInteger(n) && n > 0 && n <= max;
const equal = (a: Scope, b: Scope) => a.instance === b.instance && a.document === b.document && a.witness === b.witness && a.operation === b.operation && a.generation === b.generation;
const check = (scope: Scope, response: Scoped) => { if (!response || !response.scope || !equal(scope, response.scope)) throw Error('stale coverage scope'); };
const aborted = (signal?: AbortSignal) => { signal?.throwIfAborted(); };

declare const ownedFramesBrand: unique symbol;
/** 🧳️ Exclusive frame buffers transferred from the caller; ownership is single-use. */
export type OwnedCoverageFrames = { readonly [ownedFramesBrand]: true };
const ownedFrames = new WeakMap<object, { frames: Uint8Array[]; totalBytes: number }>();

/** 🧳️ Takes exclusive ownership of distinct ArrayBuffers, detaching all caller aliases without copying their bytes. */
export function ownCoverageFrames(frames: readonly Uint8Array[], signal?: AbortSignal): OwnedCoverageFrames {
  aborted(signal);
  if (!Array.isArray(frames) || frames.length > policy.maximumFrames) throw Error('coverage frame bound');
  let totalBytes = 0, backingBytes = 0;
  const buffers: ArrayBuffer[] = [], seen = new Set<ArrayBuffer>();
  for (const frame of frames) {
    if (!(frame instanceof Uint8Array) || !(frame.buffer instanceof ArrayBuffer) || frame.byteLength === 0 || frame.byteLength > policy.maximumFrameBytes || seen.has(frame.buffer)) throw Error('invalid owned coverage frame');
    seen.add(frame.buffer); buffers.push(frame.buffer); totalBytes += frame.byteLength; backingBytes += frame.buffer.byteLength;
    if (!Number.isSafeInteger(totalBytes) || totalBytes > policy.maximumTotalBytes || !Number.isSafeInteger(backingBytes) || backingBytes > policy.maximumTotalBytes) throw Error('coverage input bound');
  }
  aborted(signal);
  const copies = structuredClone([...frames], { transfer: buffers });
  const owned = Object.freeze({}) as OwnedCoverageFrames;
  ownedFrames.set(owned, { frames: copies, totalBytes });
  return owned;
}

const u64 = (value: unknown): value is bigint => typeof value === 'bigint' && value >= 0n && value <= 0xffffffffffffffffn;

/** 🚚️ Streams owned immutable frames under a retained inspection identity, returning only after acknowledgement. */
export async function readCoverage(port: CoveragePort, identity: Identity, owned: OwnedCoverageFrames, options: Options = {}): Promise<readonly number[]> {
  const appendBytes = options.appendBytes ?? policy.maximumAppendBytes, pageSize = options.outputIndicesPerPage ?? policy.maximumPageIndices, maxPolls = options.maxPolls ?? 1000, maxNoProgress = options.maxNoProgress ?? 64;
  if (!positiveInteger(appendBytes, policy.maximumAppendBytes) || !positiveInteger(pageSize, policy.maximumPageIndices) || !positiveInteger(maxPolls, 100000) || !positiveInteger(maxNoProgress, 100000) || !Number.isInteger(identity.instance) || identity.instance < 0 || identity.instance > 0xffffffff || !identity.document || !Number.isSafeInteger(identity.witness) || identity.witness < 0) throw Error('invalid coverage request');
  aborted(options.signal);
  const held = ownedFrames.get(owned);
  if (!held) throw Error('coverage frames already consumed');
  ownedFrames.delete(owned);
  const { frames: copies, totalBytes } = held;
  const result = await port.begin({ ...identity, frameCount: copies.length, totalBytes });
  const admitted = result?.scope;
  if (!admitted || admitted.instance !== identity.instance || admitted.document !== identity.document || admitted.witness !== identity.witness || !u64(admitted.operation) || !u64(admitted.generation)) throw Error('invalid coverage admission');
  const scope = Object.freeze({ ...admitted });
  const request = { scope }; let retired = false;
  const pollTerminal = async (signal?: AbortSignal, report = false) => {
    for (let n = 0; n < maxPolls; n++) {
      aborted(signal);
      const response = await port.poll(request); check(scope, response);
      if (report) options.progress?.(response.state);
      if (response.state === 'ready' || response.state === 'cancelled' || response.state === 'fault') return response.state;
      if (response.state !== 'pending' && response.state !== 'running') throw Error('invalid coverage state');
      await new Promise<void>(resolve => setTimeout(resolve, 32));
    }
    throw Error('coverage poll limit');
  };
  try {
    aborted(options.signal);
    let staged = 0;
    for (let ordinal = 0; ordinal < copies.length; ordinal++) {
      const frame = copies[ordinal];
      for (let offset = 0; offset < frame.length; offset += appendBytes) {
        const chunk = frame.slice(offset, offset + appendBytes);
        let accepted = 0, noProgress = 0;
        while (accepted < chunk.length) {
          aborted(options.signal);
          const response = await port.append({ scope, ordinal, offset: offset + accepted, total: frame.length, bytes: chunk.slice(accepted) });
          check(scope, response);
          if (!Number.isSafeInteger(response.acceptedBytes) || response.acceptedBytes < 0 || response.acceptedBytes > chunk.length - accepted) throw Error('invalid coverage acceptance');
          if (response.acceptedBytes === 0) {
            if (++noProgress > maxNoProgress) throw Error('coverage allocation stalled');
            aborted(options.signal);
            await new Promise<void>(resolve => setTimeout(resolve, 0));
            continue;
          }
          accepted += response.acceptedBytes; staged += response.acceptedBytes; noProgress = 0;
          options.staged?.(staged, totalBytes);
        }
      }
    }
    aborted(options.signal); check(scope, await port.seal(request));
    aborted(options.signal);
    const state = await pollTerminal(options.signal, true); aborted(options.signal);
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
