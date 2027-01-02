/** 🔗️ Where a page without a hub finds a linked artifact: among its open programs, else among the documents kept on this
 * device, which are read in a program of their own that is never shown. Either way the bytes are the target's snapshot Pack,
 * exported through the same media port the hub path reads.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHost}. */
import { parseSurfaceAppId, type AppDefinition, type ArtifactDialect } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { Blake3Hasher, blake3Hex } from "@semio-tech/framework-hash";
import { readSnapshotPack } from "../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🟦️.ts";
import policy from "../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🔣️.json" with { type: "json" };
import type { ArtifactLink } from "../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/🟦️.ts";
import type { LinkedArtifactSourceV1 } from "../../🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";

export type LinkedProgramHandleV1 = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readAppDocumentIdentity" | "submitMediaExport" | "pollMediaExport" | "cancelMediaExport" | "takeMediaExportChunk">;
export type LinkedPluginV1 = Readonly<{ handle: LinkedProgramHandleV1; apps: readonly AppDefinition[] }>;
export type LinkedOpenProgramV1 = Readonly<{ pluginId: string; appId: string; instanceId: number; documentId?: string }>;

/** 🪝️ What the source needs from the shell. */
export type LinkedArtifactPortV1 = Readonly<{
  openPrograms: () => readonly LinkedOpenProgramV1[];
  plugin: (pluginId: string) => LinkedPluginV1 | undefined;
  loadPlugin: (pluginId: string, signal: AbortSignal) => Promise<void>;
  keptDocument: (documentId: string, signal: AbortSignal) => LocalDocument | undefined | Promise<LocalDocument | undefined>;
  readKept: (document: LocalDocument, signal: AbortSignal) => Promise<Uint8Array | null>;
  drain: (handle: LinkedProgramHandleV1, instanceId: number) => Promise<void>;
  blob: (hash: string) => Promise<Readonly<{ bytes: Uint8Array; mediaType: string }> | undefined>;
  expectedRevision?: bigint;
}>;

const unavailable = (): Error => new Error("link-read.target-unavailable");
const sameDialect = (left: ArtifactDialect | undefined, right: ArtifactDialect): boolean => left?.artifactKind === right.artifactKind && left.standard === right.standard && left.subset === right.subset;

async function exportSnapshot(handle: LinkedProgramHandleV1, instanceId: number, documentId: string, signal: AbortSignal, expectedRevision?: bigint, checkpoint?: string): Promise<Uint8Array> {
  signal.throwIfAborted();
  const identity = await handle.readAppDocumentIdentity(instanceId);
  if (identity.app_instance_id !== instanceId || identity.parent_document_id !== documentId) throw new Error("link-read.stale-target");
  if (expectedRevision !== undefined && identity.base_revision !== expectedRevision) throw new Error("link-read.stale-target");
  const bytes = await readSnapshotPack(
    {
      submit: (port, document, revision) => checkpoint === undefined
        ? handle.submitMediaExport(instanceId, port, document, revision)
        : handle.submitMediaExport(instanceId, port, document, revision, undefined, undefined, undefined, checkpoint),
      poll: (operation) => handle.pollMediaExport(instanceId, operation),
      take: (operation) => handle.takeMediaExportChunk(instanceId, operation),
      cancel: (operation) => handle.cancelMediaExport(instanceId, operation),
    },
    { instance: instanceId, documentId, revision: identity.base_revision },
    { signal, deadlineMs: Date.now() + 120_000, assertCurrent: () => signal.throwIfAborted(), progress: () => {}, yieldTurn: () => new Promise((resolve) => setTimeout(resolve, 0)) },
  );
  try {
    signal.throwIfAborted();
    const current = await handle.readAppDocumentIdentity(instanceId);
    signal.throwIfAborted();
    if (current.parent_document_id !== documentId || current.base_revision !== identity.base_revision || current.app_instance_id !== identity.app_instance_id) throw new Error("link-read.stale-target");
    return bytes;
  } catch (error) {
    bytes.fill(0);
    throw error;
  }
}

export function createLinkedArtifactSourceV1(port: LinkedArtifactPortV1): LinkedArtifactSourceV1 {
  let keptTail: Promise<unknown> = Promise.resolve();

  const blob = async (pin: Extract<ArtifactLink["pin"], { kind: "snapshot" }>): Promise<Uint8Array> => {
    const { hash, size, mediaType } = pin.blob;
    if (!/^[a-f0-9]{64}$/.test(hash) || size < 1n || size > BigInt(policy.maximumBytes) || mediaType !== policy.mediaType) throw new Error("link-read.invalid-blob");
    const stored = await port.blob(hash);
    if (!stored) throw unavailable();
    if (BigInt(stored.bytes.byteLength) !== size || blake3Hex(stored.bytes) !== hash) throw new Error("link-read.blob-integrity");
    return stored.bytes.slice();
  };

  /** 🪟️ `null` when no open program holds the target; a program of another dialect is refused. */
  const fromOpenProgram = async (target: ArtifactLink["target"], signal: AbortSignal, checkpoint?: string): Promise<Uint8Array | null> => {
    let foreign = false;
    let selected: { program: LinkedOpenProgramV1; handle: LinkedProgramHandleV1 } | undefined;
    const seen = new Set<string>();
    for (const program of port.openPrograms()) {
      signal.throwIfAborted();
      if (program.documentId !== undefined && program.documentId !== target.artifactId) continue;
      const plugin = port.plugin(program.pluginId);
      if (!plugin) continue;
      const identity = await plugin.handle.readAppDocumentIdentity(program.instanceId).catch(() => null);
      if (!identity || identity.app_instance_id !== program.instanceId || identity.parent_document_id !== target.artifactId) continue;
      if (!sameDialect(plugin.apps.find((app) => app.id === program.appId)?.dialect, target.dialect)) {
        foreign = true;
        continue;
      }
      const key = JSON.stringify([program.pluginId, program.instanceId]);
      if (seen.has(key)) continue;
      seen.add(key);
      if (selected) throw unavailable();
      selected = { program, handle: plugin.handle };
    }
    if (selected) {
      const { program, handle } = selected;
      const bytes = await exportSnapshot(handle, program.instanceId, target.artifactId, signal, port.expectedRevision, checkpoint);
      if (!port.openPrograms().some((entry) => entry.pluginId === program.pluginId && entry.appId === program.appId && entry.instanceId === program.instanceId)) {
        bytes.fill(0);
        throw new Error("link-read.stale-target");
      }
      return bytes;
    }
    if (foreign) throw new Error("link-read.target-dialect");
    return null;
  };

  const fromKeptDocument = async (target: ArtifactLink["target"], signal: AbortSignal, checkpoint?: string): Promise<Uint8Array> => {
    signal.throwIfAborted();
    const document = await port.keptDocument(target.artifactId, signal);
    signal.throwIfAborted();
    const surface = document?.surface;
    if (!document || !surface) throw unavailable();
    if (!sameDialect(parseSurfaceAppId(surface.appId).dialect, target.dialect)) throw new Error("link-read.target-dialect");
    if (!port.plugin(surface.pluginId)) await port.loadPlugin(surface.pluginId, signal);
    const plugin = port.plugin(surface.pluginId);
    const app = plugin?.apps.find((entry) => entry.id === surface.appId);
    if (!plugin || !app || app.io?.artifactSchema !== document.schema || !plugin.handle.loadAppDocumentArchive) throw unavailable();
    const bytes = await port.readKept(document, signal);
    signal.throwIfAborted();
    if (bytes === null) throw unavailable();
    const archive = decodeDocumentArchiveBytes(bytes);
    return exportArchiveSnapshot({
      handle: plugin.handle,
      appId: app.id,
      drain: (instance) => port.drain(plugin.handle, instance),
    }, target.artifactId, archive, signal, port.expectedRevision, checkpoint);
  };

  return {
    async read(link, signal) {
      if (link.pin.kind === "snapshot") return blob(link.pin);
      const checkpoint = link.pin.kind === "checkpoint" ? link.pin.id : undefined;
      if (checkpoint?.trim() === "") throw new Error("link-read.invalid-link");
      const open = await fromOpenProgram(link.target, signal, checkpoint);
      if (open !== null) return open;
      const kept = keptTail.then(() => fromKeptDocument(link.target, signal, checkpoint));
      keptTail = kept.catch(() => {});
      return kept;
    },
  };
}

/** 💾️ Proves that the kept archive itself can produce the linked snapshot, without consulting open programs. */
export async function verifyKeptArtifactV1(port: LinkedArtifactPortV1, artifactId: string, dialect: ArtifactDialect, signal: AbortSignal, revision?: bigint): Promise<void> {
  const bytes = await readKeptSnapshot(port, artifactId, dialect, signal, revision);
  bytes.fill(0);
}

type LinkedArchiveV1 = Parameters<NonNullable<LinkedProgramHandleV1["loadAppDocumentArchive"]>>[1];
type LinkedArchivePortV1 = Readonly<{
  handle: LinkedProgramHandleV1;
  appId: string;
  drain: (instance: number) => Promise<void>;
}>;

async function exportArchiveSnapshot(port: LinkedArchivePortV1, artifactId: string, archive: LinkedArchiveV1, signal: AbortSignal, revision?: bigint, checkpoint?: string): Promise<Uint8Array> {
  const { handle } = port;
  if (!handle.loadAppDocumentArchive) throw unavailable();
  signal.throwIfAborted();
  const instance = await handle.createApp(port.appId);
  try {
    signal.throwIfAborted();
    await handle.loadAppDocumentArchive(instance, archive, signal, () => {});
    return await exportSnapshot(handle, instance, artifactId, signal, revision, checkpoint);
  } finally {
    await port.drain(instance).catch(() => {});
    await handle.destroyApp(instance).catch((error: unknown) => console.error("[os-shell] linked artifact instance retirement failed", error));
  }
}

async function hashSnapshot(bytes: Uint8Array, signal: AbortSignal): Promise<Readonly<{ hash: string; size: number }>> {
  const blockBytes = 128 * 1024;
  const hasher = new Blake3Hasher();
  let deadline = performance.now() + 5;
  try {
    for (let start = 0; start < bytes.byteLength; start += blockBytes) {
      signal.throwIfAborted();
      hasher.update(bytes.subarray(start, start + blockBytes));
      if (start + blockBytes < bytes.byteLength && performance.now() >= deadline) {
        await new Promise<void>((resume) => setTimeout(resume, 0));
        deadline = performance.now() + 5;
      }
    }
    signal.throwIfAborted();
    return { hash: Array.from(hasher.digest(), (byte) => byte.toString(16).padStart(2, "0")).join(""), size: bytes.byteLength };
  } finally {
    bytes.fill(0);
  }
}

/** 🪪️ Hashes the snapshot reproduced by a private instance from a verified document archive. */
export async function hashArchivedArtifactV1(port: LinkedArchivePortV1, artifactId: string, archive: LinkedArchiveV1, signal: AbortSignal, revision?: bigint) {
  return hashSnapshot(await exportArchiveSnapshot(port, artifactId, archive, signal, revision), signal);
}

/** 🔏️ Hashes the kept document's own snapshot under its exact revision. */
export async function hashKeptArtifactV1(port: LinkedArtifactPortV1, artifactId: string, dialect: ArtifactDialect, signal: AbortSignal, revision?: bigint) {
  return hashSnapshot(await readKeptSnapshot(port, artifactId, dialect, signal, revision), signal);
}

function readKeptSnapshot(port: LinkedArtifactPortV1, artifactId: string, dialect: ArtifactDialect, signal: AbortSignal, revision?: bigint) {
  const source = createLinkedArtifactSourceV1({ ...port, openPrograms: () => [], expectedRevision: revision });
  return source.read({ target: { artifactId, dialect }, pin: { kind: "head" }, role: "attachment" }, signal);
}
