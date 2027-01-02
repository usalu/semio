/** 🧼️ Lossless removal of private metadata from an encoded picture, the twin of `🦀️.rs`: position, serial numbers, owner,
 * thumbnails, XMP, IPTC and comments go; compressed picture data stays byte for byte; what changes the look (orientation,
 * colour profile and gamma, density, transparency, animation) stays. JPEG, PNG, WebP and GIF; other bytes are unchanged.
 * A broken part is dropped, never reported.
 * @see ./🦀️.rs */
import { encodedOrientation, tiffOrientation, type Orientation } from "../🧭️orientation/🟦️.ts";

/** 🧩️ One run of the cleaned file: a kept `[start, end)` of the source, or bytes written anew. */
export type ImagePart = readonly [number, number] | Uint8Array;
export const METADATA_PART_LIMIT = 65_536;

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10];
const PNG_KEPT = new Set(["tRNS", "cHRM", "gAMA", "iCCP", "sBIT", "sRGB", "cICP", "mDCv", "cLLi", "bKGD", "pHYs", "acTL", "fcTL", "fdAT"]);
const WEBP_KEPT = new Set(["VP8 ", "VP8L", "VP8X", "ALPH", "ANIM", "ANMF", "ICCP"]);
const WEBP_FRAME_KEPT = new Set(["VP8 ", "VP8L", "ALPH"]);
const GIF_APPLICATIONS = new Set(["NETSCAPE2.0", "ANIMEXTS1.0", "ICCRGBG1012"]);
type Format = "jpeg" | "png" | "webp" | "gif" | "other";
type Density = Readonly<{ x: readonly [number, number]; y: readonly [number, number]; unit: number }>;

const ascii = (bytes: Uint8Array, at: number, length: number) => String.fromCharCode(...bytes.subarray(at, at + length));
const starts = (bytes: Uint8Array, at: number, text: string) => at + text.length <= bytes.length && ascii(bytes, at, text.length) === text;
const word16 = (bytes: Uint8Array, at: number) => bytes[at]! * 256 + bytes[at + 1]!;
const word32 = (bytes: Uint8Array, at: number) => ((bytes[at]! << 24) | (bytes[at + 1]! << 16) | (bytes[at + 2]! << 8) | bytes[at + 3]!) >>> 0;
const little32 = (bytes: Uint8Array, at: number) => (bytes[at]! | (bytes[at + 1]! << 8) | (bytes[at + 2]! << 16) | (bytes[at + 3]! << 24)) >>> 0;
const littleBytes = (value: number, length: 2 | 4) => Array.from({ length }, (_, at) => (value >>> (8 * at)) & 255);
const bigBytes = (value: number, length: 2 | 4) => littleBytes(value, length).reverse();
const text = (value: string) => Array.from(value, (char) => char.charCodeAt(0));

function crc32(bytes: readonly number[]): number {
  let value = 0xffffffff;
  for (const byte of bytes) {
    value ^= byte;
    for (let bit = 0; bit < 8; bit++) value = value & 1 ? (value >>> 1) ^ 0xedb88320 : value >>> 1;
  }
  return ~value >>> 0;
}

/** 🏷️ A little-endian TIFF block holding only the orientation (when it turns the picture) and the density (when given). */
function minimalExif(orientation: Orientation, density: Density | null): number[] {
  const entries: [number, number, number][] = [];
  if (orientation !== 1) entries.push([0x0112, 3, orientation]);
  const data = 8 + 2 + 12 * (entries.length + (density ? 3 : 0)) + 4;
  if (density) entries.push([0x011a, 5, data], [0x011b, 5, data + 8], [0x0128, 3, density.unit]);
  return [
    ...text("II*\0"), ...littleBytes(8, 4), ...littleBytes(entries.length, 2),
    ...entries.flatMap(([tag, format, value]) => [...littleBytes(tag, 2), ...littleBytes(format, 2), ...littleBytes(1, 4), ...littleBytes(value, 4)]),
    ...littleBytes(0, 4),
    ...(density ? [...density.x, ...density.y].flatMap((value) => littleBytes(value, 4)) : []),
  ];
}

/** 📏️ The pixel density a TIFF block declares in IFD0, `null` unless both rationals are whole. */
function tiffDensity(block: Uint8Array): Density | null {
  const little = starts(block, 0, "II*\0");
  if (!little && !starts(block, 0, "MM\0*")) return null;
  const view = new DataView(block.buffer, block.byteOffset, block.byteLength);
  const short = (at: number) => (at + 2 <= block.length ? view.getUint16(at, little) : null);
  const long = (at: number) => (at + 4 <= block.length ? view.getUint32(at, little) : null);
  const directory = long(4);
  const entries = directory === null ? null : short(directory);
  if (directory === null || entries === null) return null;
  let x: [number, number] | null = null, y: [number, number] | null = null, unit = 2;
  for (let entry = 0; entry < entries; entry++) {
    const at = directory + 2 + entry * 12;
    const tag = short(at);
    if (tag === null) break;
    if (long(at + 4) !== 1) continue;
    if ((tag === 0x011a || tag === 0x011b) && short(at + 2) === 5) {
      const offset = long(at + 8);
      const top = offset === null ? null : long(offset), bottom = offset === null ? null : long(offset + 4);
      if (top === null || bottom === null || top === 0 || bottom === 0) continue;
      if (tag === 0x011a) x = [top, bottom];
      else y = [top, bottom];
    } else if (tag === 0x0128 && short(at + 2) === 3) {
      unit = short(at + 8) ?? 2;
    }
  }
  return x && y && unit >= 1 && unit <= 3 ? { x, y, unit } : null;
}

/** 🔎️ The density of the first `Exif` segment of a JPEG, unless its leading JFIF segment already states one. */
function jpegDensity(source: Uint8Array): Density | null {
  if (source[2] === 0xff && source[3] === 0xe0 && starts(source, 6, "JFIF\0") && source[13] !== 0) return null;
  for (let at = 2; at + 4 <= source.length && source[at] === 0xff;) {
    const marker = source[at + 1]!;
    const end = at + 2 + word16(source, at + 2);
    if (marker === 0xda || marker === 0xd9 || end < at + 4 || end > source.length) return null;
    if (marker === 0xe1 && starts(source, at + 4, "Exif\0\0")) return tiffDensity(source.subarray(at + 10, end));
    at = end;
  }
  return null;
}

/** 🧼️ The cleaned file as runs over its source, so hashing and storing read it chunk by chunk without a second copy. */
export class CleanImage {
  private readonly offsets: number[] = [];
  readonly byteLength: number;
  private readonly source: Uint8Array;
  readonly parts: readonly ImagePart[];
  constructor(source: Uint8Array, parts: readonly ImagePart[]) {
    this.source = source;
    this.parts = parts;
    let total = 0;
    for (const part of parts) {
      this.offsets.push(total);
      total += part instanceof Uint8Array ? part.length : part[1] - part[0];
    }
    this.byteLength = total;
  }
  /** 📖️ Copies from offset `at` into `out` and answers how many bytes were written. */
  read(at: number, out: Uint8Array): number {
    let low = 0, high = this.parts.length;
    while (high - low > 1) {
      const middle = (low + high) >> 1;
      if (this.offsets[middle]! <= at) low = middle;
      else high = middle;
    }
    let written = 0;
    for (let index = low; index < this.parts.length && written < out.length; index++) {
      const part = this.parts[index]!;
      const whole = part instanceof Uint8Array ? part : this.source.subarray(part[0], part[1]);
      const piece = whole.subarray(at + written - this.offsets[index]!, at + out.length - this.offsets[index]!);
      out.set(piece, written);
      written += piece.length;
    }
    return written;
  }
  /** 📦️ The whole cleaned file. */
  bytes(): Uint8Array {
    const out = new Uint8Array(this.byteLength);
    this.read(0, out);
    return out;
  }
}

type WebpFrame = {
  start: number;
  body: number;
  end: number;
  header: Uint8Array | null;
  keptChunks: number;
  keptBytes: number;
};

/** 🧽️ Finds the runs to keep, about `maximumBytes` of source per call, so the caller shows progress and cancels by dropping it. */
export class MetadataRemovalJob {
  private readonly format: Format;
  private readonly orientation: Orientation;
  private readonly density: Density | null;
  private readonly parts: ImagePart[] = [];
  private at = 0;
  private done = false;
  private scanning = false;
  private image = false;
  private exifPending = false;
  private turned: Orientation = 1;
  private extended: Uint8Array | null = null;
  private frame: WebpFrame | null = null;
  private control: readonly [number, number] | null = null;
  private end: number;
  private readonly source: Uint8Array;

  constructor(source: Uint8Array) {
    this.source = source;
    this.format = starts(source, 0, "\xff\xd8") ? "jpeg" : PNG_SIGNATURE.every((byte, at) => source[at] === byte) ? "png" : starts(source, 0, "RIFF") && starts(source, 8, "WEBP") ? "webp" : (starts(source, 0, "GIF87a") || starts(source, 0, "GIF89a")) && source.length >= 13 ? "gif" : "other";
    this.orientation = encodedOrientation(source);
    this.density = this.format === "jpeg" ? jpegDensity(source) : null;
    this.end = source.length;
    if (this.format === "jpeg") {
      this.keep(0, 2);
      this.at = 2;
      this.exifPending = this.orientation !== 1 || this.density !== null;
    } else if (this.format === "png") {
      this.keep(0, 8);
      this.at = 8;
    } else if (this.format === "webp") {
      this.parts.push(Uint8Array.from(text("RIFF\0\0\0\0WEBP")));
      this.at = 12;
      this.end = Math.min(source.length, 8 + little32(source, 4));
    } else if (this.format === "gif") {
      const flags = source[10]!;
      this.at = Math.min(source.length, 13 + (flags & 0x80 ? 3 << ((flags & 7) + 1) : 0));
      this.keep(0, this.at);
    } else {
      this.keep(0, source.length);
      this.at = source.length;
      this.done = true;
    }
  }

  /** 📈️ Source bytes visited so far, out of the source length. */
  get consumed(): number {
    return this.done ? this.source.length : this.at;
  }

  /** ⏭️ Works on until about `maximumBytes` more are visited; `true` once the whole file is planned. */
  advance(maximumBytes: number): boolean {
    const stop = this.at + Math.max(1, maximumBytes);
    while (!this.done && this.at < stop) {
      if (!this.frame && this.parts.length >= METADATA_PART_LIMIT) this.finish();
      else if (this.format === "jpeg") this.jpegStep(stop);
      else if (this.format === "png") this.pngStep();
      else if (this.format === "webp") this.webpStep();
      else this.gifStep(stop);
    }
    return this.done;
  }

  /** 🏁️ The cleaned file once `advance` has answered `true`. */
  result(): CleanImage {
    if (!this.done) throw Error("metadata removal incomplete");
    return new CleanImage(this.source, this.parts);
  }

  private keep(start: number, end: number): void {
    const last = this.parts[this.parts.length - 1];
    if (end <= start) return;
    if (last && !(last instanceof Uint8Array) && last[1] === start) this.parts[this.parts.length - 1] = [last[0], end];
    else this.parts.push([start, end]);
  }

  private write(bytes: readonly number[]): void {
    this.parts.push(Uint8Array.from(bytes));
  }

  private finish(): void {
    if (this.done) return;
    this.done = true;
    if (this.format !== "webp") return;
    if (this.extended) {
      if (this.turned !== 1) {
        const block = minimalExif(this.turned, null);
        this.write([...text("EXIF"), ...littleBytes(block.length, 4), ...block]);
      }
      this.extended[8] = (this.extended[8]! & ~0x0c) | (this.turned !== 1 ? 0x08 : 0);
    }
    const total = this.parts.reduce((sum, part) => sum + (part instanceof Uint8Array ? part.length : part[1] - part[0]), 0);
    (this.parts[0] as Uint8Array).set(littleBytes(total - 8, 4), 4);
  }

  private writeJpegExif(): void {
    if (!this.exifPending) return;
    this.exifPending = false;
    const block = minimalExif(this.orientation, this.density);
    this.write([0xff, 0xe1, ...bigBytes(block.length + 8, 2), ...text("Exif\0\0"), ...block]);
  }

  private jpegStep(stop: number): void {
    const source = this.source, at = this.at;
    if (this.scanning) {
      let next = at;
      const limit = Math.min(source.length, stop);
      while (next < limit && !(source[next] === 0xff && next + 1 < source.length && source[next + 1] !== 0 && source[next + 1] !== 0xff && !(source[next + 1]! >= 0xd0 && source[next + 1]! <= 0xd7))) next++;
      this.keep(at, next);
      this.at = next;
      if (next < limit || next === source.length) this.scanning = false;
      if (next === source.length) this.finish();
      return;
    }
    const marker = source[at + 1];
    if (marker === undefined) return this.finish();
    if (source[at] !== 0xff || marker === 0xff) {
      this.at = at + 1;
      return;
    }
    if (marker === 0xd9) {
      this.writeJpegExif();
      this.keep(at, at + 2);
      return this.finish();
    }
    if (marker <= 0x01 || (marker >= 0xd0 && marker <= 0xd8)) {
      this.at = at + 2;
      return;
    }
    if (at + 4 > source.length) return this.finish();
    const length = word16(source, at + 2), end = at + 2 + length;
    if (length < 2 || end > source.length) return this.finish();
    this.at = end;
    const jfif = marker === 0xe0 && length >= 16 && starts(source, at + 4, "JFIF\0");
    if (!jfif) this.writeJpegExif();
    if (jfif) {
      if (length === 16 && source[at + 16] === 0 && source[at + 17] === 0) this.keep(at, end);
      else this.write([0xff, 0xe0, 0, 16, ...source.subarray(at + 4, at + 16), 0, 0]);
      this.writeJpegExif();
    } else if (marker === 0xe2) {
      if (starts(source, at + 4, "ICC_PROFILE\0")) this.keep(at, end);
    } else if (marker === 0xee) {
      if (length >= 14 && starts(source, at + 4, "Adobe")) {
        if (length === 14) this.keep(at, end);
        else this.write([0xff, 0xee, 0, 14, ...source.subarray(at + 4, at + 16)]);
      }
    } else if (marker >= 0xc0 && marker <= 0xdf && marker !== 0xc8) {
      this.keep(at, end);
      if (marker === 0xda) this.scanning = true;
    }
  }

  private pngStep(): void {
    const source = this.source, at = this.at;
    if (at + 12 > source.length) return this.finish();
    const end = at + 12 + word32(source, at), kind = ascii(source, at + 4, 4);
    if (end > source.length || !/^[A-Za-z]{4}$/.test(kind)) return this.finish();
    this.at = end;
    if ((kind.charCodeAt(0) & 32) === 0 || PNG_KEPT.has(kind)) this.keep(at, end);
    if (kind === "IHDR" && this.orientation !== 1) {
      const body = [...text("eXIf"), ...minimalExif(this.orientation, null)];
      this.write([...bigBytes(body.length - 4, 4), ...body, ...bigBytes(crc32(body), 4)]);
    }
    if (kind === "IEND") this.finish();
  }

  private webpStep(): void {
    if (this.frame) return this.webpFrameStep(this.frame);
    const source = this.source, at = this.at;
    if (at + 8 > this.end) return this.finish();
    const length = little32(source, at + 4), kind = ascii(source, at, 4), body = at + 8 + length;
    if (body > this.end) return this.finish();
    const end = Math.min(this.end, body + (length & 1));
    this.at = end;
    if (kind === "EXIF") {
      const block = source.subarray(at + 8, body);
      this.turned = tiffOrientation(starts(block, 0, "Exif\0\0") ? block.subarray(6) : block) ?? this.turned;
      return;
    }
    if (!WEBP_KEPT.has(kind)) return;
    if (kind === "VP8X" && length === 10 && !this.extended) {
      this.extended = source.slice(at, end);
      this.parts.push(this.extended);
      return;
    }
    if (kind === "ANMF" && length >= 16) {
      this.frame = { start: at, body, end, header: null, keptChunks: 0, keptBytes: 0 };
      this.at = at + 24;
      return;
    }
    this.keep(at, end);
    if (end === body && length & 1) this.write([0]);
  }

  private rewriteWebpFrame(frame: WebpFrame): void {
    if (frame.header) return;
    frame.header = Uint8Array.from(text("ANMF\0\0\0\0"));
    frame.keptBytes = this.at - (frame.start + 8);
    this.parts.push(frame.header);
    this.keep(frame.start + 8, this.at);
  }

  private webpFrameStep(frame: WebpFrame): void {
    const source = this.source, at = this.at;
    if (frame.body - at >= 8) {
      const length = little32(source, at + 4), end = at + 8 + length + (length & 1);
      if (end <= frame.body) {
        if (WEBP_FRAME_KEPT.has(ascii(source, at, 4)) && frame.keptChunks < METADATA_PART_LIMIT) {
          frame.keptChunks++;
          if (frame.header) {
            this.keep(at, end);
            frame.keptBytes += end - at;
          }
        } else this.rewriteWebpFrame(frame);
        this.at = end;
        return;
      }
    }
    if (at !== frame.body) this.rewriteWebpFrame(frame);
    if (frame.header) frame.header.set(littleBytes(frame.keptBytes, 4), 4);
    else this.keep(frame.start, frame.end);
    if (frame.end === frame.body && frame.body & 1) this.write([0]);
    this.at = frame.end;
    this.frame = null;
  }

  private gifStep(stop: number): void {
    const source = this.source, at = this.at;
    if (this.image) {
      let next = at;
      while (next < source.length && source[next] !== 0 && next < stop) next += source[next]! + 1;
      if (next >= source.length) {
        this.keep(at, source.length);
        return this.finish();
      }
      if (source[next] === 0) {
        next++;
        this.image = false;
      }
      this.keep(at, next);
      this.at = next;
      return;
    }
    const block = source[at];
    if (block === 0x2c && at + 11 <= source.length) {
      const flags = source[at + 9]!;
      const data = at + 11 + (flags & 0x80 ? 3 << ((flags & 7) + 1) : 0);
      if (data <= source.length) {
        this.flushControl();
        this.keep(at, data);
        this.at = data;
        this.image = true;
        return;
      }
    } else if (block === 0x21 && at + 2 < source.length) {
      let next = at + 2;
      while (next < source.length && source[next] !== 0) next += source[next]! + 1;
      if (next < source.length) {
        const label = source[at + 1];
        this.at = next + 1;
        if (label === 0xf9) this.control = [at, next + 1];
        else if (label === 0x01) this.control = null;
        else if (label === 0xff && source[at + 2] === 11 && GIF_APPLICATIONS.has(ascii(source, at + 3, 11))) {
          this.flushControl();
          this.keep(at, next + 1);
        }
        return;
      }
    }
    if (block === 0x3b) this.keep(at, at + 1);
    else this.write([0x3b]);
    this.finish();
  }

  private flushControl(): void {
    if (this.control) this.keep(...this.control);
    this.control = null;
  }
}

/** 🧼️ The picture without private metadata, in one call for callers that already hold it whole. */
export function removeImageMetadata(source: Uint8Array): Uint8Array {
  const job = new MetadataRemovalJob(source);
  job.advance(Number.MAX_SAFE_INTEGER);
  return job.result().bytes();
}
