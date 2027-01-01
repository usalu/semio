/** 📷️ Pictures a person imports: the program receives a preview small enough for one stored operation, and the original is
 * kept beside the document under its address. A command takes pictures this way by declaring the hidden
 * `pictureOriginalBytes` argument, whose maximum is the largest original it takes.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import type { AppDefinition } from "@semio-tech/framework";
import { MEDIA_SNIFF_BYTES_V1, mediaContentTypeV1, PICTURE_ORIGINAL_BYTES_ARG, PICTURE_MEDIA_TYPES_V1 } from "../🖼️media-clipboard/🧭️route/🟦️.ts";
import type { DocumentOriginalKeeper } from "../🗄️document-originals/🟦️.ts";
import { drawPictureOrientationV1, prepareWebpDecodeV1, readWebpOrientationV1 } from "./🧭️webp-orientation/🟦️.ts";

export { PICTURE_ORIGINAL_BYTES_ARG };

/** 📏️ The longest side and the longest data URL of one preview. */
export type PicturePreviewBoundsV1 = Readonly<{ side: number; characters: number }>;
/** 🖼️ The working preview: what a canvas shows and what a document holds that has no other copy of the picture. */
export const PICTURE_PREVIEW: PicturePreviewBoundsV1 = { side: 1024, characters: 128 * 1024 };
/** 🤏️ The preview a document saved in the browser holds beside a kept original: hundreds of them stay within the size a
 * saved document can be opened at. */
export const PICTURE_INLINE_LOCAL: PicturePreviewBoundsV1 = { side: 256, characters: 16 * 1024 };
/** 🗄️ The types whose original the document keeps. */
const KEPT = ["image/png", "image/jpeg", "image/gif", "image/webp"];
/** 🪞️ The types a small file may be its own preview in. */
const OWN_PREVIEW = ["image/png", "image/jpeg", "image/gif"];
const QUALITIES = [0.85, 0.72, 0.6];

/** 🖼️ One decoded picture, turned as its EXIF orientation says. */
export type PictureRasterV1 = Readonly<{
  width: number;
  height: number;
  opaque: boolean;
  encode(width: number, height: number, mediaType: "image/jpeg" | "image/png", quality?: number): Promise<Uint8Array>;
  close(): void;
}>;
type PictureExtentV1 = Pick<PictureRasterV1, "width" | "height">;
export type PictureCodecV1 = ((file: Blob) => Promise<PictureRasterV1>) & Readonly<{
  inspectExtent?(file: Blob, stated: PictureExtentV1): Promise<PictureExtentV1 | undefined>;
}>;
export type PicturePortV1 = Readonly<{ action: string; maximumBytes: number }>;
export type ImportedFileV1 = Readonly<{ contents: string; name: string; args?: Readonly<{ original: string; width: number; height: number }> }>;

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;

/** 🔎️ The command of `app` that takes pictures with their originals; `action` narrows it to that command. */
export function picturePortV1(app: AppDefinition | undefined, action?: string): PicturePortV1 | undefined {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  for (const command of [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])]) {
    if (action !== undefined && command.id !== action) continue;
    const schema = command.args?.find((arg) => arg.id === PICTURE_ORIGINAL_BYTES_ARG)?.schema as { max?: number } | undefined;
    if (typeof schema?.max === "number") return { action: command.id, maximumBytes: schema.max };
  }
  return undefined;
}

/** 🧵️ `bytes` as a data URL. */
function dataUrl(bytes: Uint8Array, mediaType: string): string {
  let binary = "";
  for (let at = 0; at < bytes.length; at += 0x8000) binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  return `data:${mediaType};base64,${btoa(binary)}`;
}

/** 🧶️ The bytes a data URL carries. */
const bytesOfDataUrl = (url: string): Uint8Array => Uint8Array.from(atob(url.slice(url.indexOf(",") + 1)), (character) => character.charCodeAt(0));

/** 🔎️ The picture type the leading bytes of `file` show; `undefined` for any other file. */
export async function pictureTypeV1(file: Blob): Promise<string | undefined> {
  const type = mediaContentTypeV1(new Uint8Array(await file.slice(0, MEDIA_SNIFF_BYTES_V1).arrayBuffer()));
  return type !== undefined && PICTURE_MEDIA_TYPES_V1.includes(type) ? type : undefined;
}

type PicturePreviewV1 = PictureExtentV1 & Readonly<{ dataUrl: string }>;

/** 🧺️ Runs preview encoding within the lifetime of one decoded original. */
async function withPictureRasterV1<T>(file: Blob, mediaType: string, codec: PictureCodecV1, signal: AbortSignal, render: (raster: PictureRasterV1) => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  const raster = await codec(new Blob([file], { type: mediaType }));
  try {
    signal.throwIfAborted();
    return await render(raster);
  } finally { raster.close(); }
}

/** 🪞️ The preview of `file` and the size of the picture it stands for. A file already within both bounds is its own preview;
 * an opaque picture is otherwise written as a JPEG, a transparent one as a PNG, smaller until it fits. */
export function picturePreviewV1(file: Blob, mediaType: string, codec: PictureCodecV1, signal: AbortSignal, bounds: PicturePreviewBoundsV1 = PICTURE_PREVIEW): Promise<PicturePreviewV1> {
  return withPictureRasterV1(file, mediaType, codec, signal, (raster) => encodePicturePreviewV1(file, mediaType, raster, signal, bounds));
}

/** 📐️ Encodes one bounded representation of the decoded original. */
async function encodePicturePreviewV1(file: Blob, mediaType: string, raster: PictureRasterV1, signal: AbortSignal, bounds: PicturePreviewBoundsV1): Promise<PicturePreviewV1> {
  const { width, height } = raster;
  const longest = Math.max(width, height);
  const room = Math.floor(((bounds.characters - 64) * 3) / 4);
  if (OWN_PREVIEW.includes(mediaType) && longest <= bounds.side && file.size <= room) {
    const bytes = new Uint8Array(await file.arrayBuffer());
    signal.throwIfAborted();
    return { dataUrl: dataUrl(bytes, mediaType), width, height };
  }
  const type = raster.opaque ? "image/jpeg" : "image/png";
  const start = Math.min(bounds.side, longest);
  const minimum = Math.min(start, 16);
  for (let side = start; ; side = Math.max(minimum, Math.floor(side * 0.75))) {
    const scale = side / longest;
    for (const quality of raster.opaque ? QUALITIES : [undefined]) {
      signal.throwIfAborted();
      const bytes = await raster.encode(Math.max(1, Math.round(width * scale)), Math.max(1, Math.round(height * scale)), type, quality);
      signal.throwIfAborted();
      if (bytes.length <= room) return { dataUrl: dataUrl(bytes, type), width, height };
    }
    if (side === minimum) break;
  }
  throw new Error("picture-import.preview");
}

export type PictureImportPortsV1 = Readonly<{
  keeper: DocumentOriginalKeeper;
  /** 🤏️ Bounds of the preview the document holds once the original is kept. */
  inline: PicturePreviewBoundsV1;
  codec: PictureCodecV1;
  other: (file: File) => Promise<ImportedFileV1>;
  tooLarge: (file: File, maximumBytes: number) => Error;
  notKept: (name: string) => void;
}>;

/** 📥️ The files one import hands to the program: every picture as its preview with the address of its kept original, every
 * other file as `other` reads it. A picture whose original cannot be kept arrives as its preview alone. */
export async function readImportedFilesV1(
  files: readonly File[],
  maximumBytes: number,
  ports: PictureImportPortsV1,
  control: Readonly<{ signal: AbortSignal; progress: (completed: number, total: number) => void }>,
): Promise<readonly ImportedFileV1[]> {
  const total = files.reduce((sum, file) => sum + file.size, 0);
  const opened: ImportedFileV1[] = [];
  let completed = 0;
  for (const file of files) {
    control.signal.throwIfAborted();
    const mediaType = await pictureTypeV1(file);
    if (mediaType === undefined) opened.push(await ports.other(file));
    else {
      if (file.size > maximumBytes) throw ports.tooLarge(file, maximumBytes);
      const keep = KEPT.includes(mediaType);
      const smaller = keep && ports.inline.side < PICTURE_PREVIEW.side;
      const { working, compact } = await withPictureRasterV1(file, mediaType, ports.codec, control.signal, async (raster) => {
        const working = await encodePicturePreviewV1(file, mediaType, raster, control.signal, PICTURE_PREVIEW);
        const compact = smaller ? await encodePicturePreviewV1(file, mediaType, raster, control.signal, ports.inline)
          .then(preview => ({ preview }), (error: unknown) => ({ error })) : undefined;
        control.signal.throwIfAborted();
        return { working, compact };
      });
      let original: string | undefined;
      if (keep) {
        try {
          original = await ports.keeper.keep(file, mediaType, { signal: control.signal, progress: (done) => control.progress(completed + done, total), ...(smaller ? { preview: bytesOfDataUrl(working.dataUrl) } : {}) });
        } catch (error) {
          if (control.signal.aborted) throw error;
          console.warn(`[os-shell] the original of "${file.name}" was not kept`, error);
          ports.notKept(file.name);
        }
      }
      control.signal.throwIfAborted();
      const saved = original === undefined ? undefined : compact;
      if (saved && "error" in saved) throw saved.error;
      opened.push({ contents: (saved?.preview ?? working).dataUrl, name: file.name, ...(original === undefined ? {} : { args: { original, width: working.width, height: working.height } }) });
    }
    completed += file.size;
    control.progress(completed, total);
  }
  return opened;
}

const EXTENT_PROBE_SIDE = 128;

/** 🔍️ Confirms browser decoding with a small bitmap and resolves an unambiguous upright extent. */
async function inspectBrowserPictureExtentV1(file: Blob, { width, height }: PictureExtentV1): Promise<PictureExtentV1 | undefined> {
  const webp = file.type === "image/webp";
  const shortest = Math.min(width, height), longest = Math.max(width, height);
  const resizeWidth = webp ? 1 : Math.min(shortest, Math.floor(EXTENT_PROBE_SIDE * shortest / longest));
  if (resizeWidth === 0 || (!webp && width !== height && resizeWidth * (longest / shortest - shortest / longest) <= 2)) return undefined;
  const bitmap = await createImageBitmap(file, webp
    ? { imageOrientation: "none", resizeWidth, resizeHeight: 1 }
    : { imageOrientation: "from-image", resizeWidth, resizeQuality: "low" });
  try {
    if (webp) return await readWebpOrientationV1(file) >= 5 ? { width: height, height: width } : { width, height };
    if (width === height) return { width, height };
    const upright = Math.abs(bitmap.height - bitmap.width * height / width) <= 1;
    const turned = Math.abs(bitmap.height - bitmap.width * width / height) <= 1;
    if (upright === turned) return undefined;
    return turned ? { width: height, height: width } : { width, height };
  } finally { bitmap.close(); }
}

/** 🌐️ Decodes with the browser and draws an upright preview, including WebP orientation across browser engines. */
export const browserPictureCodec: PictureCodecV1 = Object.assign(async (file: Blob): Promise<PictureRasterV1> => {
  const webp = file.type === "image/webp";
  const { source, orientation } = webp ? await prepareWebpDecodeV1(file) : { source: file, orientation: 1 };
  const bitmap = await createImageBitmap(source, { imageOrientation: webp ? "none" : "from-image" });
  const width = orientation >= 5 ? bitmap.height : bitmap.width;
  const height = orientation >= 5 ? bitmap.width : bitmap.height;
  const draw = (width: number, height: number) => {
    const canvas = new OffscreenCanvas(width, height);
    const context = canvas.getContext("2d")!;
    context.imageSmoothingQuality = "high";
    drawPictureOrientationV1(context, bitmap, width, height, orientation);
    return { canvas, context };
  };
  let opaque: boolean | undefined = file.type === "image/jpeg" ? true : undefined;
  return {
    width,
    height,
    get opaque() {
      if (opaque !== undefined) return opaque;
      const scale = Math.min(1, PICTURE_PREVIEW.side / Math.max(width, height));
      const probeWidth = Math.max(1, Math.round(width * scale)), probeHeight = Math.max(1, Math.round(height * scale));
      const { data } = draw(probeWidth, probeHeight).context.getImageData(0, 0, probeWidth, probeHeight);
      opaque = true;
      for (let at = 3; opaque && at < data.length; at += 4) opaque = data[at] === 255;
      return opaque;
    },
    encode: async (width, height, mediaType, quality) => new Uint8Array(await (await draw(width, height).canvas.convertToBlob({ type: mediaType, quality })).arrayBuffer()),
    close: () => bitmap.close(),
  };
}, { inspectExtent: inspectBrowserPictureExtentV1 });
