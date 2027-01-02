/** 🧩️ Turns files dropped onto a drawing surface into placement steps: everything that fits one paste becomes one undo step laid out side by side, the rest is imported file by file. */
import { mediaContentTypeV1, MEDIA_SNIFF_BYTES_V1 } from "../../../🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts";

export const DROPPED_MARKUP_BYTES_V1 = 1_048_576;
export const DROPPED_GAP_V1 = 16;
const SVG_MEDIA_TYPE = "image/svg+xml";
const WRAPPABLE_MEDIA_TYPE = "image/png";
const UTF8_BOM_BYTES = 3;

export type DroppedPointV1 = Readonly<{ x: number; y: number }>;
export type DroppedSizeV1 = Readonly<{ width: number; height: number }>;

export type DroppedPlacementStepV1 =
  | Readonly<{ kind: "paste"; texts: readonly string[]; position?: readonly [number, number, number]; anchor?: "middle" | "topRight" }>
  | Readonly<{ kind: "import"; file: File; args?: DroppedPointV1 }>;

const escaped = (value: string): string => value.replace(/[&<>"']/g, (character) => `&#${character.charCodeAt(0)};`);
const byteLength = (value: string): number => new TextEncoder().encode(value).length;

async function wrappedRaster(file: File, size: DroppedSizeV1): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = "";
  for (let at = 0; at < bytes.length; at += 0x8000) binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size.width}" height="${size.height}"><image id="${escaped(file.name)}" width="${size.width}" height="${size.height}" href="data:${file.type};base64,${btoa(binary)}"/></svg>`;
}

/** 📏️ The pixel size of an image file; zero for a file the browser cannot decode. */
export async function droppedSizeV1(file: File): Promise<DroppedSizeV1> {
  const head = new Uint8Array(await file.slice(0, MEDIA_SNIFF_BYTES_V1).arrayBuffer());
  const type = mediaContentTypeV1(head);
  const binary = type !== undefined && ["image/png", "image/jpeg", "image/gif", "image/webp"].includes(type) || head[0] === 0x42 && head[1] === 0x4d || head[0] === 0x49 && head[1] === 0x49 && head[2] === 42 && head[3] === 0 || head[0] === 0x4d && head[1] === 0x4d && head[2] === 0 && head[3] === 42;
  const image = binary ? await createImageBitmap(file).catch(() => undefined) : undefined;
  const size = { width: image?.width ?? 0, height: image?.height ?? 0 };
  image?.close();
  return size;
}

/** 🗺️ A lone raster keeps its own import; several files share one paste when their markup fits; whatever does not fit, an SVG file above `textBound` included, is placed beside it, one step each. */
export async function planDroppedFilesV1(files: readonly File[], point: DroppedPointV1 | undefined, measure: (file: File) => Promise<DroppedSizeV1>, markup = true, textBound = Number.POSITIVE_INFINITY): Promise<readonly DroppedPlacementStepV1[]> {
  const shared: string[] = [];
  const single: File[] = [];
  let bytes = 0;
  for (const file of files) {
    const svg = markup && (file.type === SVG_MEDIA_TYPE || (file.type === "" && file.name.toLowerCase().endsWith(".svg")));
    const availableText = textBound - bytes;
    const availableRasterMarkup = Math.min(availableText, DROPPED_MARKUP_BYTES_V1 - bytes);
    let text: string | undefined;
    if (svg && file.size <= availableText + UTF8_BOM_BYTES) text = await file.text();
    else if (markup && files.length > 1 && file.type === WRAPPABLE_MEDIA_TYPE && 4 * Math.ceil(file.size / 3) <= availableRasterMarkup) {
      text = await wrappedRaster(file, await measure(file));
    }
    const size = text === undefined ? 0 : byteLength(text);
    if (text !== undefined && size <= (svg ? availableText : availableRasterMarkup)) {
      shared.push(text);
      bytes += size;
    } else single.push(file);
  }
  const steps: DroppedPlacementStepV1[] = [];
  if (shared.length > 0)
    steps.push({ kind: "paste", texts: shared, ...(point === undefined ? {} : single.length > 0 ? { position: [point.x - DROPPED_GAP_V1, point.y, 0] as const, anchor: "topRight" as const } : { position: [point.x, point.y, 0] as const, anchor: "middle" as const }) });
  if (single.length === 1 && shared.length === 0) {
    return [{ kind: "import", file: single[0]!, ...(point === undefined ? {} : { args: point }) }];
  }
  let left: number | undefined;
  for (const file of single) {
    if (point === undefined) {
      steps.push({ kind: "import", file });
      continue;
    }
    const size = await measure(file);
    left ??= shared.length > 0 ? point.x : point.x - size.width / 2;
    steps.push({ kind: "import", file, args: { x: left + size.width / 2, y: shared.length > 0 ? point.y + size.height / 2 : point.y } });
    left += size.width + DROPPED_GAP_V1;
  }
  return steps;
}
