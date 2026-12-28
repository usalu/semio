/** 📐️ How large a picture a command takes at full size. A command states it with the hidden `pictureMaximumPixels` argument,
 * what a document holds, and `picturePeakBytesPerPixel`, what its program needs per pixel; the device's guest memory grant
 * bounds the second. A picture above the limit, or above the command's file limit, is never scaled unasked: the person is told
 * its size and offered a scaled copy.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import type { AppDefinition } from "@semio-tech/framework";
import { GUEST_MEMORY_GRANT_V1, guestMemoryGrantBytesV1, type GuestMemoryDeviceClassV1 } from "../../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";
import type { PictureCodecV1 } from "../📷️picture-import/🟦️.ts";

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

/** 🔢️ The largest size of the same shape within `maximumPixels`, never above the given one: each side is scaled and cut off,
 * exactly as a program that fits a picture itself does (`fitted_extent`), so an offer names the size that arrives. */
export function fittedPictureSizeV1(width: number, height: number, maximumPixels: number): Readonly<{ width: number; height: number }> {
  if (width * height <= maximumPixels) return { width, height };
  const scale = Math.sqrt(maximumPixels / (width * height));
  return { width: Math.max(1, Math.floor(width * scale)), height: Math.max(1, Math.floor(height * scale)) };
}

export type OversizedPictureV1 = Readonly<{ file: File; width: number; height: number; fitted: Readonly<{ width: number; height: number }>; scaled: (signal: AbortSignal) => Promise<File> }>;

/** ⚖️ Whether `file` is a picture above either limit, with the scaled copy a person may ask for. A file this page cannot
 * decode is left to the command. */
export async function oversizedPictureV1(file: File, limits: Readonly<{ maximumPixels: number; maximumBytes: number }>, codec: PictureCodecV1): Promise<OversizedPictureV1 | undefined> {
  if (!file.type.startsWith("image/")) return undefined;
  let raster;
  try { raster = await codec(file); } catch { return undefined; }
  const { width, height } = raster;
  raster.close();
  if (width * height <= limits.maximumPixels && file.size <= limits.maximumBytes) return undefined;
  const mediaType = file.type === ENCODED_AS_JPEG ? ENCODED_AS_JPEG : "image/png";
  const bytesScale = Math.min(1, limits.maximumBytes / file.size);
  const fitted = fittedPictureSizeV1(width, height, Math.min(limits.maximumPixels, Math.floor(width * height * bytesScale)));
  return {
    file, width, height, fitted,
    scaled: async (signal) => {
      const source = await codec(file);
      try {
        for (let size = fitted; ; size = fittedPictureSizeV1(size.width, size.height, Math.floor(size.width * size.height * SHRINK_PER_ATTEMPT))) {
          signal.throwIfAborted();
          const bytes = await source.encode(size.width, size.height, mediaType, JPEG_QUALITY);
          if (bytes.length <= limits.maximumBytes || size.width * size.height <= 1) return new File([bytes as Uint8Array<ArrayBuffer>], mediaType === file.type ? file.name : `${file.name.replace(/\.[^.]*$/u, "")}.png`, { type: mediaType });
        }
      } finally {
        source.close();
      }
    },
  };
}

const WORDS = {
  en: { told: "“{file}” is {width} × {height} pixels, {bytes}. This import takes at most {pixels} pixels and {limit}.", offer: "Import at {width} × {height}" },
  de: { told: "„{file}“ hat {width} × {height} Pixel, {bytes}. Dieser Import nimmt höchstens {pixels} Pixel und {limit}.", offer: "Mit {width} × {height} importieren" },
} as const;

/** 🗣️ The notice and the offer of one oversized picture, in the person's language. */
export function oversizedPictureWordsV1(picture: OversizedPictureV1, limits: Readonly<{ maximumPixels: number; maximumBytes: number }>, locale: string): Readonly<{ told: string; offer: string }> {
  const written = (language: "en" | "de") => {
    const number = (value: number) => new Intl.NumberFormat(language).format(value);
    const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / (1024 * 1024))} MiB`;
    const words = WORDS[language];
    return {
      told: words.told.replace("{file}", picture.file.name).replace("{width}", number(picture.width)).replace("{height}", number(picture.height)).replace("{bytes}", bytes(picture.file.size)).replace("{pixels}", number(limits.maximumPixels)).replace("{limit}", bytes(limits.maximumBytes)),
      offer: words.offer.replace("{width}", number(picture.fitted.width)).replace("{height}", number(picture.fitted.height)),
    };
  };
  const en = written("en"), de = written("de");
  return { told: localizedLabelTextV1({ en: en.told, de: de.told }, locale), offer: localizedLabelTextV1({ en: en.offer, de: de.offer }, locale) };
}
