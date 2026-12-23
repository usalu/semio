/** 🌈️ TypeScript twin of the profile conversion and the 16-bit reduction (`🦀️.rs`). */
import { inflateRawSync } from "node:zlib";
import { MAXIMUM_PROFILE_BYTES, type ColourRefusalCode } from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";

export class ColourRefusal extends Error {
  constructor(readonly code: ColourRefusalCode) { super(code); }
}
const unsupported = (): never => { throw new ColourRefusal("raster.import.profile-unsupported"); };
const damaged = (): never => { throw new ColourRefusal("raster.import.profile-damaged"); };

export const reduce16 = (value: number) => Math.floor((value + 128) / 257);

const TO_SRGB = [[3.1338561, -1.6168667, -0.4906146], [-0.9787684, 1.9161415, 0.033454], [0.0719453, -0.2289914, 1.4052427]];
const ascii = (data: Uint8Array, at: number, length = 4) => String.fromCharCode(...data.subarray(at, at + length));
const view = (data: Uint8Array) => new DataView(data.buffer, data.byteOffset, data.byteLength);

export interface Embedded { profile: Uint8Array; grey: boolean }

export function embeddedProfile(file: Uint8Array): Embedded | null {
  const found = file[0] === 137 && ascii(file, 1, 3) === "PNG" ? png(file)
    : file[0] === 255 && file[1] === 216 && file[2] === 255 ? jpeg(file)
    : ascii(file, 0) === "II*\0" || ascii(file, 0) === "MM\0*" ? tiff(file)
    : ascii(file, 0) === "RIFF" && ascii(file, 8) === "WEBP" ? webp(file)
    : null;
  if (found && found.profile.length > MAXIMUM_PROFILE_BYTES) damaged();
  return found;
}

function png(file: Uint8Array): Embedded | null {
  let grey = false;
  for (let at = 8; at + 8 <= file.length;) {
    const length = view(file).getUint32(at), kind = ascii(file, at + 4);
    if (at + 8 + length > file.length) break;
    const data = file.subarray(at + 8, at + 8 + length);
    if (kind === "IHDR") grey = data[9] === 0 || data[9] === 4;
    if (kind === "IDAT") break;
    if (kind === "iCCP") {
      const name = data.subarray(0, 80).indexOf(0);
      const stream = data.subarray(name + 2);
      if (name < 0 || data[name + 1] !== 0 || stream.length <= 6 || (stream[0]! & 15) !== 8) damaged();
      try {
        return { profile: inflateRawSync(stream.subarray(2, stream.length - 4), { maxOutputLength: MAXIMUM_PROFILE_BYTES }), grey };
      } catch { damaged(); }
    }
    at += length + 12;
  }
  return null;
}

function jpeg(file: Uint8Array): Embedded | null {
  let grey = false, total = 0;
  const parts: (Uint8Array | undefined)[] = [];
  for (let at = 2; file[at] === 255 && at + 1 < file.length;) {
    const marker = file[at + 1]!;
    if (marker === 255) { at++; continue; }
    if (marker === 1 || (marker >= 208 && marker <= 216)) { at += 2; continue; }
    if (marker === 217 || marker === 218 || at + 4 > file.length) break;
    const length = Math.max(2, view(file).getUint16(at + 2));
    if (at + 2 + length > file.length) break;
    const data = file.subarray(at + 4, at + 2 + length);
    if (marker >= 192 && marker <= 207 && ![196, 200, 204].includes(marker)) grey = data[5] === 1;
    if (marker === 226 && data.length >= 14 && ascii(data, 0, 12) === "ICC_PROFILE\0") {
      const index = data[12]!, count = data[13]!;
      if (index === 0 || index > count || (total !== 0 && total !== count)) damaged();
      total = count;
      parts[index - 1] = data.subarray(14);
    }
    at += 2 + length;
  }
  if (total === 0) return null;
  const all = Array.from({ length: total }, (_, i) => parts[i] ?? damaged());
  return { profile: Buffer.concat(all), grey };
}

function tiff(file: Uint8Array): Embedded | null {
  const little = file[0] === 73, data = view(file);
  const short = (at: number) => (at + 2 <= file.length ? data.getUint16(at, little) : undefined);
  const long = (at: number) => (at + 4 <= file.length ? data.getUint32(at, little) : undefined);
  const directory = long(4);
  if (directory === undefined) return null;
  let grey = false, place: [number, number] | undefined;
  for (let i = 0; i < (short(directory) ?? 0); i++) {
    const at = directory + 2 + i * 12;
    if (short(at) === 262) grey = (short(at + 8) ?? 2) <= 1;
    if (short(at) === 34675) place = [long(at + 4) ?? damaged(), long(at + 8) ?? damaged()];
  }
  if (!place) return null;
  if (place[0] > MAXIMUM_PROFILE_BYTES || place[0] + place[1] > file.length) damaged();
  return { profile: file.slice(place[1], place[1] + place[0]), grey };
}

function webp(file: Uint8Array): Embedded | null {
  for (let at = 12; at + 8 <= file.length;) {
    const length = view(file).getUint32(at + 4, true);
    if (ascii(file, at) === "ICCP") return at + 8 + length > file.length ? damaged() : { profile: file.slice(at + 8, at + 8 + length), grey: false };
    at += 8 + length + (length & 1);
  }
  return null;
}

type Curve = (x: number) => number;

function tag(profile: Uint8Array, name: string): Uint8Array | null {
  const data = view(profile);
  if (profile.length < 132 || data.getUint32(128) > 1024) damaged();
  for (let i = 0; i < data.getUint32(128); i++) {
    const at = 132 + i * 12;
    if (at + 12 > profile.length || ascii(profile, at) !== name) continue;
    const start = data.getUint32(at + 4), size = data.getUint32(at + 8);
    return start + size > profile.length ? damaged() : profile.subarray(start, start + size);
  }
  return null;
}

const fixed = (element: Uint8Array, at: number) => (at + 4 <= element.length ? view(element).getInt32(at) / 65536 : damaged());

function curve(element: Uint8Array): Curve {
  const clamp = (f: Curve): Curve => (x) => { const y = f(x); return Number.isFinite(y) ? Math.min(1, Math.max(0, y)) : 0; };
  if (ascii(element, 0) === "curv") {
    if (element.length < 12) damaged();
    const data = view(element), count = data.getUint32(8);
    if (12 + count * 2 > element.length) damaged();
    if (count === 0) return clamp((x) => x);
    if (count === 1) { const g = data.getUint16(12) / 256; return clamp((x) => x ** g); }
    const entry = (i: number) => data.getUint16(12 + i * 2) / 65535;
    return clamp((x) => {
      const position = x * (count - 1), low = Math.min(count - 1, Math.floor(position)), high = Math.min(count - 1, low + 1);
      return entry(low) + (entry(high) - entry(low)) * (position - low);
    });
  }
  if (ascii(element, 0) !== "para") return unsupported();
  const kind = view(element).getUint16(8), count = [1, 3, 4, 5, 7][kind] ?? unsupported();
  const [g = 0, a = 0, b = 0, c = 0, d = 0, e = 0, f = 0] = Array.from({ length: count }, (_, i) => fixed(element, 12 + i * 4));
  const power = (x: number) => Math.max(0, a * x + b) ** g;
  return clamp((x) => kind === 0 ? x ** g : kind === 1 ? (a * x + b >= 0 ? power(x) : 0) : kind === 2 ? (a * x + b >= 0 ? power(x) + c : c) : kind === 3 ? (x >= d ? power(x) : c * x) : (x >= d ? power(x) + e : c * x + f));
}

const decodeSrgb = (s: number) => (s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4);
const THRESHOLDS = Array.from({ length: 255 }, (_, k) => decodeSrgb((k + 0.5) / 255));
const encode = (linear: number) => {
  let low = 0, high = THRESHOLDS.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (THRESHOLDS[middle]! <= linear) low = middle + 1;
    else high = middle;
  }
  return low;
};

export type ColourTransform = (pixels: Uint8Array) => void;

export function colourTransform(profile: Uint8Array, greySource: boolean): ColourTransform | null {
  if (ascii(profile, 36) !== "acsp") damaged();
  if (["link", "abst", "nmcl"].includes(ascii(profile, 12))) unsupported();
  const space = ascii(profile, 16), grey = space === "GRAY" && greySource;
  if (!grey && !(space === "RGB " && !greySource)) unsupported();
  const linear = (grey ? ["kTRC", "kTRC", "kTRC"] : ["rTRC", "gTRC", "bTRC"]).map((name) => {
    const f = curve(tag(profile, name) ?? unsupported());
    return Float64Array.from({ length: 256 }, (_, v) => f(v / 255));
  });
  let matrix: number[][] = [];
  if (!grey) {
    if (ascii(profile, 20) !== "XYZ ") unsupported();
    const columns = ["rXYZ", "gXYZ", "bXYZ"].map((name) => {
      const element = tag(profile, name) ?? unsupported();
      if (ascii(element, 0) !== "XYZ ") damaged();
      return [fixed(element, 8), fixed(element, 12), fixed(element, 16)];
    });
    matrix = TO_SRGB.map((to) => columns.map((column) => to[0]! * column[0]! + to[1]! * column[1]! + to[2]! * column[2]!));
  }
  const convert = (r: number, g: number, b: number): number[] => {
    if (grey) return [encode(linear[0]![r]!), encode(linear[0]![r]!), encode(linear[0]![r]!)];
    const x = linear[0]![r]!, y = linear[1]![g]!, z = linear[2]![b]!;
    return matrix.map((row) => encode(row[0]! * x + row[1]! * y + row[2]! * z));
  };
  const near = (pixel: number[]) => convert(pixel[0]!, pixel[1]!, pixel[2]!).every((after, i) => Math.abs(after - pixel[i]!) <= 1);
  const identity = Array.from({ length: 256 }, (_, v) => [v, v, v]).every(near)
    && (grey || [64, 128, 192, 255].every((v) => [[v, 0, 0], [0, v, 0], [0, 0, v], [v, v, 0], [0, v, v], [v, 0, v]].every(near)));
  return identity ? null : (pixels) => {
    for (let at = 0; at < pixels.length; at += 4) pixels.set(convert(pixels[at]!, pixels[at + 1]!, pixels[at + 2]!), at);
  };
}

export function transformFor(file: Uint8Array): ColourTransform | null {
  const embedded = embeddedProfile(file);
  return embedded && colourTransform(embedded.profile, embedded.grey);
}
