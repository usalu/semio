import { createGlbStreamFraming } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";
import { BYTE_CHUNK_BYTES, parseByteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { StoredZipStream } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts";
import { BundleBudget } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🟦️.ts";
import type { SegmentedDownloadSinkFactory } from "../../../../📤️SegmentedDownload/🟦️.ts";

export const RETAINED_ZIP_ENCODING = "retained-zip-v1";
export const RETAINED_ZIP_MAXIMUM_BYTES = 3 * 1024 * 1024;
const maximumPlanBytes = 256 * 1024;
const maximumInlineMemberBytes = 750_000;
const utf8 = new TextEncoder();
const loneSurrogate = /[\uD800-\uDFFF]/u;
const invalidArchivePath = /[^A-Za-z0-9._/-]/;

/** 📏 The requested retained archive exceeds the admitted ZIP extent before delivery. */
export class RetainedZipArchiveSizeRefusal extends Error {
  readonly maximumBytes = RETAINED_ZIP_MAXIMUM_BYTES;
  constructor() { super("retained-zip.extent"); }
}

type PlannedEntry = { path: string; size: number } & ({ bytes: Uint8Array } | { reference: string });
type BoundRead = Readonly<{
  readRange: (reference: string, from: number, to: number, maximumBytes: number) => Promise<Uint8Array>;
  assertCurrent: () => Promise<void>;
}>;
type Delivery = Readonly<{
  signal: AbortSignal;
  active: () => boolean;
  beginRead: (revision: string) => Promise<BoundRead>;
  sinkFactory: SegmentedDownloadSinkFactory;
  progress?: (completed: number, total: number) => void;
}>;

function inlineBytes(value: string) {
  const decoded = atob(value);
  if (btoa(decoded) !== value) throw new Error("retained-zip.invalid-base64");
  return Uint8Array.from(decoded, char => char.charCodeAt(0));
}

/** 📋️ Admits all entries, including the final ZIP framing, before reading or writing any attachment. */
export function decodeRetainedZipPlan(data: string): { revision: string; entries: PlannedEntry[]; archiveBytes: number } {
  const invalid = () => new Error("retained-zip.invalid-plan");
  if (data.length > maximumPlanBytes || utf8.encode(data).length > maximumPlanBytes) throw invalid();
  const plan: unknown = JSON.parse(data);
  if (plan === null || typeof plan !== "object" || Object.keys(plan).length !== 3 ||
      !("version" in plan) || plan.version !== 1 || !("revision" in plan) || typeof plan.revision !== "string" ||
      !/^[0-9a-f]{64}$/.test(plan.revision) || !("entries" in plan) || !Array.isArray(plan.entries) ||
      plan.entries.length < 1 || plan.entries.length > 33) throw invalid();
  const paths = new Set<string>();
  const budget = new BundleBudget();
  const entries = plan.entries.map((entry: unknown): PlannedEntry => {
    if (entry === null || typeof entry !== "object" || Object.keys(entry).length !== 2 ||
        !("path" in entry) || typeof entry.path !== "string" || entry.path.length > 256 || invalidArchivePath.test(entry.path) ||
        entry.path.split("/").some(part => part === "" || part === "." || part === ".." || part.endsWith(".") ||
          /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/i.test(part))) throw invalid();
    const path = entry.path;
    const folded = path.toLowerCase();
    if ([...paths].some(prior => prior === folded || prior.startsWith(folded + "/") || folded.startsWith(prior + "/"))) throw invalid();
    paths.add(folded);
    let planned: PlannedEntry;
    if ("reference" in entry && typeof entry.reference === "string") {
      const file = parseByteFileUrl(entry.reference);
      if (file === null) throw invalid();
      planned = { path, size: file.byteSize, reference: entry.reference };
    } else {
      const bytes = "text" in entry && typeof entry.text === "string" && !loneSurrogate.test(entry.text) ? utf8.encode(entry.text)
        : "base64" in entry && typeof entry.base64 === "string" ? inlineBytes(entry.base64) : null;
      if (bytes === null) throw invalid();
      planned = { path, size: bytes.byteLength, bytes };
    }
    if ("bytes" in planned && planned.size > maximumInlineMemberBytes) throw new Error("retained-zip.extent");
    if (budget.admit(path.length, planned.size, RETAINED_ZIP_MAXIMUM_BYTES) !== null) throw new RetainedZipArchiveSizeRefusal();
    return planned;
  });
  return { revision: plan.revision, entries, archiveBytes: budget.archiveBytes() };
}

/** 🧳️ Writes ZIP records in order and publishes only while the original actor still owns the snapshot. */
export async function deliverRetainedZipPlan(filename: string, mimeType: string, data: string, delivery: Delivery): Promise<number> {
  const { signal, active, beginRead, sinkFactory } = delivery;
  const assertActive = () => {
    signal.throwIfAborted();
    if (!active()) throw new Error("retained-zip.owner-retired");
  };
  assertActive();
  if (mimeType !== "application/zip" || utf8.encode(filename).length > 255 || filename.length <= 4 ||
      loneSurrogate.test(filename) || !filename.toLowerCase().endsWith(".zip") || /[/\\\u0000-\u001f\u007f-\u009f:]/.test(filename)) {
    throw new Error("retained-zip.invalid-download");
  }
  const { revision, entries, archiveBytes: total } = decodeRetainedZipPlan(data);
  const read = await beginRead(revision);
  assertActive();
  const sink = await sinkFactory(filename, mimeType);
  const zip = new StoredZipStream();
  let written = 0;
  const write = async (part: Uint8Array) => {
    assertActive();
    if (part.length > total - written) throw new Error("retained-zip.extent");
    await sink.write(part);
    written += part.length;
    delivery.progress?.(Math.min(written, total - 1), total);
  };
  try {
    delivery.progress?.(0, total);
    for (const entry of entries) {
      const frame = entry.path.toLowerCase().endsWith(".glb") ? createGlbStreamFraming(entry.size) : undefined;
      const range = "reference" in entry
        ? async (from: number, to: number) => {
            assertActive();
            const bytes = await read.readRange(entry.reference, from, to, BYTE_CHUNK_BYTES);
            assertActive();
            if (bytes.length !== to - from) throw new Error("retained-zip.member-size");
            return bytes;
          }
        : async (from: number, to: number) => entry.bytes.subarray(from, to);
      await write(zip.beginEntry(entry.path));
      for (let from = 0; from < entry.size; from += BYTE_CHUNK_BYTES) {
        const bytes = await range(from, Math.min(from + BYTE_CHUNK_BYTES, entry.size));
        frame?.append(bytes);
        for (let at = 0; at < bytes.length; at += StoredZipStream.maximumChunkBytes) {
          await write(zip.writeChunk(bytes.subarray(at, at + StoredZipStream.maximumChunkBytes)));
        }
      }
      if (frame && !frame.valid()) throw new Error("retained-zip.invalid-glb");
      await write(zip.endEntry());
    }
    for (let part = zip.finishOne(); part !== null; part = zip.finishOne()) await write(part);
    if (written !== total) throw new Error("retained-zip.extent");
    await read.assertCurrent();
    assertActive();
    await sink.close();
    delivery.progress?.(written, total);
    return written;
  } catch (error) {
    await sink.abort(error).catch(() => undefined);
    throw error;
  }
}
