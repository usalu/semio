/** 🎞️ Bounded RIFF/MJPEG video recognition and ordered frame delivery. */
import { planFramesV1 } from "../🎞️frame-plan/🟦️.ts";
import type { EffectDispatchOne } from "../../🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import type { MediaFramesRunV1, RequestMediaFramesArgs } from "../frame-request.ts";

export type AviFrame = { readonly index: number; readonly offset: number; readonly size: number };
export type AviMjpegTrack = { readonly source: Blob; readonly width: number; readonly height: number; readonly scale: number; readonly rate: number; readonly frames: readonly AviFrame[] };
type Chunk = { readonly id: string; readonly start: number; readonly end: number };
type Capture = (frame: Blob, maximum: number) => Promise<{ readonly dataUrl: string; readonly width: number; readonly height: number }>;

/** 📦️ Reads only a bounded range of one Blob under cancellation. */
async function read(source: Blob, start: number, size: number, signal: AbortSignal): Promise<Uint8Array> {
  signal.throwIfAborted();
  if (start < 0 || size < 0 || start + size > source.size) throw Error("avi.chunk-bounds");
  const bytes = new Uint8Array(await source.slice(start, start + size).arrayBuffer());
  signal.throwIfAborted();
  if (bytes.length !== size) throw Error("avi.chunk-truncated");
  return bytes;
}
const fourcc = (bytes: Uint8Array, offset = 0) => String.fromCharCode(...bytes.subarray(offset, offset + 4));
const number = (bytes: Uint8Array, offset: number) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(offset, true);

/** 🧭️ Walks one RIFF list without reading any frame payload into the index. */
async function chunks(source: Blob, start: number, end: number, signal: AbortSignal): Promise<Chunk[]> {
  const found: Chunk[] = [];
  for (let cursor = start; cursor < end;) {
    if (cursor + 8 > end || found.length >= 100_000) throw Error("avi.chunk-count-or-header");
    const header = await read(source, cursor, 8, signal), size = number(header, 4), first = cursor + 8, last = first + size;
    if (last > end || last < first || last + (size & 1) > end) throw Error("avi.chunk-bounds");
    found.push({ id: fourcc(header), start: first, end: last });
    cursor = last + (size & 1);
    if (found.length % 128 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
  }
  return found;
}
async function listKind(source: Blob, chunk: Chunk, signal: AbortSignal): Promise<string> {
  return chunk.end - chunk.start < 4 ? "" : fourcc(await read(source, chunk.start, 4, signal));
}

/** 🎞️ Recognizes one AVI 1.0 MJPEG video stream and records its ordered frame ranges. */
export async function probeAviMjpeg(source: Blob, signal: AbortSignal): Promise<AviMjpegTrack | null> {
  try {
    const header = await read(source, 0, 12, signal);
    if (fourcc(header) !== "RIFF" || fourcc(header, 8) !== "AVI " || number(header, 4) + 8 !== source.size) return null;
    const top = await chunks(source, 12, source.size, signal);
    let hdrl: Chunk | undefined, movi: Chunk | undefined;
    for (const chunk of top) if (chunk.id === "LIST") {
      const kind = await listKind(source, chunk, signal);
      if (kind === "hdrl") hdrl = chunk;
      if (kind === "movi") movi = chunk;
    }
    if (!hdrl || !movi) return null;
    let stream = 0, video: { index: number; width: number; height: number; scale: number; rate: number } | undefined;
    for (const chunk of await chunks(source, hdrl.start + 4, hdrl.end, signal)) {
      if (chunk.id !== "LIST" || await listKind(source, chunk, signal) !== "strl") continue;
      const fields = await chunks(source, chunk.start + 4, chunk.end, signal);
      const header = fields.find(field => field.id === "strh"), format = fields.find(field => field.id === "strf");
      if (header && format && header.end - header.start >= 36 && format.end - format.start >= 20) {
        const h = await read(source, header.start, 36, signal), f = await read(source, format.start, 20, signal);
        if (fourcc(h) === "vids" && fourcc(h, 4).toUpperCase() === "MJPG" && fourcc(f, 16).toUpperCase() === "MJPG") {
          if (video || stream > 99) return null;
          const dimensions = new DataView(f.buffer, f.byteOffset, f.byteLength);
          const width = dimensions.getInt32(4, true), height = Math.abs(dimensions.getInt32(8, true));
          const scale = number(h, 20), rate = number(h, 24);
          if (width <= 0 || !height || !scale || !rate) return null;
          video = { index: stream, width, height, scale, rate };
        }
      }
      stream++;
    }
    if (!video) return null;
    const prefix = String(video.index).padStart(2, "0"), frames: AviFrame[] = [];
    const collect = async (start: number, end: number, depth: number): Promise<void> => {
      if (depth > 16) throw Error("avi.list-depth");
      for (const chunk of await chunks(source, start, end, signal)) {
        if (chunk.id === prefix + "dc" || chunk.id === prefix + "db") {
          if (frames.length >= 100_000 || chunk.end === chunk.start) throw Error("avi.frame-limit");
          frames.push({ index: frames.length, offset: chunk.start, size: chunk.end - chunk.start });
        } else if (chunk.id === "LIST" && await listKind(source, chunk, signal) === "rec ") await collect(chunk.start + 4, chunk.end, depth + 1);
      }
    };
    await collect(movi.start + 4, movi.end, 0);
    return frames.length ? { source, ...video, frames } : null;
  } catch (error) {
    if (signal.aborted) throw error;
    return null;
  }
}

/** 🔢️ Selects actual frame indices under the requested stride and cap. */
export function selectAviFrames(track: AviMjpegTrack, stride: number, maximum: number): readonly AviFrame[] {
  return planFramesV1(track.frames.length, stride, Math.max(0, Math.floor(maximum))).indexes.map(index => track.frames[index]!);
}

async function capture(frame: Blob, maximum: number): Promise<{ dataUrl: string; width: number; height: number }> {
  const bitmap = await createImageBitmap(frame);
  try {
    const scale = maximum > 0 ? Math.min(1, maximum / Math.max(bitmap.width, bitmap.height, 1)) : 1;
    const width = Math.max(1, Math.round(bitmap.width * scale)), height = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = document.createElement("canvas"); canvas.width = width; canvas.height = height;
    const context = canvas.getContext("2d"); if (!context) throw Error("avi.canvas-unavailable");
    context.drawImage(bitmap, 0, 0, width, height);
    const dataUrl = canvas.toDataURL("image/jpeg", 0.9);
    if (!dataUrl.startsWith("data:image/jpeg;base64,")) throw Error("avi.jpeg-encode-unavailable");
    return { dataUrl, width, height };
  } finally { bitmap.close(); }
}

/** 📤️ Sends one decoded JPEG at a time through the existing video transaction. */
export async function runAviMjpegFrames(track: AviMjpegTrack, effect: RequestMediaFramesArgs, name: string, dispatch: EffectDispatchOne, run: MediaFramesRunV1, decode: Capture = capture): Promise<void> {
  const selected = selectAviFrames(track, effect.sampleStride, effect.maxFrames);
  const plan = planFramesV1(track.frames.length, effect.sampleStride, Math.max(0, Math.floor(effect.maxFrames)));
  if (plan.spread) run.notify?.({ code: "frames-spread", file: name, kept: selected.length, eligible: plan.eligible, seconds: Math.round(track.frames.length * track.scale / track.rate) });
  for (const [index, frame] of selected.entries()) {
    run.signal.throwIfAborted();
    const image = await decode(track.source.slice(frame.offset, frame.offset + frame.size, "image/jpeg"), effect.maxLongEdgePx);
    run.signal.throwIfAborted();
    await dispatch(effect.frameAction, { payload: image.dataUrl, name, frameIndex: frame.index, timestampMs: frame.index * track.scale * 1000 / track.rate, index, total: selected.length, width: image.width, height: image.height, ...effect.args });
    run.frame(index + 1, selected.length);
  }
  run.signal.throwIfAborted();
  await dispatch(effect.doneAction, { name, durationMs: track.frames.length * track.scale * 1000 / track.rate, frameCount: track.frames.length, sampledCount: selected.length, width: track.width, height: track.height, codec: "mjpeg", ...effect.args });
}
