/** 🎞️ Animation of the composed planar playground with one stable frame for the whole interval. */
import { frameSchedule, writePngSequenceZip } from "@teaching/staffage";
import type { JobControl, Text } from "@teaching/staffage";
import { browserRasteriser, browserRecorder, recorderMimes, type Rasteriser, type Recorder } from "../../../📤️downloads/🖼️raster/🟦️.ts";
import { BROWSER_MP4_LIMIT, browserMp4Fits, canEncodeBrowserMp4, encodeBrowserMp4 } from "../../../📤️downloads/🎞️mp4/🟦️.ts";
import { exportComposition, type CompositionExport } from "../🟦️.ts";

/** 🎬️ Animated planar output formats. */
export type PlanarAnimationFormat = "mp4" | "webm" | "png-sequence";
/** 🎛️ Frame rate, paper resolution, timeline interval and optional host ports. */
export type PlanarAnimationOptions = { readonly fps: number; readonly pixelsPerMm: number; readonly startS?: number; readonly endS?: number; readonly control?: JobControl; readonly rasterise?: Rasteriser; readonly record?: Recorder };
/** 📦️ The finished media and its measured frame dimensions. */
export type PlanarAnimationResult = { readonly blob: Blob; readonly frames: number; readonly fps: number; readonly widthPx: number; readonly heightPx: number };
/** 📐️ A composition's size and ground line in paper millimetres. */
export type CompositionFrame = { readonly widthMm: number; readonly heightMm: number; readonly groundMm: number };

/** 📏️ Reads the page bounds and common ground line of a playground SVG. */
export function compositionFrame(svg: string): CompositionFrame {
  const root = /<svg\b[^>]*\bwidth="([\d.]+)mm"[^>]*\bheight="([\d.]+)mm"/u.exec(svg);
  const ground = /<line\b[^>]*\bid="ground"[^>]*\by1="([\d.]+)"/u.exec(svg);
  if (root === null || ground === null) throw new Error("Invalid composed playground SVG");
  return { widthMm: Number(root[1]), heightMm: Number(root[2]), groundMm: Number(ground[1]) };
}

/** 🖼️ Reframes a composition while keeping its ground line and all placements fixed in model space. */
export function fixedComposition(svg: string, bounds: CompositionFrame): string {
  const frame = compositionFrame(svg);
  const match = /<svg\b[^>]*>/u.exec(svg);
  if (match === null) throw new Error("Invalid composed playground SVG");
  const root = match[0].replace(/\bwidth="[^"]*"/u, `width="${bounds.widthMm}mm"`).replace(/\bheight="[^"]*"/u, `height="${bounds.heightMm}mm"`).replace(/\bviewBox="[^"]*"/u, `viewBox="0 0 ${bounds.widthMm} ${bounds.heightMm}"`);
  const close = svg.lastIndexOf("</svg>");
  let body = svg.slice(match.index + match[0].length, close);
  const background = /<rect id="background"[^>]*\/>/u.exec(body);
  body = body.replace(/<rect id="background"[^>]*\/>/u, "");
  const backdrop = background === null ? "" : background[0].replace(/\bwidth="[^"]*"/u, `width="${bounds.widthMm}"`).replace(/\bheight="[^"]*"/u, `height="${bounds.heightMm}"`);
  return `${svg.slice(0, match.index)}${root}${backdrop}<g transform="translate(0 ${bounds.groundMm - frame.groundMm})">${body}</g></svg>`;
}

const framing: Text = { en: "Measuring animation frames", de: "Animationsbilder werden vermessen" };
const rendering: Text = { en: "Rendering animation frames", de: "Animationsbilder werden gerendert" };
const recording: Text = { en: "Recording animation", de: "Animation wird aufgenommen" };

/** 🎥️ Samples the actual timeline, fixes the frame over all samples, then writes a video or a PNG sequence. */
export async function exportPlanarAnimation(job: CompositionExport, format: PlanarAnimationFormat, options: PlanarAnimationOptions): Promise<PlanarAnimationResult> {
  const start = options.startS ?? job.timeS, end = options.endS ?? job.timelineS;
  if (!Number.isFinite(start) || !Number.isFinite(end) || start < 0 || end > job.timelineS || end <= start) throw new RangeError("Animation interval must be within the timeline and have positive duration");
  if (!(options.pixelsPerMm > 0) || !Number.isFinite(options.pixelsPerMm)) throw new RangeError("Resolution must be positive");
  const schedule = frameSchedule({ durationS: end - start, loop: true }, options.fps);
  const control = options.control;
  const mimes = format === "png-sequence" ? [] : recorderMimes(format);
  const firstPartyMp4 = format === "mp4" && options.record === undefined && mimes.length === 0;
  if (firstPartyMp4 && !canEncodeBrowserMp4()) throw new Error(job.language === "de" ? "Dieser Browser kann keine MP4 erzeugen." : "This browser cannot encode MP4.");
  if (format === "webm" && options.record === undefined && mimes.length === 0) throw new Error(`This browser cannot record ${format.toUpperCase()}`);
  const svgs: string[] = [];
  let widthMm = 0, above = 0, below = 0;
  for (const [index, time] of schedule.times.entries()) {
    control?.signal?.throwIfAborted();
    const svg = await exportComposition({ ...job, timeS: start + time }, { signal: control?.signal });
    const frame = compositionFrame(svg);
    widthMm = Math.max(widthMm, frame.widthMm); above = Math.max(above, frame.groundMm); below = Math.max(below, frame.heightMm - frame.groundMm);
    svgs.push(svg);
    control?.progress?.(index + 1, schedule.count * 2 + (format === "png-sequence" ? 0 : schedule.count), framing);
  }
  const bounds = { widthMm, heightMm: above + below, groundMm: above };
  const maxSide = format === "png-sequence" ? 8192 : 1920;
  const factor = Math.min(options.pixelsPerMm, maxSide / Math.max(bounds.widthMm, bounds.heightMm));
  const even = (value: number): number => { const pixels = Math.max(2, Math.ceil(value * factor)); return format === "png-sequence" ? pixels : pixels + pixels % 2; };
  const size = { widthPx: even(bounds.widthMm), heightPx: even(bounds.heightMm) };
  if (firstPartyMp4 && !browserMp4Fits(size, schedule.count)) throw new Error(BROWSER_MP4_LIMIT[job.language]);
  const pngs: Uint8Array[] = [];
  const raster = options.rasterise ?? browserRasteriser;
  const total = schedule.count * 2 + (format === "png-sequence" ? 0 : schedule.count);
  for (const [index, svg] of svgs.entries()) {
    control?.signal?.throwIfAborted();
    pngs.push(await raster(fixedComposition(svg, bounds), size.widthPx, size.heightPx, control?.signal));
    control?.progress?.(schedule.count + index + 1, total, rendering);
  }
  control?.signal?.throwIfAborted();
  let bytes: Uint8Array, mime: string;
  if (format === "png-sequence") {
    bytes = await writePngSequenceZip({ ...schedule, times: schedule.times.map((time) => start + time) }, { asset: "playground", clip: "timeline", view: job.view, viewpoint: job.viewpoint, scaleDenominator: job.scale, widthPx: size.widthPx, heightPx: size.heightPx, transparent: job.background === "transparent" }, (async function* () { yield* pngs; })(), { signal: control?.signal });
    mime = "application/zip";
  } else {
    const frames = (async function* () { for (const [index, png] of pngs.entries()) { control?.signal?.throwIfAborted(); yield png; control?.progress?.(2 * schedule.count + index + 1, total, recording); } })();
    if (firstPartyMp4) {
      const result = await encodeBrowserMp4(frames, size, { viewpoint: job.viewpoint, fps: schedule.fps, frameCount: schedule.count, control: { signal: control?.signal } });
      bytes = result.bytes; mime = result.mime;
    } else {
      const result = await (options.record ?? browserRecorder)(frames, size, schedule.fps, mimes[0] ?? `video/${format}`, control?.signal);
      bytes = result.bytes; mime = result.mime;
    }
  }
  control?.signal?.throwIfAborted();
  return { blob: new Blob([bytes as BlobPart], { type: mime }), frames: schedule.count, fps: schedule.fps, ...size };
}
