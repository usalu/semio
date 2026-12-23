/** 📦️ ISO-BMFF / QuickTime video-track probe over a `Blob`: reads only the box headers and `moov`, never the media data.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | media-import}.
 * @see ISO/IEC 14496-12 (boxes, sample tables, composition offsets, edit lists) and ISO/IEC 14496-15 Annex E (codec strings).
 */

/** 📦️ One sample in decode order: its byte range, presentation time relative to the track's start, whether a decoder may
 * start at it, and whether the edit list shows it at all (pre-roll is decoded but never sampled). */
export type Mp4VideoSampleV1 = { readonly offset: number; readonly size: number; readonly timeMs: number; readonly sync: boolean; readonly shown: boolean };

/** 🎞️ The first video track of a file. `codec` is the WebCodecs codec string when this probe can derive one; `samples` is
 * empty for fragmented files, whose tables live outside `moov`. */
export type Mp4VideoTrackV1 = {
  readonly fourcc: string;
  readonly family: "avc" | "hevc" | "vp9" | "av1" | "mjpeg" | "other";
  readonly codec: string | null;
  readonly description: Uint8Array | null;
  readonly width: number;
  readonly height: number;
  readonly rotation: 0 | 90 | 180 | 270;
  readonly durationMs: number;
  readonly samples: readonly Mp4VideoSampleV1[];
  readonly shownInTimeOrder: readonly number[];
};

const MOVIE_BYTES_MAXIMUM = 64 * 1024 * 1024;
const SAMPLE_MAXIMUM = 2_000_000;

type Box = { readonly type: string; readonly start: number; readonly end: number };

const fourccAt = (view: DataView, offset: number): string => String.fromCharCode(view.getUint8(offset), view.getUint8(offset + 1), view.getUint8(offset + 2), view.getUint8(offset + 3));

function boxes(view: DataView, start: number, end: number): Box[] {
  const found: Box[] = [];
  let offset = start;
  while (offset + 8 <= end) {
    let size = view.getUint32(offset);
    let header = 8;
    if (size === 1) {
      if (offset + 16 > end) break;
      size = Number(view.getBigUint64(offset + 8));
      header = 16;
    } else if (size === 0) size = end - offset;
    if (size < header || offset + size > end) break;
    found.push({ type: fourccAt(view, offset + 4), start: offset + header, end: offset + size });
    offset += size;
  }
  return found;
}

const child = (view: DataView, box: Box | undefined, type: string): Box | undefined => box && boxes(view, box.start, box.end).find((entry) => entry.type === type);

async function movieBytes(blob: Blob, signal: AbortSignal): Promise<Uint8Array | null> {
  let offset = 0;
  for (let count = 0; offset + 8 <= blob.size && count < 4096; count += 1) {
    signal.throwIfAborted();
    const head = new DataView(await blob.slice(offset, offset + 16).arrayBuffer());
    let size = head.getUint32(0);
    let header = 8;
    if (size === 1 && head.byteLength >= 16) {
      size = Number(head.getBigUint64(8));
      header = 16;
    } else if (size === 0) size = blob.size - offset;
    if (size < header) return null;
    if (fourccAt(head, 4) === "moov") return size - header > MOVIE_BYTES_MAXIMUM || offset + size > blob.size ? null : new Uint8Array(await blob.slice(offset + header, offset + size).arrayBuffer());
    offset += size;
  }
  return null;
}

const hex = (value: number, width = 2): string => value.toString(16).padStart(width, "0");

/** 🔤️ `avc1.PPCCLL` from an `avcC` payload. */
export function avcCodecStringV1(fourcc: string, description: Uint8Array): string {
  return `${fourcc}.${hex(description[1] ?? 0)}${hex(description[2] ?? 0)}${hex(description[3] ?? 0)}`;
}

/** 🔤️ `hvc1.[space]profile.compatibility.tierLevel[.constraints]` from an `hvcC` payload: the compatibility flags are bit
 * reversed and trailing zero constraint bytes are omitted. */
export function hevcCodecStringV1(fourcc: string, description: Uint8Array): string | null {
  if (description.length < 13) return null;
  const view = new DataView(description.buffer, description.byteOffset, description.byteLength);
  const profile = view.getUint8(1);
  const compatibility = view.getUint32(2);
  let reversed = 0;
  for (let bit = 0; bit < 32; bit += 1) reversed = (reversed | (((compatibility >>> bit) & 1) << (31 - bit))) >>> 0;
  const constraints = [...description.subarray(6, 12)];
  while (constraints.length > 0 && constraints[constraints.length - 1] === 0) constraints.pop();
  return [fourcc, `${["", "A", "B", "C"][profile >> 6]}${profile & 31}`, reversed.toString(16).toUpperCase(), `${profile & 32 ? "H" : "L"}${view.getUint8(12)}`, ...constraints.map((byte) => byte.toString(16).toUpperCase())].join(".");
}

const FAMILIES: Readonly<Record<string, Mp4VideoTrackV1["family"]>> = { avc1: "avc", avc3: "avc", hvc1: "hevc", hev1: "hevc", vp09: "vp9", av01: "av1", jpeg: "mjpeg", mjpg: "mjpeg", mjpa: "mjpeg" };

function sampleEntry(view: DataView, stsd: Box): Pick<Mp4VideoTrackV1, "fourcc" | "family" | "codec" | "description" | "width" | "height"> | null {
  if (view.getUint32(stsd.start + 4) < 1) return null;
  const entry = stsd.start + 8;
  const end = Math.min(stsd.end, entry + view.getUint32(entry));
  const fourcc = fourccAt(view, entry + 4);
  const family = FAMILIES[fourcc] ?? "other";
  const config = boxes(view, entry + 86, end).find((box) => box.type === (family === "avc" ? "avcC" : family === "hevc" ? "hvcC" : ""));
  const description = config ? new Uint8Array(view.buffer.slice(view.byteOffset + config.start, view.byteOffset + config.end)) : null;
  const codec = description === null ? null : family === "avc" ? avcCodecStringV1(fourcc, description) : hevcCodecStringV1(fourcc, description);
  return { fourcc, family, codec, description, width: view.getUint16(entry + 32), height: view.getUint16(entry + 34) };
}

function rotationOf(view: DataView, tkhd: Box | undefined): Mp4VideoTrackV1["rotation"] {
  if (!tkhd) return 0;
  const matrix = tkhd.start + (view.getUint8(tkhd.start) === 1 ? 52 : 40);
  if (matrix + 8 > tkhd.end) return 0;
  const a = view.getInt32(matrix);
  const b = view.getInt32(matrix + 4);
  return Math.abs(b) > Math.abs(a) ? (b > 0 ? 90 : 270) : a < 0 ? 180 : 0;
}

function runs(view: DataView, box: Box | undefined, count: number, signed: boolean): number[] {
  const values: number[] = [];
  if (!box) return values;
  const entries = view.getUint32(box.start + 4);
  for (let entry = 0; entry < entries && values.length < count; entry += 1) {
    const repeat = view.getUint32(box.start + 8 + entry * 8);
    const value = signed ? view.getInt32(box.start + 12 + entry * 8) : view.getUint32(box.start + 12 + entry * 8);
    for (let index = 0; index < repeat && values.length < count; index += 1) values.push(value);
  }
  return values;
}

function sampleRanges(view: DataView, stbl: Box): { readonly offsets: number[]; readonly sizes: number[] } | null {
  const stsz = child(view, stbl, "stsz");
  const stsc = child(view, stbl, "stsc");
  const stco = child(view, stbl, "stco");
  const chunkTable = stco ?? child(view, stbl, "co64");
  if (!stsz || !stsc || !chunkTable) return null;
  const uniform = view.getUint32(stsz.start + 4);
  const count = view.getUint32(stsz.start + 8);
  if (count > SAMPLE_MAXIMUM) return null;
  const sizes = Array.from({ length: count }, (_, index) => uniform || view.getUint32(stsz.start + 12 + index * 4));
  const chunkCount = view.getUint32(chunkTable.start + 4);
  const entries = view.getUint32(stsc.start + 4);
  const offsets: number[] = [];
  for (let entry = 0; entry < entries && offsets.length < count; entry += 1) {
    const first = view.getUint32(stsc.start + 8 + entry * 12);
    const perChunk = view.getUint32(stsc.start + 12 + entry * 12);
    const next = entry + 1 < entries ? view.getUint32(stsc.start + 8 + (entry + 1) * 12) : chunkCount + 1;
    for (let chunk = first; chunk < next && chunk <= chunkCount && offsets.length < count; chunk += 1) {
      let offset = stco ? view.getUint32(chunkTable.start + 8 + (chunk - 1) * 4) : Number(view.getBigUint64(chunkTable.start + 8 + (chunk - 1) * 8));
      for (let index = 0; index < perChunk && offsets.length < count; index += 1) {
        offsets.push(offset);
        offset += sizes[offsets.length - 1]!;
      }
    }
  }
  return offsets.length === count ? { offsets, sizes } : null;
}

function editOf(view: DataView, trak: Box, movieTimescale: number): { readonly mediaStart: number; readonly seconds: number } | null {
  const elst = child(view, child(view, trak, "edts"), "elst");
  if (!elst) return null;
  const wide = view.getUint8(elst.start) === 1;
  const entries = view.getUint32(elst.start + 4);
  for (let entry = 0; entry < entries; entry += 1) {
    const at = elst.start + 8 + entry * (wide ? 20 : 12);
    const duration = wide ? Number(view.getBigUint64(at)) : view.getUint32(at);
    const mediaStart = wide ? Number(view.getBigInt64(at + 8)) : view.getInt32(at + 4);
    if (mediaStart >= 0) return { mediaStart, seconds: movieTimescale > 0 ? duration / movieTimescale : 0 };
  }
  return null;
}

const timescaleOf = (view: DataView, header: Box | undefined): number => header ? view.getUint32(header.start + (view.getUint8(header.start) === 1 ? 20 : 12)) : 0;

function videoTrack(view: DataView, trak: Box, movieTimescale: number): Mp4VideoTrackV1 | null {
  const mdia = child(view, trak, "mdia");
  const hdlr = child(view, mdia, "hdlr");
  if (!hdlr || fourccAt(view, hdlr.start + 8) !== "vide") return null;
  const timescale = timescaleOf(view, child(view, mdia, "mdhd"));
  const stbl = child(view, child(view, mdia, "minf"), "stbl");
  const stsd = child(view, stbl, "stsd");
  const entry = stsd && sampleEntry(view, stsd);
  if (!stbl || !entry || timescale <= 0) return null;
  const described = { ...entry, rotation: rotationOf(view, child(view, trak, "tkhd")) };
  const ranges = sampleRanges(view, stbl);
  if (!ranges || ranges.sizes.length === 0) return { ...described, durationMs: 0, samples: [], shownInTimeOrder: [] };
  const count = ranges.sizes.length;
  const deltas = runs(view, child(view, stbl, "stts"), count, false);
  const offsets = runs(view, child(view, stbl, "ctts"), count, true);
  const stss = child(view, stbl, "stss");
  const syncs = stss ? new Set(Array.from({ length: view.getUint32(stss.start + 4) }, (_, index) => view.getUint32(stss.start + 8 + index * 4))) : null;
  let decode = 0;
  const ticks = ranges.sizes.map((_, index) => {
    const presentation = decode + (offsets[index] ?? 0);
    decode += deltas[index] ?? 0;
    return presentation;
  });
  const edit = editOf(view, trak, movieTimescale);
  const start = edit?.mediaStart ?? ticks.reduce((least, value) => Math.min(least, value), Number.POSITIVE_INFINITY);
  const endMs = edit && edit.seconds > 0 ? edit.seconds * 1000 : Number.POSITIVE_INFINITY;
  const samples = ticks.map((tick, index): Mp4VideoSampleV1 => {
    const timeMs = ((tick - start) / timescale) * 1000;
    return { offset: ranges.offsets[index]!, size: ranges.sizes[index]!, timeMs, sync: syncs ? syncs.has(index + 1) : true, shown: timeMs >= 0 && timeMs < endMs - 0.5 };
  });
  const shownInTimeOrder = samples.flatMap((sample, index) => (sample.shown ? [index] : [])).sort((left, right) => samples[left]!.timeMs - samples[right]!.timeMs);
  const lastTicks = Math.min(endMs, ((decode - start) / timescale) * 1000);
  return { ...described, durationMs: Math.max(0, lastTicks), samples, shownInTimeOrder };
}

/** 🔍️ The first video track of an ISO-BMFF / QuickTime file, ignoring audio, metadata and unknown boxes; `null` when the
 * file is not such a container or carries no video track. */
export async function probeMp4VideoV1(blob: Blob, signal: AbortSignal): Promise<Mp4VideoTrackV1 | null> {
  const bytes = await movieBytes(blob, signal);
  if (!bytes) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const movie = boxes(view, 0, bytes.byteLength);
  const movieTimescale = timescaleOf(view, movie.find((box) => box.type === "mvhd"));
  try {
    for (const trak of movie.filter((box) => box.type === "trak")) {
      const track = videoTrack(view, trak, movieTimescale);
      if (track) return track;
    }
  } catch (error) {
    if (!(error instanceof RangeError)) throw error;
  }
  return null;
}
