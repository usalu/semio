/** 📐️ How large a picture a command takes at full size. A command states it with the hidden `pictureMaximumPixels` argument,
 * what a document holds, and `picturePeakBytesPerPixel`, what its program needs per pixel; the device's guest memory grant
 * bounds the second. A picture above the limit, or above the command's file limit, is never scaled unasked: the person is told
 * its size and offered a scaled copy.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import { readStatedPictureSizeV1 } from "./📄️header/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import type { AppDefinition } from "@semio-tech/framework";
import { MAX_IMAGE_SIDE } from "../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { GUEST_MEMORY_GRANT_V1, guestMemoryGrantBytesV1, type GuestMemoryDeviceClassV1 } from "../../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";
import { pictureTypeV1, type PictureCodecV1 } from "../📷️picture-import/🟦️.ts";

export const PICTURE_MAXIMUM_PIXELS_ARG = "pictureMaximumPixels";
export const PICTURE_PEAK_BYTES_PER_PIXEL_ARG = "picturePeakBytesPerPixel";
const ENCODED_AS_JPEG = "image/jpeg";
const JPEG_QUALITY = 0.92;
const SHRINK_PER_ATTEMPT = 0.8;

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;

/** 🔎️ The most pixels the command `action` of `app` takes on a `device`, when it says so. */
export function pictureMaximumPixelsV1(app: AppDefinition | undefined, action: string, device: GuestMemoryDeviceClassV1): number | undefined {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  for (const command of [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])]) {
    if (command.id !== action) continue;
    const bound = (id: string) => (command.args?.find((arg) => arg.id === id)?.schema as { max?: number } | undefined)?.max;
    const pixels = bound(PICTURE_MAXIMUM_PIXELS_ARG), bytesPerPixel = bound(PICTURE_PEAK_BYTES_PER_PIXEL_ARG);
    if (typeof pixels !== "number") continue;
    if (typeof bytesPerPixel !== "number") return pixels;
    const grant = guestMemoryGrantBytesV1({ wantedBytes: GUEST_MEMORY_GRANT_V1.deviceCeilingBytes[device] }, device);
    return Math.min(pixels, Math.floor(grant / bytesPerPixel));
  }
  return undefined;
}

/** 🔢️ Fits the same shape within the pixel and shared image-side limits, without enlarging either side. */
export function fittedPictureSizeV1(width: number, height: number, maximumPixels: number): Readonly<{ width: number; height: number }> {
  const budget = Math.max(1, Math.floor(maximumPixels));
  if (width * height <= budget && Math.max(width, height) <= MAX_IMAGE_SIDE) return { width, height };
  const scale = Math.min(1, Math.sqrt(budget / (width * height)), MAX_IMAGE_SIDE / Math.max(width, height));
  const fittedWidth = Math.max(1, Math.floor(width * scale));
  const fittedHeight = Math.max(1, Math.floor(height * scale));
  if (fittedWidth * fittedHeight <= budget) return { width: fittedWidth, height: fittedHeight };
  return fittedWidth >= fittedHeight
    ? { width: Math.floor(budget / fittedHeight), height: fittedHeight }
    : { width: fittedWidth, height: Math.floor(budget / fittedWidth) };
}

export type OversizedPictureV1 = Readonly<{ file: File; width: number; height: number; fitted: Readonly<{ width: number; height: number }>; scaled: (signal: AbortSignal) => Promise<File | undefined> }>;

/** ⚖️ Whether `file` is a picture above a pixel, side or byte limit, with the scaled copy a person may ask for. A file this page cannot
 * decode is left to the command. */
export async function oversizedPictureV1(file: File, limits: Readonly<{ maximumPixels: number; maximumBytes: number }>, codec: PictureCodecV1, signal?: AbortSignal): Promise<OversizedPictureV1 | undefined> {
  if (signal?.aborted) return undefined;
  const detected = await pictureTypeV1(file).catch(() => undefined);
  const sourceType = detected ?? file.type;
  if (signal?.aborted || !sourceType.startsWith("image/")) return undefined;
  const source = detected && detected !== file.type ? new Blob([file], { type: detected }) : file;
  const supportsHeader = sourceType === "image/png" || sourceType === "image/jpeg" || sourceType === "image/webp";
  const header = supportsHeader ? await readStatedPictureSizeV1(file).catch(() => undefined) : undefined;
  const stated = header && header.width > 0 && header.height > 0 ? header : undefined;
  if (signal?.aborted || (stated && stated.width * stated.height <= limits.maximumPixels && Math.max(stated.width, stated.height) <= MAX_IMAGE_SIDE && file.size <= limits.maximumBytes)) return undefined;
  let extent: Readonly<{ width: number; height: number }> | undefined;
  try {
    extent = stated && await codec.inspectExtent?.(source, stated);
    if (signal?.aborted) return undefined;
    if (extent === undefined) {
      const raster = await codec(source);
      try { extent = { width: raster.width, height: raster.height }; }
      finally { raster.close(); }
    }
  } catch { return undefined; }
  if (signal?.aborted) return undefined;
  const { width, height } = extent;
  if (width * height <= limits.maximumPixels && Math.max(width, height) <= MAX_IMAGE_SIDE && file.size <= limits.maximumBytes) return undefined;
  const mediaType = sourceType === ENCODED_AS_JPEG ? ENCODED_AS_JPEG : "image/png";
  const extension = mediaType === ENCODED_AS_JPEG ? /\.jpe?g$/iu : /\.png$/iu;
  const name = extension.test(file.name) ? file.name : `${file.name.replace(/\.[^.]*$/u, "")}.${mediaType === ENCODED_AS_JPEG ? "jpg" : "png"}`;
  const bytesScale = Math.min(1, limits.maximumBytes / file.size);
  const fitted = fittedPictureSizeV1(width, height, Math.min(limits.maximumPixels, Math.floor(width * height * bytesScale)));
  return {
    file, width, height, fitted,
    scaled: async (signal) => {
      signal.throwIfAborted();
      const raster = await codec(source);
      try {
        for (let size = fitted; ; size = fittedPictureSizeV1(size.width, size.height, Math.floor(size.width * size.height * SHRINK_PER_ATTEMPT))) {
          signal.throwIfAborted();
          const bytes = await raster.encode(size.width, size.height, mediaType, JPEG_QUALITY);
          signal.throwIfAborted();
          if (bytes.length <= limits.maximumBytes) return new File([bytes as Uint8Array<ArrayBuffer>], name, { type: mediaType });
          if (size.width === 1 && size.height === 1) return undefined;
        }
      } finally {
        raster.close();
      }
    },
  };
}

const WORDS = {
  en: { told: "“{file}” is {width} × {height} pixels, {bytes}. This import takes at most {pixels} pixels and {limit}.", sideTold: "“{file}” is {width} × {height} pixels, {bytes}. This import takes at most {side} pixels per side, {pixels} pixels in total and {limit}.", offer: "Import at {width} × {height}" },
  de: { told: "„{file}“ hat {width} × {height} Pixel, {bytes}. Dieser Import nimmt höchstens {pixels} Pixel und {limit}.", sideTold: "„{file}“ hat {width} × {height} Pixel, {bytes}. Dieser Import nimmt höchstens {side} Pixel je Seite, insgesamt {pixels} Pixel und {limit}.", offer: "Mit {width} × {height} importieren" },
} as const;

/** 🗣️ The notice and the offer of one oversized picture, in the person's language. */
export function oversizedPictureWordsV1(picture: OversizedPictureV1, limits: Readonly<{ maximumPixels: number; maximumBytes: number }>, locale: string): Readonly<{ told: string; offer: string }> {
  const written = (language: "en" | "de") => {
    const number = new Intl.NumberFormat(language);
    const rounded = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });
    const exact = new Intl.NumberFormat(language, { style: "unit", unit: "byte", unitDisplay: "long" });
    const mebibyte = 1024 * 1024;
    const mib = (value: number) => `${rounded.format(value / mebibyte)} MiB`;
    const needExact = picture.file.size > limits.maximumBytes && mib(picture.file.size) === mib(limits.maximumBytes);
    const bytes = (value: number) => needExact || value < mebibyte ? exact.format(value) : mib(value);
    const expand = (pattern: string, values: Readonly<Record<string, string>>) =>
      pattern.replace(/\{([a-z]+)\}/gu, (token, key: string) => values[key] ?? token);
    return {
      told: expand(Math.max(picture.width, picture.height) > MAX_IMAGE_SIDE ? WORDS[language].sideTold : WORDS[language].told, {
        file: picture.file.name, width: number.format(picture.width), height: number.format(picture.height),
        bytes: bytes(picture.file.size), side: number.format(MAX_IMAGE_SIDE), pixels: number.format(limits.maximumPixels), limit: bytes(limits.maximumBytes),
      }),
      offer: expand(WORDS[language].offer, { width: number.format(picture.fitted.width), height: number.format(picture.fitted.height) }),
    };
  };
  const en = written("en"), de = written("de");
  return { told: localizedLabelTextV1({ en: en.told, de: de.told }, locale), offer: localizedLabelTextV1({ en: en.offer, de: de.offer }, locale) };
}
