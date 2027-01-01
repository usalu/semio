import type { AppDefinition } from "@semio-tech/framework";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const THUMBNAIL_POLICY_V1 = schema.definitions.Policy.const;
export type PictureSizeV1 = Readonly<{ width: number; height: number }>;
export type PicturePainterV1 = (picture: Readonly<{ type: "image/png" | "image/svg+xml"; bytes: Uint8Array }>, size: PictureSizeV1, signal: AbortSignal) => Promise<Uint8Array | null>;

/** 🔌️ The output port through which an app hands out a flat picture of its document, if it declares one. */
export type PictureOutputV1 = Readonly<{port: string; mediaType: "image/png" | "image/svg+xml"}>;
export function pictureOutputV1(app: AppDefinition): PictureOutputV1 | null {
  const picture = app.io?.ports.find(port => port.direction === "out" && port.mediaType.class === "twoD" &&
    (port.mediaType.form === "raster" || port.mediaType.form === "vector"));
  return picture === undefined ? null : { port: picture.id, mediaType: picture.mediaType.form === "raster" ? "image/png" : "image/svg+xml" };
}

const PNG = [137, 80, 78, 71, 13, 10, 26, 10];
const IHDR = 0x49484452;
const attribute = (tag: string, name: string): string | undefined => new RegExp(`\\s${name}\\s*=\\s*(["'])(.*?)\\1`, "u").exec(tag)?.[2];

function pngSize(source: Uint8Array): PictureSizeV1 | null {
  if (source.byteLength < 33) return null;
  const header = new DataView(source.buffer, source.byteOffset, source.byteLength);
  if (header.getUint32(8) !== 13 || header.getUint32(12) !== IHDR) return null;
  const width = header.getUint32(16), height = header.getUint32(20);
  return width > 0 && height > 0 && width <= THUMBNAIL_POLICY_V1.maximumRasterPixels / height ? { width, height } : null;
}

function sizedSvg(text: string, edge: number): Readonly<{ bytes: Uint8Array; size: PictureSizeV1 }> | null {
  const tag = /<svg\b(?:"[^"]*"|'[^']*'|[^>"'])*>/u.exec(text)?.[0];
  if (tag === undefined) return null;
  const box = attribute(tag, "viewBox")?.trim().split(/[\s,]+/u).map(Number);
  if (box && (box.length !== 4 || !box.every(Number.isFinite))) return null;
  const [width, height] = box ? [box[2]!, box[3]!] : [Number.parseFloat(attribute(tag, "width") ?? ""), Number.parseFloat(attribute(tag, "height") ?? "")];
  if (!(Number.isFinite(width) && width > 0 && Number.isFinite(height) && height > 0)) return null;
  const size = fittedV1({ width, height }, edge);
  const rest = tag.replace(/\s(?:width|height)\s*=\s*(["']).*?\1/gu, "").slice(4);
  return { size, bytes: new TextEncoder().encode(text.replace(tag, `<svg width="${size.width}" height="${size.height}"${box ? "" : ` viewBox="0 0 ${width} ${height}"`}${rest}`)) };
}

/** 📐️ The largest size of the same proportion whose longer side is `edge`. */
export function fittedV1({ width, height }: PictureSizeV1, edge: number): PictureSizeV1 {
  const longest = Math.max(width, height);
  return { width: Math.max(1, Math.round(width / longest * edge)), height: Math.max(1, Math.round(height / longest * edge)) };
}

/** 🖼️ A PNG of bounded size and bytes from an exported PNG or SVG picture; `null` when the export is neither, too large, or stays too large. */
export async function thumbnailV1(source: Uint8Array, paint: PicturePainterV1, signal: AbortSignal): Promise<Uint8Array | null> {
  if (source.byteLength > THUMBNAIL_POLICY_V1.maximumSourceBytes) return null;
  const raster = PNG.every((byte, index) => source[index] === byte);
  const rasterSize = raster ? pngSize(source) : null;
  if (raster && rasterSize === null) return null;
  const text = raster ? "" : new TextDecoder().decode(source);
  if (!raster && !/^\s*<(?:svg\b|\?xml|!DOCTYPE svg|!--)/u.test(text)) return null;
  for (const edge of [THUMBNAIL_POLICY_V1.edge, THUMBNAIL_POLICY_V1.smallEdge]) {
    const picture = rasterSize ? { bytes: source, size: fittedV1(rasterSize, edge) } : sizedSvg(text, edge);
    if (picture === null) return null;
    signal.throwIfAborted();
    const painted = await paint({ type: raster ? "image/png" : "image/svg+xml", bytes: picture.bytes }, picture.size, signal);
    if (painted === null) return null;
    if (painted.byteLength <= THUMBNAIL_POLICY_V1.maximumBytes) return painted;
  }
  return null;
}

/** 🚦️ Discards a picture when its caller stops owning the request before or during export. */
export async function guardedPictureV1(current: () => boolean, picture: () => Promise<Uint8Array | null>, signal: AbortSignal): Promise<Uint8Array | null> {
  if (signal.aborted || !current()) return null;
  const result = await picture();
  return signal.aborted || !current() ? null : result;
}

export type ThumbnailPortsV1 = Readonly<{
  picture(id: string, signal: AbortSignal, revision: number): Promise<Uint8Array | "later" | null>;
  paint: PicturePainterV1;
  keep(id: string, thumbnail: Uint8Array): Promise<boolean | void>;
  schedule(run: () => void): () => void;
  report(error: unknown): void;
}>;

/** 🗓️ Takes one thumbnail at a time, after saves have settled, once per saved revision. */
export function createThumbnailKeeperV1(ports: ThumbnailPortsV1): Readonly<{ saved(id: string, revision: number): void; cancel(): void }> {
  type Job = Readonly<{ id: string; revision: number; attempt: number }>;
  const taken = new Map<string, number>();
  let pending: Job | null = null, running: Readonly<{ id: string; revision: number; controller: AbortController }> | null = null, unschedule: (() => void) | undefined;
  const arm = (): void => {
    unschedule?.();
    unschedule = pending === null || running !== null ? undefined : ports.schedule(() => void run());
  };
  const run = async (): Promise<void> => {
    const job = pending;
    if (job === null || running !== null) return;
    pending = null;
    const controller = new AbortController();
    running = { id: job.id, revision: job.revision, controller };
    try {
      const source = await ports.picture(job.id, controller.signal, job.revision);
      if (controller.signal.aborted) return;
      if (source === "later") {
        pending ??= job;
        return;
      }
      const thumbnail = source === null ? null : await thumbnailV1(source, ports.paint, controller.signal);
      if (controller.signal.aborted) return;
      if (thumbnail !== null && await ports.keep(job.id, thumbnail) !== false) taken.set(job.id, job.revision);
    } catch (error) {
      if (controller.signal.aborted) return;
      if (job.attempt < THUMBNAIL_POLICY_V1.attempts) pending ??= { ...job, attempt: job.attempt + 1 };
      else ports.report(error);
    } finally {
      running = null;
      arm();
    }
  };
  return Object.freeze({
    saved(id: string, revision: number): void {
      if ((taken.get(id) ?? -1) >= revision || (pending?.id === id && pending.revision >= revision) ||
        (running?.id === id && running.revision >= revision && !running.controller.signal.aborted)) return;
      if (running !== null && (running.id !== id || running.revision !== revision)) running.controller.abort();
      pending = { id, revision, attempt: 1 };
      arm();
    },
    cancel(): void {
      pending = null;
      running?.controller.abort();
      arm();
    },
  });
}
