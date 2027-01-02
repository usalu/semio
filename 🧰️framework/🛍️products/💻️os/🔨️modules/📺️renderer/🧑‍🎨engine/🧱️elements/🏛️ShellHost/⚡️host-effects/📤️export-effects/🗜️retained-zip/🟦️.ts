import { createGlbStreamFraming } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";
import { BYTE_CHUNK_BYTES, parseByteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { StoredZipStream } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts";
import { BundleBudget } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🟦️.ts";
import { drainSegmentedMediaExport, parseSegmentedDownloadMarker, type SegmentedDownloadSinkFactory } from "../../../../📤️SegmentedDownload/🟦️.ts";

import catalogPolicy from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json" with { type: "json" };
import planSchema from "./🧬️.json" with { type: "json" };

const { segmentedMediaType, maximumInlinePlanBytes, maximumSegmentedPlanBytes } = planSchema.$defs.transport.const;
export const RETAINED_ZIP_PLAN_MEDIA_TYPE = segmentedMediaType;
export const RETAINED_ZIP_ENCODING = "retained-zip-v1";
const { streamedArchiveBytes, meshBytes, meshCount } = catalogPolicy.const;
export const RETAINED_ZIP_MAXIMUM_BYTES = streamedArchiveBytes;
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
  if (value.length > Math.ceil(maximumInlineMemberBytes / 3) * 4) throw new Error("retained-zip.extent");
  const decoded = atob(value);
  if (btoa(decoded) !== value) throw new Error("retained-zip.invalid-base64");
  return Uint8Array.from(decoded, char => char.charCodeAt(0));
}

/** 📋️ Admits all entries, including the final ZIP framing, before reading or writing any attachment. */
export function decodeRetainedZipPlan(data: string): { revision: string; entries: PlannedEntry[]; archiveBytes: number } {
  if (data.length > maximumInlinePlanBytes || utf8.encode(data).length > maximumInlinePlanBytes) throw new Error("retained-zip.invalid-plan");
  return parseRetainedZipPlan(data);
}

type RetainedZipPlan = ReturnType<typeof parseRetainedZipPlan>;

function parseRetainedZipPlan(data: string): { revision: string; entries: PlannedEntry[]; archiveBytes: number } {
  const invalid = () => new Error("retained-zip.invalid-plan");
  const plan: unknown = JSON.parse(data);
  if (plan === null || typeof plan !== "object" || Object.keys(plan).length !== 3 ||
      !("version" in plan) || plan.version !== 1 || !("revision" in plan) || typeof plan.revision !== "string" ||
      !/^[0-9a-f]{64}$/.test(plan.revision) || !("entries" in plan) || !Array.isArray(plan.entries) ||
      plan.entries.length < 1 || plan.entries.length > meshCount + 1) throw invalid();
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
      if (file.byteSize > meshBytes) throw new Error("retained-zip.member-size");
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

function assertRetainedZipOwner({ signal, active }: Delivery) {
  signal.throwIfAborted();
  if (!active()) throw new Error("retained-zip.owner-retired");
}

function assertRetainedZipFilename(filename: string, mimeType: string) {
  if (mimeType !== "application/zip" || utf8.encode(filename).length > 255 || filename.length <= 4 ||
      loneSurrogate.test(filename) || !filename.toLowerCase().endsWith(".zip") || /[/\\\u0000-\u001f\u007f-\u009f:]/.test(filename)) {
    throw new Error("retained-zip.invalid-download");
  }
}

/** 🧳️ Writes an inline retained ZIP plan for the original actor's snapshot. */
export async function deliverRetainedZipPlan(filename: string, mimeType: string, data: string, delivery: Delivery): Promise<number> {
  assertRetainedZipOwner(delivery);
  assertRetainedZipFilename(filename, mimeType);
  return writeRetainedZip(filename, decodeRetainedZipPlan(data), delivery);
}

/** 🫙️ Reads a bounded UTF-8 plan from the actor before claiming attachment reads or opening the ZIP sink. */
export async function deliverSegmentedRetainedZipPlan(
  filename: string, operation: string, marker: string | undefined,
  takeChunk: (operation: bigint) => Promise<Uint8Array | undefined>, delivery: Delivery,
): Promise<number> {
  assertRetainedZipOwner(delivery);
  assertRetainedZipFilename(filename, "application/zip");
  if (parseSegmentedDownloadMarker(marker) !== "identity") throw new Error("retained-zip.invalid-plan");
  const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  const plan: string[] = [];
  await drainSegmentedMediaExport(filename, RETAINED_ZIP_PLAN_MEDIA_TYPE, operation, marker, (id) => {
    assertRetainedZipOwner(delivery);
    return takeChunk(id);
  }, {
    signal: delivery.signal,
    maximumBytes: maximumSegmentedPlanBytes,
    sinkFactory: async () => ({
      write: async (bytes) => { assertRetainedZipOwner(delivery); plan.push(decoder.decode(bytes, { stream: true })); },
      close: async () => { assertRetainedZipOwner(delivery); plan.push(decoder.decode()); },
      abort: async () => { plan.length = 0; },
    }),
  });
  const parsed = parseRetainedZipPlan(plan.join(""));
  plan.length = 0;
  return writeRetainedZip(filename, parsed, delivery);
}

async function writeRetainedZip(filename: string, { revision, entries, archiveBytes: total }: RetainedZipPlan, delivery: Delivery): Promise<number> {
  const { beginRead, sinkFactory } = delivery;
  const assertActive = () => assertRetainedZipOwner(delivery);
  assertActive();
  const read = await beginRead(revision);
  assertActive();
  const sink = await sinkFactory(filename, "application/zip");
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
