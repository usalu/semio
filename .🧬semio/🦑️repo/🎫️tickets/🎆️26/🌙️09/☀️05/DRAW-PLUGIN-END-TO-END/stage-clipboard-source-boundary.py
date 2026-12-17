from pathlib import Path
import difflib
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime")
changes={}
def edit(path, old, new):
 p=root/path
 original,current=changes.get(p,(p.read_text(),p.read_text()))
 if current.count(old)!=1: raise ValueError(f"anchor mismatch: {p}: {old[:80]}")
 changes[p]=(original,current.replace(old,new,1))
def append(path, text):
 p=root/path
 original,current=changes.get(p,(p.read_text(),p.read_text()))
 changes[p]=(original,current+text)
owner="🛰️runtime-singletons/snapshot-blob-owner.ts"
edit(owner,"beginBlobPageRead, type PagedBlobReference", "beginBlobPageRead, validPagedBlobReference, type PagedBlobReference")
append(owner,'''
/** 🪪️ Captures only exact receipts registered by the original live actor. */
export function captureSnapshotClipboardRoster(actorId: string, value: unknown) {
  const actor = actors.get(actorId);
  if (!actor?.current() || !value || typeof value !== "object" || Array.isArray(value)) throw new Error("clipboard.roster.actor");
  const roster = value as { kind?: unknown; roots?: unknown };
  if (Object.keys(roster).sort().join(",") !== "kind,roots" || roster.kind !== "SBR1" || !Array.isArray(roster.roots) || !roster.roots.length || roster.roots.length > ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS) throw new Error("clipboard.roster.invalid");
  const roots: PagedBlobReference[] = roster.roots.map((value: unknown) => {
    if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).sort().join(",") !== "pages,root,size,version") throw new Error("clipboard.roster.reference");
    const reference = value as PagedBlobReference;
    if (!validPagedBlobReference(reference)) throw new Error("clipboard.roster.reference");
    return Object.freeze({ version: reference.version, root: reference.root, size: reference.size, pages: reference.pages });
  });
  if (new Set(roots.map(root => root.root)).size !== roots.length) throw new Error("clipboard.roster.duplicate");
  Object.freeze(roots);
  const current = () => actors.get(actorId) === actor && actor.current() && roots.every(root => {
    const known = actor.known.get(root.root);
    return known?.version === root.version && known.size === root.size && known.pages === root.pages;
  });
  if (!current()) throw new Error("clipboard.roster.unknown-root");
  return Object.freeze({
    current,
    async verify(signal: AbortSignal, destinationCurrent: () => boolean, progress: (completed: number, total: number) => void) {
      const valid = () => current() && destinationCurrent();
      signal.throwIfAborted();
      if (!valid()) throw new Error("clipboard.roster.retired");
      const reader = beginBlobPageRead(roots, actor.store ?? browserBlobPageStore(globalThis.location.origin), signal, valid);
      const total = roots.reduce((sum, root) => sum + root.pages, 0);
      let completed = 0;
      for (const root of roots) {
        let hash = root.root;
        for (let index = 0; index < root.pages; index++) {
          const page = await reader.read(hash, signal);
          hash = Array.from(page.subarray(24, 56), byte => byte.toString(16).padStart(2, "0")).join("");
          progress(++completed, total);
          signal.throwIfAborted();
          if (!valid()) throw new Error("clipboard.roster.retired");
        }
      }
      if (!reader.complete() || !valid()) throw new Error("clipboard.roster.incomplete");
      return roots;
    },
  });
}
''')
workspace="🧵️turn-dispatch/workspace-clipboard.ts"
edit(workspace,'import { wireEffectToFriendly } from "../🪟️retained-ui-patch/🟦️.ts";', 'import { wireEffectToFriendly } from "../🪟️retained-ui-patch/🟦️.ts";\nimport { captureSnapshotClipboardRoster } from "../🛰️runtime-singletons/snapshot-blob-owner.ts";\nimport type { PagedBlobReference } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";\nimport { wireHostEffect } from "@semio-tech/framework/actor/wire-turn";')
edit(workspace,'const writersByActor = new Map<string, Set<ClipboardWriter>>();','''const writersByActor = new Map<string, Set<ClipboardWriter>>();
const rasterSources = new WeakMap<object, ReturnType<typeof captureSnapshotClipboardRoster>>();

function clipboardRasterRoster(fragment: unknown): unknown | undefined {
  if (!fragment || typeof fragment !== "object" || !("packBytes" in fragment)) return undefined;
  const raw = fragment.packBytes;
  if (!(raw instanceof Uint8Array) && !Array.isArray(raw)) return undefined;
  if (raw.length < 4 || raw[0] !== 83 || raw[1] !== 66 || raw[2] !== 82 || raw[3] !== 49) return undefined;
  if (raw.length < 6 || raw.length > 38918 || (Array.isArray(raw) && !raw.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255))) throw new Error("clipboard.roster.bytes");
  const bytes = Uint8Array.from(raw);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const count = view.getUint16(4);
  if (!count || count > 1024 || bytes.length !== 6 + count * 38) throw new Error("clipboard.roster.bytes");
  const roots = Array.from({length: count}, (_, index) => {
    const offset = 6 + index * 38;
    return {version: 1, root: Array.from(bytes.subarray(offset, offset + 32), byte => byte.toString(16).padStart(2, "0")).join(""), size: view.getUint32(offset + 32), pages: view.getUint16(offset + 36)};
  });
  return {kind: "SBR1", roots};
}

/** 🔗️ Associates a trusted actor effect roster with the exact retained fragment. */
function retainWorkspaceClipboardRaster(fragment: unknown, source: ReturnType<typeof captureSnapshotClipboardRoster>): void {
  if (!fragment || typeof fragment !== "object") throw new Error("clipboard.roster.fragment");
  rasterSources.set(fragment, source);
}

/** 📥️ Verifies the complete actor-authorized pages while the exact entry and operation remain current. */
export async function verifyWorkspaceClipboardRaster(fragment: unknown, current: () => boolean, signal: AbortSignal, progress: (completed: number, total: number) => void) {
  if (!fragment || typeof fragment !== "object") throw new Error("clipboard.roster.fragment");
  const source = rasterSources.get(fragment);
  if (!source) throw new Error("clipboard.roster.unavailable");
  return source.verify(signal, () => rasterSources.get(fragment) === source && current(), progress);
}''')
append(workspace,'''
/** 🎟️ Binds verified roots to one exact retained entry and admitted destination operation. */
export function beginWorkspaceClipboardRasterPaste(fragment: object, destination: object, operation: object,
  current: (entry: object, destination: object, operation: object) => boolean, signal: AbortSignal) {
  const source = rasterSources.get(fragment);
  if (!source || !current(fragment, destination, operation)) throw new Error("clipboard.paste.owner");
  let started = false, consumed = false;
  const valid = () => rasterSources.get(fragment) === source && source.current() && current(fragment, destination, operation);
  return Object.freeze({
    async verify(progress: (completed: number, total: number) => void) {
      signal.throwIfAborted();
      if (started || !valid()) throw new Error("clipboard.paste.owner");
      started = true;
      const roots = await source.verify(signal, valid, progress);
      signal.throwIfAborted();
      if (!valid()) throw new Error("clipboard.paste.owner");
      return Object.freeze({
        consume(expectedDestination: object, expectedOperation: object) {
          signal.throwIfAborted();
          if (consumed || expectedDestination !== destination || expectedOperation !== operation || !valid()) throw new Error("clipboard.paste.owner");
          consumed = true;
          return roots;
        },
      });
    },
  });
}
''')
edit(workspace,'''    for (const write of writers) if (write(decoded.clipboardWrite.fragment)) return false;''','''    const payload = decoded.clipboardWrite as { fragment: unknown };
    const roster = clipboardRasterRoster(payload.fragment);
    const source = roster === undefined ? undefined : captureSnapshotClipboardRoster(actorId, roster);
    for (const write of writers) if (write(payload.fragment)) {
      if (source) retainWorkspaceClipboardRaster(payload.fragment, source);
      return false;
    }''')
append(workspace,'''
/** 🧭️ Preflights the queued retained entry, then binds only the original admitted operation receipt. */
export async function prepareQueuedClipboardRasterPaste(fragment: object, destination: object, actorId: string, receiver: number,
  current: (entry: object, destination: object) => boolean, signal: AbortSignal,
  progress: (completed: number, total: number) => void) {
  const operationMarker = Object.freeze({});
  const lease = beginWorkspaceClipboardRasterPaste(fragment, destination, operationMarker,
    (entry, target) => current(entry, target), signal);
  const verified = await lease.verify(progress);
  let phase: "prepared" | "bound" | "replied" | "closed" = "prepared";
  let receipt: Readonly<{operationId: string; generation: string}> | undefined;
  const live = () => !signal.aborted && current(fragment, destination);
  const decimal = (value: string) => /^(0|[1-9][0-9]*)$/.test(value) && value.length <= 20 && BigInt(value) <= 0xffffffffffffffffn;
  return Object.freeze({
    bindStarted(started: Readonly<{operationId: string; generation: string}>) {
      signal.throwIfAborted();
      if (phase !== "prepared" || !live() || !decimal(started.operationId) || !decimal(started.generation)) throw new Error("clipboard.paste.admission");
      receipt = Object.freeze({operationId: started.operationId, generation: started.generation});
      phase = "bound";
    },
    reply(origin: Readonly<{actorId: string; receiver: number; operationId: string; generation: string}>, publish: (roots: readonly PagedBlobReference[]) => void) {
      signal.throwIfAborted();
      if (phase !== "bound" || !live() || origin.actorId !== actorId || origin.receiver !== receiver || origin.operationId !== receipt?.operationId || origin.generation !== receipt.generation) throw new Error("clipboard.paste.origin");
      const roots = verified.consume(destination, operationMarker);
      if (!live()) throw new Error("clipboard.paste.retired");
      phase = "replied";
      publish(roots);
    },
    close() { phase = "closed"; },
  });
}
''')
append(workspace,'''
/** 📨️ Replies only to a framework-attributed request from the bound original operation. */
export function completeQueuedClipboardRasterRequest(actorId: string, raw: unknown,
  gate: Awaited<ReturnType<typeof prepareQueuedClipboardRasterPaste>>) {
  const effect = wireHostEffect(raw);
  if (effect.tag !== "clipboard-raster-request" || !effect.operationOrigin || !effect.val || typeof effect.val !== "object") throw new Error("clipboard.paste.request");
  const req = (effect.val as {req?: unknown}).req;
  if (typeof req !== "bigint" || req <= 0n) throw new Error("clipboard.paste.request");
  let reply: {kind: "completed"; payload: {req: bigint; outcome: {tag: "ok"; val: number[]}}} | undefined;
  gate.reply({actorId, receiver: effect.operationOrigin.receiver, operationId: String(effect.operationOrigin.operation), generation: String(effect.operationOrigin.generation)}, () => {
    reply = {kind: "completed", payload: {req, outcome: {tag: "ok", val: []}}};
  });
  if (!reply) throw new Error("clipboard.paste.reply");
  return reply;
}
''')
wire=Path("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts")
a=wire.read_text();b=a.replace('if (row.tag !== "load-operation-document") return row as WireVariant;', 'if (row.tag !== "load-operation-document" && row.tag !== "clipboard-raster-request") return row as WireVariant;')
old='  return { tag: "load-document", val: payload, operationOrigin: { receiver: small(token.receiver, 0xffffffff), operation: wide(token.operation), generation: wide(token.generation), sequence: small(token.sequence, 0xffffffff), attempt } };'
new='''  const operationOrigin = { receiver: small(token.receiver, 0xffffffff), operation: wide(token.operation), generation: wide(token.generation), sequence: small(token.sequence, 0xffffffff), attempt };
  if (row.tag === "clipboard-raster-request") {
    if (Object.keys(payload).join(",") !== "req" || Object.keys(token).sort().join(",") !== "attempt,generation,operation,receiver,sequence") throw new Error("clipboard.paste.request");
    const req = wide(payload.req);
    if (req === 0n) throw new Error("clipboard.paste.request");
    return {tag: "clipboard-raster-request", val: {req}, operationOrigin};
  }
  return { tag: "load-document", val: payload, operationOrigin };'''
if b.count(old)!=1: raise ValueError("wire origin anchor mismatch")
b=b.replace(old,new);changes[wire]=(a,b)
patch="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile=f"a/{p}",tofile=f"b/{p}")) for p,(a,b) in changes.items())
Path(__file__).with_name("clipboard-source-boundary.DRAFT.patch").write_text(patch)
