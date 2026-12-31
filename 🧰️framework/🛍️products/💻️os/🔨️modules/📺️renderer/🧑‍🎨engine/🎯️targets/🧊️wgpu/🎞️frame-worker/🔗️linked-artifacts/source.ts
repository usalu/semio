import { blake3Hex } from "@semio-tech/framework-hash";
import { readSnapshotPack } from "../../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🟦️.ts";
import policy from "../../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🔣️.json" with {type:"json"};
import type { LinkedArtifactSourceV1 } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";
import type { WgpuLinkedProgramV1 } from "../../🐚️plugin-bridge/🔗️linked-read/🟦️.ts";
import type { WgpuPluginHandle } from "../../🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";

type SourcePort = Readonly<{
  programs(): readonly WgpuLinkedProgramV1[];
  handle(pluginId: string): WgpuPluginHandle | undefined;
  current(program: WgpuLinkedProgramV1, handle: WgpuPluginHandle): boolean;
  blob(hash: string): Promise<Readonly<{bytes: Uint8Array; mediaType: string}> | undefined>;
}>;

async function abortable<T>(signal: AbortSignal, work: () => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  let rejectAbort: (() => void) | undefined;
  const aborted = new Promise<never>((_, reject) => {
    rejectAbort = () => reject(signal.reason ?? new Error("link-read.cancelled"));
    signal.addEventListener("abort", rejectAbort, { once: true });
    if (signal.aborted) rejectAbort();
  });
  try { return await Promise.race([work(), aborted]); }
  finally { if (rejectAbort) signal.removeEventListener("abort", rejectAbort); }
}

/** 🔗️ Reads an admitted open actor or a content-addressed snapshot without borrowing a retired owner. */
export function createWgpuLinkedArtifactSourceV1(port: SourcePort, lifetime: AbortSignal): LinkedArtifactSourceV1 {
  return { async read(link, caller) {
    const signal = AbortSignal.any([caller, lifetime]);
    return abortable(signal, async () => {
    signal.throwIfAborted();
    if (link.pin.kind === "snapshot") {
      const { hash, size, mediaType } = link.pin.blob;
      if (!/^[a-f0-9]{64}$/.test(hash) || size < 1n || size > BigInt(policy.maximumBytes) || mediaType !== policy.mediaType) throw new Error("link-read.invalid-blob");
      const stored = await port.blob(hash);
      signal.throwIfAborted();
      if (!stored) throw new Error("link-read.target-unavailable");
      if (BigInt(stored.bytes.byteLength) !== size || blake3Hex(stored.bytes) !== hash) throw new Error("link-read.blob-integrity");
      return stored.bytes.slice();
    }
    if (link.pin.kind !== "head") throw new Error("link-read.target-unavailable");
    let foreign = false;
    for (const program of port.programs()) {
      signal.throwIfAborted();
      const handle = port.handle(program.pluginId);
      if (!handle || !port.current(program, handle)) continue;
      const identity = await handle.readAppDocumentIdentity(program.instanceId).catch(() => undefined);
      signal.throwIfAborted();
      if (!identity || !port.current(program, handle) || identity.parentDocumentId !== link.target.artifactId || identity.appInstanceId !== program.instanceId) continue;
      const dialect = handle.manifest.apps.find(app => app.id === program.appId)?.dialect;
      if (!dialect || typeof dialect !== "object" || !("artifactKind" in dialect) || !("standard" in dialect) || !("subset" in dialect) || dialect.artifactKind !== link.target.dialect.artifactKind || dialect.standard !== link.target.dialect.standard || dialect.subset !== link.target.dialect.subset) { foreign = true; continue; }
      if (!/^(0|[1-9][0-9]*)$/.test(identity.baseRevision)) throw new Error("link-read.stale-target");
      const revision = BigInt(identity.baseRevision);
      if (revision > 0xffffffffffffffffn) throw new Error("link-read.stale-target");
      const current = () => { signal.throwIfAborted(); if (!port.current(program, handle)) throw new Error("link-read.stale-target"); };
      const bytes = await readSnapshotPack({
        submit: (media, document, base) => handle.submitMediaExport(program.instanceId, media, document, base),
        poll: operation => handle.pollMediaExport(program.instanceId, operation),
        take: operation => handle.takeMediaExportChunk(program.instanceId, operation),
        cancel: operation => handle.cancelMediaExport(program.instanceId, operation),
      }, { instance: program.instanceId, documentId: link.target.artifactId, revision }, {
        signal, deadlineMs: Date.now() + 120_000, assertCurrent: current, progress: () => {}, yieldTurn: () => new Promise(resolve => setTimeout(resolve, 0)),
      });
      try {
        current();
        const after = await handle.readAppDocumentIdentity(program.instanceId);
        current();
        if (after.appInstanceId !== identity.appInstanceId || after.parentDocumentId !== identity.parentDocumentId || after.baseRevision !== identity.baseRevision) throw new Error("link-read.stale-target");
        return bytes;
      } catch (error) { bytes.fill(0); throw error; }
    }
    throw new Error(foreign ? "link-read.target-dialect" : "link-read.target-unavailable");
    });
  } };
}
