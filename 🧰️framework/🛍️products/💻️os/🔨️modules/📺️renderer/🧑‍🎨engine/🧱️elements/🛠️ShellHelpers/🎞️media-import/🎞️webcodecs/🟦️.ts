/** ⚡️ WebCodecs tier: decodes the planned samples of a probed track, one decoder for the file, group of pictures by group of
 * pictures, and hands every wanted picture over as soon as it is decoded.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | media-import}.
 * @see https://www.w3.org/TR/webcodecs/
 */

import { type Mp4VideoTrackV1 } from "../🎞️bmff/🟦️.ts";

/** 🖼️ One encoded still: a JPEG data URL and its pixel size. */
export type MediaStillV1 = { readonly dataUrl: string; readonly width: number; readonly height: number };

type DecodedFrame = { readonly timestamp: number; readonly codedWidth: number; readonly codedHeight: number; readonly displayWidth?: number; readonly displayHeight?: number; close: () => void };
type DecoderConfig = { readonly codec: string; readonly codedWidth: number; readonly codedHeight: number; readonly description: Uint8Array };
type Decoder = {
  configure: (config: DecoderConfig) => void;
  decode: (chunk: unknown) => void;
  flush: () => Promise<void>;
  close: () => void;
  readonly state?: "unconfigured" | "configured" | "closed";
  readonly decodeQueueSize?: number;
};
type DecoderScope = {
  VideoDecoder?: (new (init: { output: (frame: DecodedFrame) => void; error: (error: unknown) => void }) => Decoder) & { isConfigSupported?: (config: DecoderConfig) => Promise<{ readonly supported?: boolean }> };
  EncodedVideoChunk?: new (init: { type: "key" | "delta"; timestamp: number; data: Uint8Array }) => unknown;
};

const scope = (): DecoderScope => window as unknown as DecoderScope;
const configOf = (track: Mp4VideoTrackV1): DecoderConfig => ({ codec: track.codec!, codedWidth: track.width, codedHeight: track.height, description: track.description! });

/** 🖼️ Draws `source` (`width`×`height` as stored) turned by `rotation` and bounded by `maxLongEdgePx` (`0` = full size). */
export function encodeStillV1(source: CanvasImageSource, width: number, height: number, rotation: number, maxLongEdgePx: number): MediaStillV1 {
  const scale = maxLongEdgePx > 0 ? Math.min(1, maxLongEdgePx / Math.max(width, height, 1)) : 1;
  const drawnWidth = Math.max(1, Math.round(width * scale));
  const drawnHeight = Math.max(1, Math.round(height * scale));
  const turned = rotation === 90 || rotation === 270;
  const canvas = document.createElement("canvas");
  canvas.width = turned ? drawnHeight : drawnWidth;
  canvas.height = turned ? drawnWidth : drawnHeight;
  const context = canvas.getContext("2d");
  if (rotation === 0) context?.drawImage(source, 0, 0, drawnWidth, drawnHeight);
  else if (context) {
    context.translate(canvas.width / 2, canvas.height / 2);
    context.rotate((rotation * Math.PI) / 180);
    context.drawImage(source, -drawnWidth / 2, -drawnHeight / 2, drawnWidth, drawnHeight);
  }
  return { dataUrl: canvas.toDataURL("image/jpeg", 0.9), width: canvas.width, height: canvas.height };
}

/** 🚦️ Whether this browser can decode the track through `VideoDecoder`, asked before anything is submitted. */
export async function webCodecsSupportsV1(track: Mp4VideoTrackV1): Promise<boolean> {
  const { VideoDecoder, EncodedVideoChunk } = scope();
  if (!VideoDecoder || !EncodedVideoChunk || track.codec === null || track.description === null) return false;
  if (!VideoDecoder.isConfigSupported) return true;
  try {
    return (await VideoDecoder.isConfigSupported(configOf(track))).supported === true;
  } catch {
    return false;
  }
}

/** 🗂️ The decode runs covering `targets`: each starts at the last sync sample at or before its targets in both decode and
 * presentation order and ends at the last target in decode order. */
export function decodeRunsV1(track: Pick<Mp4VideoTrackV1, "samples">, targets: readonly number[]): { readonly start: number; readonly end: number; readonly targets: readonly number[] }[] {
  const runs: { start: number; end: number; targets: number[] }[] = [];
  for (const target of targets) {
    let start = target;
    while (start > 0 && !(track.samples[start]!.sync && track.samples[start]!.timeMs <= track.samples[target]!.timeMs)) start -= 1;
    const current = runs[runs.length - 1];
    if (current && current.start === start) {
      current.end = Math.max(current.end, target);
      current.targets.push(target);
    } else runs.push({ start, end: target, targets: [target] });
  }
  return runs;
}

/** 🎞️ Decodes `targets` (sample indexes in presentation order) and awaits `emit` for each picture, in that order, as soon as
 * it exists. The decoder is closed on every outcome. */
export async function decodeMp4FramesV1(track: Mp4VideoTrackV1, blob: Blob, targets: readonly number[], maxLongEdgePx: number, signal: AbortSignal, emit: (still: MediaStillV1, sample: number) => Promise<void>): Promise<void> {
  const { VideoDecoder, EncodedVideoChunk } = scope();
  const key = (sample: number) => Math.round(track.samples[sample]!.timeMs * 1000);
  const wanted = new Map<number, number>();
  const ready: { readonly still: MediaStillV1; readonly sample: number }[] = [];
  let failure: { readonly error: unknown } | null = null;
  let fail: (error: unknown) => void = () => {};
  const failed = new Promise<never>((_, reject) => {
    fail = (error) => {
      failure ??= { error };
      reject(error);
    };
  });
  failed.catch(() => {});
  const decoder = new VideoDecoder!({
    output: (frame) => {
      try {
        const sample = wanted.get(frame.timestamp);
        if (sample !== undefined) ready.push({ sample, still: encodeStillV1(frame as unknown as CanvasImageSource, frame.displayWidth ?? frame.codedWidth, frame.displayHeight ?? frame.codedHeight, track.rotation, maxLongEdgePx) });
      } catch (error) {
        fail(error);
      } finally {
        frame.close();
      }
    },
    error: (error) => fail(error),
  });
  const drain = async () => {
    while (ready.length > 0) {
      signal.throwIfAborted();
      const next = ready.shift()!;
      await emit(next.still, next.sample);
    }
    if (failure) throw failure.error;
  };
  try {
    decoder.configure(configOf(track));
    for (const run of decodeRunsV1(track, targets)) {
      wanted.clear();
      for (const target of run.targets) wanted.set(key(target), target);
      for (let index = run.start; index <= run.end; index += 1) {
        signal.throwIfAborted();
        const sample = track.samples[index]!;
        const data = new Uint8Array(await blob.slice(sample.offset, sample.offset + sample.size).arrayBuffer());
        decoder.decode(new EncodedVideoChunk!({ type: sample.sync ? "key" : "delta", timestamp: key(index), data }));
        while ((decoder.decodeQueueSize ?? 0) > 8 && !failure) await new Promise((resolve) => setTimeout(resolve, 1));
        await drain();
      }
      await Promise.race([decoder.flush(), failed]);
      await drain();
    }
  } finally {
    if (decoder.state !== "closed") decoder.close();
  }
}
