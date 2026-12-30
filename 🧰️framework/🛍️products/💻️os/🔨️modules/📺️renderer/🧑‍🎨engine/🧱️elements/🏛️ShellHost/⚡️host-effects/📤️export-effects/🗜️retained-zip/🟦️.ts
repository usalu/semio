import { hasGlbFraming } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";
import { parseByteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { zipEnding, zipRecord } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import type { SegmentedDownloadSinkFactory } from "../../../../📤️SegmentedDownload/🟦️.ts";

export const RETAINED_ZIP_ENCODING = "retained-zip-v1";
export const RETAINED_ZIP_MAXIMUM_BYTES = 3 * 1024 * 1024;
const maximumPlanBytes = 256 * 1024;
const maximumInlineMemberBytes = 750_000;
const utf8 = new TextEncoder();
const invalidArchivePath = /[^A-Za-z0-9._/-]/;

type PlannedEntry = { path: string; size: number } & ({ bytes: Uint8Array } | { reference: string });
type BoundRead = Readonly<{
  read: (reference: string, maximumBytes: number) => Promise<Uint8Array>;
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
export function decodeRetainedZipPlan(data: string): { revision: string; entries: PlannedEntry[] } {
  const invalid = () => new Error("retained-zip.invalid-plan");
  if (data.length > maximumPlanBytes || utf8.encode(data).length > maximumPlanBytes) throw invalid();
  const plan: unknown = JSON.parse(data);
  if (plan === null || typeof plan !== "object" || Object.keys(plan).length !== 3 ||
      !("version" in plan) || plan.version !== 1 || !("revision" in plan) || typeof plan.revision !== "string" ||
      !/^[0-9a-f]{64}$/.test(plan.revision) || !("entries" in plan) || !Array.isArray(plan.entries) ||
      plan.entries.length < 1 || plan.entries.length > 33) throw invalid();
  const paths = new Set<string>();
  let total = 22;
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
      const bytes = "text" in entry && typeof entry.text === "string" ? utf8.encode(entry.text)
        : "base64" in entry && typeof entry.base64 === "string" ? inlineBytes(entry.base64) : null;
      if (bytes === null) throw invalid();
      planned = { path, size: bytes.byteLength, bytes };
    }
    total += 76 + 2 * path.length + planned.size;
    if (total > RETAINED_ZIP_MAXIMUM_BYTES || ("bytes" in planned && planned.size > maximumInlineMemberBytes)) {
      throw new Error("retained-zip.extent");
    }
    return planned;
  });
  return { revision: plan.revision, entries };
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
      !filename.toLowerCase().endsWith(".zip") || /[/\\\u0000-\u001f\u007f-\u009f:]/.test(filename)) {
    throw new Error("retained-zip.invalid-download");
  }
  const { revision, entries } = decodeRetainedZipPlan(data);
  const total = 22 + entries.reduce((sum, entry) => sum + 76 + 2 * entry.path.length + entry.size, 0);
  const read = await beginRead(revision);
  assertActive();
  const sink = await sinkFactory(filename, mimeType);
  const directory: Uint8Array[] = [];
  let written = 0;
  const write = async (part: Uint8Array) => {
    assertActive();
    await sink.write(part);
    written += part.length;
    delivery.progress?.(Math.min(written, total - 1), total);
  };
  try {
    delivery.progress?.(0, total);
    for (const entry of entries) {
      const bytes = "bytes" in entry ? entry.bytes : await read.read(entry.reference, entry.size);
      assertActive();
      if (bytes.length !== entry.size) throw new Error("retained-zip.member-size");
      if (entry.path.toLowerCase().endsWith(".glb") && !hasGlbFraming(bytes)) throw new Error("retained-zip.invalid-glb");
      const record = zipRecord({ name: entry.path, bytes }, written);
      await write(record.local);
      if (bytes.length !== 0) await write(bytes);
      directory.push(record.directory);
    }
    const offset = written;
    for (const part of directory) await write(part);
    await write(zipEnding(directory.length, written - offset, offset, ""));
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
