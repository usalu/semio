/** 🧾 Joins one pre-registered input to its terminal witness and actual document sink. */
export type Token = Readonly<{ receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number }>;
export type Publication = { kind: "none" | "multiple" } | { kind: "one"; sequence: number; attempt: number } | { kind: "cancelled" | "fault" | "invalid" };
type Row = { token: Token; publication?: Publication; effect?: { done: boolean; success: boolean } };
const same = (a: Token, b: Token) => a.receiver === b.receiver && a.operation === b.operation && a.generation === b.generation;
const exact = (a: Token, b: Token) => same(a,b) && a.sequence === b.sequence && a.attempt === b.attempt;
const samePublication = (a: Publication, b: Publication) => a.kind === b.kind && (a.kind !== "one" || (b.kind === "one" && a.sequence === b.sequence && a.attempt === b.attempt));
export function decodePublication(payload: Uint8Array): Publication | null {
  const prefix = Uint8Array.from([255,...new TextEncoder().encode("semio.typed-operation-success.v1\0")]);
  if (payload[0] !== 255) return null;
  if (payload.length < prefix.length || !prefix.every((v,i) => payload[i] === v)) return {kind:"invalid"};
  const kind = payload[prefix.length];
  if (kind === 0 && payload.length === prefix.length + 1) return {kind:"none"};
  if (kind === 2 && payload.length === prefix.length + 1) return {kind:"multiple"};
  if (kind === 1 && payload.length === prefix.length + 6) return {kind:"one",sequence:new DataView(payload.buffer,payload.byteOffset,payload.byteLength).getUint32(prefix.length+1,true),attempt:payload[prefix.length+5]!};
  return {kind:"invalid"};
}
export function createPublicationJoin(capacity = 64) {
  const rows: Row[] = [];
  let bound: Token | undefined, failed = false, closed = false, retired = false, changed: (() => void) | undefined;
  const notify = () => { changed?.(); changed = undefined; };
  const row = (token: Token): Row | undefined => {
    if (closed || failed) return;
    let found = rows.find(r => exact(r.token,token));
    if (!found) { if (rows.length >= capacity) { failed = true; notify(); return; } found = {token}; rows.push(found); }
    return found;
  };
  return {
    terminal(token: Token, publication: Publication) {
      if (closed || failed || (bound && !same(bound,token))) return;
      const existing = rows.find(r => same(r.token,token) && r.publication);
      if (existing?.publication && !samePublication(existing.publication,publication)) { failed = true; notify(); return; }
      const target = existing ?? row(token); if (target) target.publication = publication; notify();
    },
    effect(token: Token): (success: boolean) => void {
      if (bound && !same(bound,token)) return () => {};
      const target = row(token);
      if (!target || target.effect) { failed = true; notify(); return () => {}; }
      target.effect = {done:false,success:false}; notify();
      return (success) => { if (!target.effect!.done) { target.effect!.done = true; target.effect!.success = success; notify(); } };
    },
    bind(token: Token) { if (bound && !same(bound,token)) failed = true; else { bound = token; for (let i=rows.length-1;i>=0;i--) if (!same(rows[i]!.token,token)) rows.splice(i,1); } notify(); },
    async wait(signal?: AbortSignal, pendingMs = 12000): Promise<boolean> {
      const started = Date.now();
      while (!closed && !failed && !signal?.aborted) {
        const running = rows.some(r => (!bound || same(r.token,bound)) && r.effect && !r.effect.done);
        if (retired && !running) return false;
        const terminal = bound && rows.find(r => same(r.token,bound!) && r.publication)?.publication;
        const effects = bound ? rows.filter(r => same(r.token,bound!) && r.effect) : [];
        if (!retired && effects.length > 1) return false;
        if (!retired && terminal && terminal.kind !== "one") return terminal.kind === "none" && effects.length === 0;
        if (!retired && terminal?.kind === "one" && effects.length && (effects[0]!.token.sequence !== terminal.sequence || effects[0]!.token.attempt !== terminal.attempt)) return false;
        const effect = terminal?.kind === "one" ? effects[0]?.effect : undefined;
        const active = effects.some(r => !r.effect!.done);
        if (!retired && effect?.done) return effect.success;
        const left = started + pendingMs - Date.now();
        if (!active && !effect && left <= 0) return false;
        await new Promise<void>(resolve => {
          let timer: ReturnType<typeof setTimeout> | undefined;
          const finish = () => { if (timer !== undefined) clearTimeout(timer); signal?.removeEventListener("abort",finish); if (changed === finish) changed = undefined; resolve(); };
          changed = finish; signal?.addEventListener("abort",finish,{once:true});
          if (!active && !effect) timer = setTimeout(finish,left);
          if (signal?.aborted) finish();
        });
      }
      return false;
    },
    async drain() {
      while (rows.some(r => (!bound || same(r.token,bound)) && r.effect && !r.effect.done)) await new Promise<void>(resolve => { changed = resolve; });
    },
    retire() { retired = true; notify(); },
    close() { closed = true; notify(); },
  };
}

/** 🪪️ Holds only pre-registered inputs on the exact live handle and receiver. */
export function createPublicationRegistry(capacity = 64, candidates = 64) {
  type Entry = { receiver: number; join: ReturnType<typeof createPublicationJoin> };
  const handles = new WeakMap<object, Set<Entry>>();
  return {
    open(handle: object, receiver: number) {
      const entries = handles.get(handle) ?? new Set<Entry>();
      if (entries.size >= capacity) return undefined;
      handles.set(handle,entries);
      const join = createPublicationJoin(candidates), entry = {receiver,join}; entries.add(entry);
      return {join, close() { join.close(); entries.delete(entry); if (!entries.size && handles.get(handle) === entries) handles.delete(handle); }};
    },
    terminal(handle: object, token: Token, publication: Publication) { for (const entry of handles.get(handle) ?? []) if (entry.receiver === token.receiver) entry.join.terminal(token,publication); },
    effect(handle: object, token: Token) { const finishes = [...handles.get(handle) ?? []].filter(entry => entry.receiver === token.receiver).map(entry => entry.join.effect(token)); return (success: boolean) => { for (const finish of finishes) finish(success); }; },
    retire(handle: object, receiver: number) { const entries=handles.get(handle); for (const entry of entries ?? []) if (entry.receiver === receiver) { entry.join.retire(); entries!.delete(entry); } if (!entries?.size) handles.delete(handle); },
  };
}
