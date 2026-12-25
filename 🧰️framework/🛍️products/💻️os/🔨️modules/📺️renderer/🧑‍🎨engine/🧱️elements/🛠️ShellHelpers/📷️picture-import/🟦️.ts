/** 📷️ Pictures a person imports: the program receives a preview small enough for one stored operation, and the original is
 * kept beside the document under its address. A command takes pictures this way by declaring the hidden
 * `pictureOriginalBytes` argument, whose maximum is the largest original it takes.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import type { AppDefinition } from "@semio-tech/framework";
import { MEDIA_SNIFF_BYTES_V1, mediaContentTypeV1, PICTURE_ORIGINAL_BYTES_ARG, PICTURE_MEDIA_TYPES_V1 } from "../🖼️media-clipboard/🧭️route/🟦️.ts";
import type { DocumentOriginalKeeper } from "../🗄️document-originals/🟦️.ts";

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
export type PictureCodecV1 = (file: Blob) => Promise<PictureRasterV1>;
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

/** 🪞️ The preview of `file` and the size of the picture it stands for. A file already within both bounds is its own preview;
 * an opaque picture is otherwise written as a JPEG, a transparent one as a PNG, smaller until it fits. */
export async function picturePreviewV1(file: Blob, mediaType: string, codec: PictureCodecV1, signal: AbortSignal, bounds: PicturePreviewBoundsV1 = PICTURE_PREVIEW): Promise<Readonly<{ dataUrl: string; width: number; height: number }>> {
  signal.throwIfAborted();
  const raster = await codec(new Blob([file], { type: mediaType }));
  try {
    const { width, height } = raster;
    const room = Math.floor(((bounds.characters - 64) * 3) / 4);
    if (OWN_PREVIEW.includes(mediaType) && Math.max(width, height) <= bounds.side && file.size <= room) return { dataUrl: dataUrl(new Uint8Array(await file.arrayBuffer()), mediaType), width, height };
    const type = raster.opaque ? "image/jpeg" : "image/png";
    for (let side = Math.min(bounds.side, Math.max(width, height)); side >= 16; side = Math.floor(side * 0.75)) {
      const scale = side / Math.max(width, height);
      for (const quality of raster.opaque ? QUALITIES : [undefined]) {
        signal.throwIfAborted();
        const bytes = await raster.encode(Math.max(1, Math.round(width * scale)), Math.max(1, Math.round(height * scale)), type, quality);
        if (bytes.length <= room) return { dataUrl: dataUrl(bytes, type), width, height };
      }
    }
    throw new Error("picture-import.preview");
  } finally {
    raster.close();
  }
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
      const working = await picturePreviewV1(file, mediaType, ports.codec, control.signal);
      const smaller = ports.inline.side < PICTURE_PREVIEW.side;
      let original: string | undefined;
      if (KEPT.includes(mediaType)) {
        try {
          original = await ports.keeper.keep(file, mediaType, { signal: control.signal, progress: (done) => control.progress(completed + done, total), ...(smaller ? { preview: bytesOfDataUrl(working.dataUrl) } : {}) });
        } catch (error) {
          if (control.signal.aborted) throw error;
          console.warn(`[os-shell] the original of "${file.name}" was not kept`, error);
          ports.notKept(file.name);
        }
      }
      const held = original !== undefined && smaller ? await picturePreviewV1(file, mediaType, ports.codec, control.signal, ports.inline) : working;
      opened.push({ contents: held.dataUrl, name: file.name, ...(original === undefined ? {} : { args: { original, width: working.width, height: working.height } }) });
    }
    completed += file.size;
    control.progress(completed, total);
  }
  return opened;
}

/** 🌐️ The browser's own decoders: `createImageBitmap` turns by EXIF orientation, an `OffscreenCanvas` scales and encodes. */
export const browserPictureCodec: PictureCodecV1 = async (file) => {
  const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" });
  const draw = (width: number, height: number) => {
    const canvas = new OffscreenCanvas(width, height);
    const context = canvas.getContext("2d")!;
    context.imageSmoothingQuality = "high";
    context.drawImage(bitmap, 0, 0, width, height);
    return { canvas, context };
  };
  let opaque = file.type === "image/jpeg";
  if (!opaque) {
    const scale = Math.min(1, PICTURE_PREVIEW.side / Math.max(bitmap.width, bitmap.height));
    const width = Math.max(1, Math.round(bitmap.width * scale)), height = Math.max(1, Math.round(bitmap.height * scale));
    const { data } = draw(width, height).context.getImageData(0, 0, width, height);
    opaque = true;
    for (let at = 3; opaque && at < data.length; at += 4) opaque = data[at] === 255;
  }
  return {
    width: bitmap.width,
    height: bitmap.height,
    opaque,
    encode: async (width, height, mediaType, quality) => new Uint8Array(await (await draw(width, height).canvas.convertToBlob({ type: mediaType, quality })).arrayBuffer()),
    close: () => bitmap.close(),
  };
};
