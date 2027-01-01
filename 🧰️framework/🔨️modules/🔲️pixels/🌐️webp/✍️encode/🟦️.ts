/** 🌐️ Lossless WebP (VP8L in RIFF) writer for straight RGBA8 as a resumable job: colour indexing with pixel bundling or subtract-green with a block predictor, LZ77, colour cache and canonical prefix codes; twin of the Rust module. Rows arrive in bands, every image-sized array and the file are paged. <https://www.rfc-editor.org/rfc/rfc9649.html> */
import { PAGE_BYTES, Pages } from "../../📄️pages/🟦️.ts";

export const WEBP_MAXIMUM_SIDE = 16_384;
export const WEBP_MAXIMUM_PIXELS = 16_777_216;
/** 🎞️ Most bytes one `pushRows` band holds. */
export const WEBP_MAXIMUM_BAND_BYTES = PAGE_BYTES;
/** ⏱️ Most pixels one `advance` call works through. */
export const WEBP_MAXIMUM_TURN = 65_536;

const BLOCK_BITS = 4;
const HASH_BITS = 16;
const WINDOW = 1 << 18;
const CHAIN = 64;
const MINIMUM_MATCH = 4;
const MAXIMUM_MATCH = 4096;
const CACHE_CHOICES = [0, 4, 7, 10] as const;
const MAXIMUM_BLOCKS = Math.ceil(WEBP_MAXIMUM_PIXELS / (1 << (2 * BLOCK_BITS))) + 2 * Math.ceil(WEBP_MAXIMUM_SIDE / (1 << BLOCK_BITS));
const LENGTH_ORDER = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] as const;
const PLANE: readonly (readonly [number, number])[] = [
  [0, 1], [1, 0], [1, 1], [-1, 1], [0, 2], [2, 0], [1, 2], [-1, 2], [2, 1], [-2, 1], [2, 2], [-2, 2], [0, 3], [3, 0], [1, 3], [-1, 3], [3, 1], [-3, 1], [2, 3], [-2, 3], [3, 2], [-3, 2], [0, 4], [4, 0], [1, 4], [-1, 4], [4, 1], [-4, 1], [3, 3], [-3, 3],
  [2, 4], [-2, 4], [4, 2], [-4, 2], [0, 5], [3, 4], [-3, 4], [4, 3], [-4, 3], [5, 0], [1, 5], [-1, 5], [5, 1], [-5, 1], [2, 5], [-2, 5], [5, 2], [-5, 2], [4, 4], [-4, 4], [3, 5], [-3, 5], [5, 3], [-5, 3], [0, 6], [6, 0], [1, 6], [-1, 6], [6, 1], [-6, 1],
  [2, 6], [-2, 6], [6, 2], [-6, 2], [4, 5], [-4, 5], [5, 4], [-5, 4], [3, 6], [-3, 6], [6, 3], [-6, 3], [0, 7], [7, 0], [1, 7], [-1, 7], [5, 5], [-5, 5], [7, 1], [-7, 1], [4, 6], [-4, 6], [6, 4], [-6, 4], [2, 7], [-2, 7], [7, 2], [-7, 2], [3, 7], [-3, 7],
  [7, 3], [-7, 3], [5, 6], [-5, 6], [6, 5], [-6, 5], [8, 0], [4, 7], [-4, 7], [7, 4], [-7, 4], [8, 1], [8, 2], [6, 6], [-6, 6], [8, 3], [5, 7], [-5, 7], [7, 5], [-7, 5], [8, 4], [6, 7], [-6, 7], [7, 6], [-7, 6], [8, 5], [7, 7], [-7, 7], [8, 6], [8, 7],
];

/** 🎚️ `auto` keeps the smallest of the three pipelines; `palette` falls back to `none` above 256 colours. */
export type WebpTransform = "auto" | "palette" | "predictor" | "none";
export type WebpRefusal = "extent" | "band";
export interface WebpEncodeProgress { readonly completed: number; readonly total: number; readonly done: boolean; readonly cancelled: boolean }

/** 🗃️ Least-significant-bit-first output into pages, filling the last one directly. */
class BitWriter {
  readonly bytes = new Pages(Uint8Array);
  private page = new Uint8Array(0);
  private fill = 0;
  private held = 0;
  private count = 0;
  put(value: number, bits: number): void {
    this.held |= value << this.count;
    this.count += bits;
    while (this.count >= 8) {
      this.byte(this.held & 255);
      this.held >>>= 8;
      this.count -= 8;
    }
  }
  private byte(value: number): void {
    if (this.fill === this.page.length) {
      this.bytes.push(value);
      this.page = this.bytes.held[this.bytes.held.length - 1]!;
      this.fill = 1;
      return;
    }
    this.page[this.fill++] = value;
    this.bytes.length++;
  }
  bitLength(): number { return this.bytes.length * 8 + this.count; }
  finish(): void {
    if (this.count > 0) this.byte(this.held & 255);
    this.held = 0;
    this.count = 0;
  }
}

/** 🧮️ Counts the bits a writer would have taken. */
class BitCounter extends BitWriter {
  private total = 0;
  override put(_: number, bits: number): void { this.total += bits; }
  override bitLength(): number { return this.total; }
}

/** 🌳️ Huffman code lengths no longer than `limit`: frequencies are halved until the tree is shallow enough. */
export function codeLengths(frequencies: ArrayLike<number>, limit: number): Uint8Array {
  const lengths = new Uint8Array(frequencies.length);
  const used: number[] = [];
  for (let symbol = 0; symbol < frequencies.length; symbol++) if (frequencies[symbol]! > 0) used.push(symbol);
  if (used.length === 1) lengths[used[0]!] = 1;
  if (used.length < 2) return lengths;
  const weights = used.map(symbol => frequencies[symbol]!);
  for (;;) {
    const order = used.map((_, index) => index).sort((a, b) => weights[a]! - weights[b]! || a - b);
    const count = order.length;
    const node = new Array<number>(count * 2 - 1);
    const parent = new Int32Array(count * 2 - 1);
    for (let i = 0; i < count; i++) node[i] = weights[order[i]!]!;
    let leaf = 0, inner = count;
    for (let next = count; next < count * 2 - 1; next++) {
      const take = () => (leaf < count && (inner >= next || node[leaf]! <= node[inner]!) ? leaf++ : inner++);
      const first = take(), second = take();
      node[next] = node[first]! + node[second]!;
      parent[first] = next;
      parent[second] = next;
    }
    const depth = new Int32Array(count * 2 - 1);
    let deepest = 0;
    for (let i = count * 2 - 3; i >= 0; i--) depth[i] = depth[parent[i]!]! + 1;
    for (let i = 0; i < count; i++) {
      lengths[used[order[i]!]!] = depth[i]!;
      deepest = Math.max(deepest, depth[i]!);
    }
    if (deepest <= limit) return lengths;
    for (let i = 0; i < count; i++) weights[i] = (weights[i]! + 1) >> 1;
  }
}

interface Code { readonly bits: Uint16Array; readonly lengths: Uint8Array }

function canonical(lengths: Uint8Array): Code {
  const counts = new Array<number>(16).fill(0);
  for (const length of lengths) if (length) counts[length]!++;
  const next = new Array<number>(16).fill(0);
  for (let length = 1, code = 0; length < 16; length++) {
    code = (code + counts[length - 1]!) << 1;
    next[length] = code;
  }
  const bits = new Uint16Array(lengths.length);
  for (let symbol = 0; symbol < lengths.length; symbol++) {
    const length = lengths[symbol]!;
    if (!length) continue;
    const code = next[length]!++;
    let reversed = 0;
    for (let bit = 0; bit < length; bit++) reversed |= ((code >> bit) & 1) << (length - 1 - bit);
    bits[symbol] = reversed;
  }
  return { bits, lengths };
}

/** ✉️ Writes one prefix code description and returns the code the data uses; a lone symbol costs no data bits. */
function writeCode(writer: BitWriter, frequencies: ArrayLike<number>): Code {
  const used: number[] = [];
  for (let symbol = 0; symbol < frequencies.length; symbol++) if (frequencies[symbol]! > 0) used.push(symbol);
  if (used.length === 0) used.push(0);
  const size = frequencies.length;
  if (used.length <= 2 && used[used.length - 1]! < 256) {
    writer.put(1, 1);
    writer.put(used.length - 1, 1);
    const wide = used[0]! > 1 ? 1 : 0;
    writer.put(wide, 1);
    writer.put(used[0]!, wide ? 8 : 1);
    const lengths = new Uint8Array(size);
    if (used.length === 2) {
      writer.put(used[1]!, 8);
      lengths[used[0]!] = 1;
      lengths[used[1]!] = 1;
    }
    return canonical(lengths);
  }
  const lengths = codeLengths(frequencies, 15);
  const tokens: number[] = [];
  const symbols = new Array<number>(19).fill(0);
  const emit = (symbol: number, extra: number, bits: number) => {
    tokens.push(symbol, extra, bits);
    symbols[symbol]!++;
  };
  for (let at = 0, previous = 8; at < size; ) {
    const value = lengths[at]!;
    let run = 1;
    while (at + run < size && lengths[at + run] === value) run++;
    at += run;
    if (value === 0) {
      while (run >= 11) {
        const step = Math.min(run, 138);
        emit(18, step - 11, 7);
        run -= step;
      }
      if (run >= 3) {
        emit(17, run - 3, 3);
        run = 0;
      }
    } else {
      if (value !== previous) {
        emit(value, 0, 0);
        previous = value;
        run--;
      }
      while (run >= 3) {
        const step = Math.min(run, 6);
        emit(16, step - 3, 2);
        run -= step;
      }
    }
    for (; run > 0; run--) emit(value, 0, 0);
  }
  const header = codeLengths(symbols, 7);
  let count = 19;
  while (count > 4 && header[LENGTH_ORDER[count - 1]!] === 0) count--;
  writer.put(0, 1);
  writer.put(count - 4, 4);
  for (let i = 0; i < count; i++) writer.put(header[LENGTH_ORDER[i]!]!, 3);
  writer.put(0, 1);
  const lone = symbols.filter(Boolean).length === 1;
  const code = canonical(header);
  for (let i = 0; i < tokens.length; i += 3) {
    const symbol = tokens[i]!;
    if (!lone) writer.put(code.bits[symbol]!, code.lengths[symbol]!);
    if (tokens[i + 2]) writer.put(tokens[i + 1]!, tokens[i + 2]!);
  }
  return used.length === 1 ? canonical(new Uint8Array(size)) : canonical(lengths);
}

/** 🔢️ The prefix symbol of a length or distance code, its extra bit count and the extra value. */
function prefix(value: number): readonly [number, number, number] {
  if (value <= 4) return [value - 1, 0, 0];
  const rest = value - 1;
  const high = 31 - Math.clz32(rest);
  const extra = high - 1;
  return [2 * high + ((rest >> extra) & 1), extra, rest & ((1 << extra) - 1)];
}

interface Histogram { readonly cacheBits: number; readonly cache: Uint32Array; readonly tables: readonly [Uint32Array, Uint32Array, Uint32Array, Uint32Array, Uint32Array]; extra: number }

function histogram(cacheBits: number): Histogram {
  const cache = cacheBits ? 1 << cacheBits : 0;
  return { cacheBits, cache: new Uint32Array(cache), tables: [new Uint32Array(280 + cache), new Uint32Array(256), new Uint32Array(256), new Uint32Array(256), new Uint32Array(40)], extra: 0 };
}

const slot = (pixel: number, cacheBits: number) => Math.imul(0x1e35a7bd, pixel) >>> (32 - cacheBits);

function countLiteral(into: Histogram, pixel: number): void {
  const [green, red, blue, alpha] = into.tables;
  if (into.cacheBits) {
    const index = slot(pixel, into.cacheBits);
    if (into.cache[index] === pixel) {
      green[280 + index]!++;
      return;
    }
    into.cache[index] = pixel;
  }
  green[(pixel >>> 8) & 255]!++;
  red[(pixel >>> 16) & 255]!++;
  blue[pixel & 255]!++;
  alpha[pixel >>> 24]!++;
}

/** 🔭️ One lazy LZ77 pass with hash chains over paged pixels, repeatable: the same pixels and width give the same tokens. */
class Matcher {
  at = 0;
  /** 📏️ Distance of the last step's copy. */
  distance = 0;
  private readonly head = new Int32Array(1 << HASH_BITS);
  private previous = new Int32Array(0);
  private pages: Uint32Array[] = [];
  private size = 0;
  width = 1;

  /** 🔁️ Starts a pass; the chain ring is allocated by the first one and reused, being sized for the largest pass. */
  start(pixels: Pages<Uint32Array>, width: number, window: number): void {
    if (!this.previous.length) this.previous = new Int32Array(window);
    this.pages = pixels.held;
    this.size = pixels.length;
    this.width = width;
    this.at = 0;
    this.head.fill(-1);
  }

  /** 🧺️ Hands the fixed tables to the trash. */
  discard(trash: ArrayBufferView[]): void {
    if (this.previous.length) trash.push(this.previous);
    this.previous = new Int32Array(0);
  }

  private pixel(at: number): number { return this.pages[at >>> 18]![at & 0x3ffff]!; }

  private hash(at: number): number {
    const next = at + 1 < this.size ? this.pixel(at + 1) : 0;
    return (Math.imul(this.pixel(at), 0x9e3779b1 | 0) ^ Math.imul(next, 0x85ebca6b | 0)) >>> (32 - HASH_BITS);
  }

  private insert(at: number): void {
    const key = this.hash(at);
    this.previous[at % this.previous.length] = this.head[key]!;
    this.head[key] = at;
  }

  private length(from: number, at: number, limit: number): number {
    if (this.pixel(from) !== this.pixel(at)) return 0;
    let length = 0;
    while (length < limit) {
      const a = from + length, b = at + length;
      const left = this.pages[a >>> 18]!, right = this.pages[b >>> 18]!;
      let i = a & 0x3ffff, j = b & 0x3ffff;
      const count = Math.min(limit - length, left.length - i, right.length - j);
      const end = i + count;
      while (i < end && left[i] === right[j]) {
        i++;
        j++;
      }
      length += i - (a & 0x3ffff);
      if (i < end) break;
    }
    return length;
  }

  private find(at: number): number {
    const limit = Math.min(MAXIMUM_MATCH, this.size - at);
    let best = 0, distance = 0;
    for (let side = 0; side < 2; side++) {
      const near = side ? this.width : 1;
      if (near > at) continue;
      const length = this.length(at - near, at, limit);
      if (length > best) {
        best = length;
        distance = near;
      }
    }
    for (let from = this.head[this.hash(at)]!, tries = 0; from >= 0 && at - from < this.previous.length && tries < CHAIN && best < limit; tries++) {
      if (this.pixel(from + best) === this.pixel(at + best)) {
        const length = this.length(from, at, limit);
        if (length > best) {
          best = length;
          distance = at - from;
        }
      }
      const before = this.previous[from % this.previous.length]!;
      if (before >= from) break;
      from = before;
    }
    this.distance = distance;
    return best;
  }

  /** ▶️ The pixels the next token covers: 1 for a literal, else a copy at `distance`. */
  step(): number {
    const at = this.at;
    let best = this.find(at);
    const distance = this.distance;
    this.insert(at);
    if (best >= MINIMUM_MATCH && at + 1 < this.size && this.find(at + 1) > best + 1) best = 0;
    const taken = best >= MINIMUM_MATCH ? best : 1;
    for (let i = at + 1; i < at + taken; i++) this.insert(i);
    this.distance = distance;
    this.at += taken;
    return taken;
  }
}

const channels = (a: number, b: number, combine: (a: number, b: number) => number) =>
  (combine(a >>> 24, b >>> 24) * 0x1000000 + (combine((a >>> 16) & 255, (b >>> 16) & 255) << 16) + (combine((a >>> 8) & 255, (b >>> 8) & 255) << 8) + combine(a & 255, b & 255)) >>> 0;
const average = (a: number, b: number) => (((a & b) >>> 0) + (((a ^ b) & 0xfefefefe) >>> 1)) >>> 0;
const clamp = (value: number) => (value < 0 ? 0 : value > 255 ? 255 : value);
const distanceTo = (a: number, b: number) => Math.abs((a >>> 24) - (b >>> 24)) + Math.abs(((a >>> 16) & 255) - ((b >>> 16) & 255)) + Math.abs(((a >>> 8) & 255) - ((b >>> 8) & 255)) + Math.abs((a & 255) - (b & 255));
const difference = (a: number, b: number) => ((((a | 0x00ff00ff) - (b & 0xff00ff00)) & 0xff00ff00) | (((a | 0xff00ff00) - (b & 0x00ff00ff)) & 0x00ff00ff)) >>> 0;

/** 🔮️ The fourteen VP8L predictors over the pixel's left, top, top-right and top-left neighbours. */
function predict(mode: number, left: number, top: number, right: number, corner: number): number {
  switch (mode) {
    case 0: return 0xff000000;
    case 1: return left;
    case 2: return top;
    case 3: return right;
    case 4: return corner;
    case 5: return average(average(left, right), top);
    case 6: return average(left, corner);
    case 7: return average(left, top);
    case 8: return average(corner, top);
    case 9: return average(top, right);
    case 10: return average(average(left, corner), average(top, right));
    case 11: return distanceTo(top, corner) < distanceTo(left, corner) ? left : top;
    case 12: {
      let out = 0;
      for (let shift = 0; shift < 32; shift += 8) out += clamp(((left >>> shift) & 255) + ((top >>> shift) & 255) - ((corner >>> shift) & 255)) * 2 ** shift;
      return out;
    }
    default: {
      const half = average(left, top);
      return channels(half, corner, (a, b) => clamp(a + Math.trunc((a - b) / 2)));
    }
  }
}

export class WebpEncodeError extends RangeError {
  readonly refusal: WebpRefusal;
  constructor(refusal: WebpRefusal) {
    super(refusal);
    this.refusal = refusal;
  }
}

interface Choice { readonly kind: Kind; readonly width: number; readonly counts: Histogram; readonly bits: number }

/** 🧮️ The largest size in bytes of every buffer a job holds; image-sized arrays are pages. */
export const WEBP_BUFFERS = {
  page: PAGE_BYTES,
  band: WEBP_MAXIMUM_BAND_BYTES,
  matchRing: WINDOW * 4,
  matchHeads: (1 << HASH_BITS) * 4,
  predictorModes: MAXIMUM_BLOCKS,
  modeImage: MAXIMUM_BLOCKS * 4,
  greenHistogram: (280 + (1 << CACHE_CHOICES[3])) * 4,
  colourCache: (1 << CACHE_CHOICES[3]) * 4,
  palette: 256 * 4,
} as const;

type Phase = "receive" | "plan" | "index" | "birth" | "predict" | "match" | "weigh" | "head" | "emit" | "release" | "done";

const LINE = (1 << BLOCK_BITS) + 2;

/**
 * 📤️ Resumable encoder of one `width` x `height` RGBA8 image: push the rows in bands, then advance until done and take the file page by page.
 * Work is counted in pixels per pass. Working memory is at most 12 bytes per pixel plus 2 MiB plus the file, in pages of at most 1 MiB:
 * one `advance` releases at most one page and works through at most 65536 pixels.
 */
export class WebpEncodeJob {
  private phase: Phase = "receive";
  private at = 0;
  private rows = 0;
  private completed = 0;
  private readonly total: number;
  private readonly width: number;
  private readonly height: number;
  private readonly transform: WebpTransform;
  private queue: Kind[] = [];
  private kind: Kind = "none";
  private colours: Set<number> | null = null;
  private palette: Uint32Array | null = null;
  private readonly green: Pages<Uint32Array>;
  private residual: Pages<Uint32Array> | null = null;
  private indexed: Pages<Uint32Array> | null = null;
  private modes: Uint8Array | null = null;
  private readonly lines = new Uint32Array(LINE * ((1 << BLOCK_BITS) + 1));
  private opaque = true;
  private matcher: Matcher | null = null;
  private trials: Histogram[] = [];
  /** 🧾️ The tokens of the last pipeline's pass, kept so that writing it needs no second match when it wins. */
  private tokens: Pages<Uint32Array> | null = null;
  private token = 0;
  private winner: { readonly bits: number; readonly counts: Histogram } | null = null;
  private best: Choice | null = null;
  private writer = new BitWriter();
  private codes: Code[] = [];
  private cache = new Uint32Array(0);
  private readonly trash: ArrayBufferView[] = [];
  private finished = false;
  private cancelled = false;

  constructor(width: number, height: number, options: { readonly transform?: WebpTransform } = {}) {
    if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > WEBP_MAXIMUM_SIDE || height > WEBP_MAXIMUM_SIDE || width * height > WEBP_MAXIMUM_PIXELS) throw new WebpEncodeError("extent");
    this.width = width;
    this.height = height;
    this.transform = options.transform ?? "auto";
    if (this.transform === "auto" || this.transform === "palette") this.colours = new Set();
    this.green = new Pages(Uint32Array, width * height);
    this.total = width * height * { auto: 7, palette: 5, predictor: 4, none: 3 }[this.transform];
  }

  /** 🛑️ Stops the job; further `advance` calls release one page each until `released`. */
  cancel(): void {
    this.cancelled = true;
    this.colours = null;
    this.palette = this.modes = null;
    this.green.discard(this.trash);
    this.residual?.discard(this.trash);
    this.indexed?.discard(this.trash);
    this.matcher?.discard(this.trash);
    this.writer.bytes.discard(this.trash);
    this.tokens?.discard(this.trash);
    this.residual = this.indexed = this.tokens = this.matcher = this.best = this.winner = null;
    this.trials = [];
  }

  released(): boolean { return this.trash.length === 0; }

  progress(): WebpEncodeProgress {
    return { completed: this.completed, total: this.total, done: this.phase === "done" && !this.cancelled, cancelled: this.cancelled };
  }

  /** 🧾️ Rows received so far; the job waits for all of them. */
  receivedRows(): number { return this.rows; }

  /**
   * 📥️ Copies the next packed RGBA8 rows into the job. A band holds at most 1 MiB, starts at `receivedRows()` and, unless it ends the image,
   * holds a multiple of eight rows. It allocates at most one page.
   */
  pushRows(band: Uint8Array, firstRow: number): void {
    const stride = this.width * 4, rows = band.length / stride;
    if (this.cancelled || this.phase !== "receive" || firstRow !== this.rows || !Number.isInteger(rows) || rows < 1 || band.length > WEBP_MAXIMUM_BAND_BYTES || firstRow + rows > this.height || (rows % 8 !== 0 && firstRow + rows !== this.height)) throw new WebpEncodeError("band");
    const green = this.green, start = firstRow * this.width;
    for (let i = 0, at = start; i < band.length; i += 4, at++) {
      if ((at & green.mask) === 0) green.grow();
      const g = band[i + 1]!, a = band[i + 3]!;
      if (a !== 255) this.opaque = false;
      const pixel = (a * 0x1000000 + (((band[i]! - g) & 255) << 16) + (g << 8) + ((band[i + 2]! - g) & 255)) >>> 0;
      green.held[at >>> green.shift]![at & green.mask] = pixel;
      if (this.colours && this.colours.add(pixel).size > 256) this.colours = null;
    }
    this.rows += rows;
    this.completed += rows * this.width;
    if (this.rows === this.height) this.phase = "plan";
  }

  /** ▶️ Releases one page, births one page, or performs about `maximum` (at most 65536) pixels of work; one predictor block or match may overshoot. */
  advance(maximum: number): WebpEncodeProgress {
    if (this.trash.length) {
      this.trash.pop();
      if (!this.trash.length && this.phase === "release") this.complete();
      return this.progress();
    }
    const budget = Math.min(maximum, WEBP_MAXIMUM_TURN);
    for (let spent = 0; !this.cancelled && spent < budget; ) {
      const before = this.phase as Phase;
      if (before === "receive" || before === "done" || before === "release") break;
      const units = this.step(budget - spent);
      spent += units;
      this.completed = Math.min(this.total - 1, this.completed + units);
      if (this.trash.length || before === "birth") break;
    }
    if ((this.phase as Phase) === "release" && !this.trash.length) this.complete();
    return this.progress();
  }

  private complete(): void {
    this.phase = "done";
    this.completed = this.total;
  }

  /** 📏️ Bytes already written into private pages, before the finished file is exposed. */
  bufferedLength(): number { return this.writer.bytes.length; }

  /** 🔢️ Bytes of the finished file; 0 until done. */
  outputLength(): number { return this.finished ? this.writer.bytes.length : 0; }

  /** 📤️ Hands over the next page of the finished file, at most 1 MiB; `null` before the end and after the last page. */
  takePage(): Uint8Array | null { return this.phase === "done" && !this.cancelled ? this.writer.bytes.popFront() : null; }

  private step(budget: number): number {
    switch (this.phase) {
      case "plan": return this.plan();
      case "index": return this.index(budget);
      case "birth": return this.birth();
      case "predict": return this.predictBlock();
      case "match": return this.measure(budget);
      case "weigh": return this.weigh();
      case "head": return this.head();
      default: return this.emit(budget);
    }
  }

  private bundleBits(): number {
    const count = this.palette!.length;
    return count <= 2 ? 3 : count <= 4 ? 2 : count <= 16 ? 1 : 0;
  }

  private bundledWidth(): number { return Math.ceil(this.width / (1 << this.bundleBits())); }

  /** 🗺️ The pipelines to be measured, in order, and the sorted palette when the colours fit. */
  private plan(): number {
    if (this.colours) {
      const originals = [...this.colours].map(pixel => {
        const g = (pixel >>> 8) & 255;
        return ((pixel & 0xff00ff00) | ((((pixel >>> 16) + g) & 255) << 16) | ((pixel + g) & 255)) >>> 0;
      });
      this.palette = Uint32Array.from(originals).sort();
      this.colours = null;
      this.indexed = new Pages(Uint32Array, this.bundledWidth() * this.height);
      this.queue.push("palette");
    }
    if (this.transform === "auto" || this.transform === "predictor") this.queue.push("predictor");
    if (this.transform === "auto" || this.transform === "none" || this.queue.length === 0) this.queue.push("none");
    this.matcher = new Matcher();
    this.begin();
    return 1;
  }

  /** 🚪️ Opens the next pipeline: its pixels are born first. */
  private begin(): void {
    this.kind = this.queue.shift()!;
    this.at = 0;
    if (this.kind === "none") this.match(this.green, this.width);
    else {
      if (this.kind === "predictor") {
        this.residual = new Pages(Uint32Array, this.green.length);
        this.modes = new Uint8Array(this.blocks(this.width) * this.blocks(this.height));
      }
      this.phase = "birth";
    }
  }

  private birth(): number {
    const pages = this.kind === "palette" ? this.indexed! : this.residual!;
    if (pages.grow()) this.phase = this.kind === "palette" ? "index" : "predict";
    return 1;
  }

  private index(budget: number): number {
    const green = this.green, indexed = this.indexed!, width = this.width, across = this.bundledWidth();
    const bits = this.bundleBits(), depth = 8 >> bits, mask = (1 << bits) - 1;
    const slots = new Map<number, number>();
    this.palette!.forEach((colour, index) => {
      const g = (colour >>> 8) & 255;
      slots.set(((colour & 0xff00ff00) | ((((colour >>> 16) - g) & 255) << 16) | ((colour - g) & 255)) >>> 0, index);
    });
    const from = this.at, to = Math.min(green.length, from + budget);
    for (let i = from; i < to; i++) {
      const x = i % width, at = ((i - x) / width) * across + (x >> bits);
      indexed.set(at, ((indexed.get(at) | 0xff000000) | (slots.get(green.get(i))! << (8 + (x & mask) * depth))) >>> 0);
    }
    this.at = to;
    if (to === green.length) this.match(indexed, across);
    return to - from;
  }

  private blocks(side: number): number { return Math.ceil(side / (1 << BLOCK_BITS)); }

  /** 🧱️ Chooses one block's mode on a copy of its rows and their left, top and top-right neighbours. */
  private predictBlock(): number {
    const green = this.green, width = this.width, across = this.blocks(width), lines = this.lines;
    const left = (this.at % across) << BLOCK_BITS, top = Math.floor(this.at / across) << BLOCK_BITS;
    const right = Math.min(width, left + (1 << BLOCK_BITS)), bottom = Math.min(this.height, top + (1 << BLOCK_BITS));
    for (let y = Math.max(0, top - 1); y < bottom; y++) green.read(y * width + left - 1, lines.subarray((y - top + 1) * LINE, (y - top + 2) * LINE));
    let chosen = 0, least = Infinity;
    for (let mode = 0; mode < 14; mode++) {
      let cost = 0;
      for (let y = Math.max(1, top); y < bottom && cost < least; y++) {
        const line = (y - top + 1) * LINE - left + 1;
        for (let x = Math.max(1, left); x < right; x++) {
          const at = line + x;
          const error = difference(lines[at]!, predict(mode, lines[at - 1]!, lines[at - LINE]!, lines[at - LINE + 1]!, lines[at - LINE - 1]!));
          for (let shift = 0; shift < 32; shift += 8) {
            const value = (error >>> shift) & 255;
            cost += value < 128 ? value : 256 - value;
          }
        }
      }
      if (cost < least) {
        least = cost;
        chosen = mode;
      }
    }
    this.modes![this.at] = chosen;
    for (let y = top; y < bottom; y++) {
      const line = (y - top + 1) * LINE - left + 1;
      for (let x = left; x < right; x++) {
        const at = line + x;
        const guess = y === 0 ? (x === 0 ? 0xff000000 : lines[at - 1]!) : x === 0 ? lines[at - LINE]! : predict(chosen, lines[at - 1]!, lines[at - LINE]!, lines[at - LINE + 1]!, lines[at - LINE - 1]!);
        this.residual!.set(y * width + x, difference(lines[at]!, guess));
      }
    }
    if (++this.at === this.modes!.length) this.match(this.residual!, width);
    return (right - left) * (bottom - top);
  }

  private pixelsOf(kind: Kind): Pages<Uint32Array> {
    return kind === "palette" ? this.indexed! : kind === "predictor" ? this.residual! : this.green;
  }

  private match(pixels: Pages<Uint32Array>, width: number): void {
    this.matcher!.start(pixels, width, Math.min(WINDOW, this.green.length));
    this.trials = CACHE_CHOICES.map(histogram);
    this.tokens = this.queue.length ? null : new Pages(Uint32Array, pixels.length);
    this.token = 0;
    this.phase = "match";
  }

  /** 📊️ One match pass that only counts symbols, once per colour cache choice. */
  private measure(budget: number): number {
    const pixels = this.pixelsOf(this.kind), matcher = this.matcher!;
    const map = planeCodes(matcher.width);
    let units = 0;
    while (matcher.at < pixels.length && units < budget) {
      const from = matcher.at, length = matcher.step();
      units += length;
      if (this.tokens) {
        const token = this.token++;
        if ((token & this.tokens.mask) === 0) this.tokens.grow();
        this.tokens.held[token >>> this.tokens.shift]![token & this.tokens.mask] = length === 1 ? 0 : (length << 19) | matcher.distance;
      }
      if (length === 1) {
        const pixel = pixels.held[from >>> 18]![from & 0x3ffff]!;
        for (const trial of this.trials) countLiteral(trial, pixel);
        continue;
      }
      const [lengthSymbol, lengthBits] = prefix(length);
      const [distanceSymbol, distanceBits] = prefix(map.get(matcher.distance) ?? matcher.distance + 120);
      for (const trial of this.trials) {
        trial.tables[0][256 + lengthSymbol]!++;
        trial.tables[4][distanceSymbol]!++;
        trial.extra += lengthBits + distanceBits;
        if (trial.cacheBits) for (let i = from; i < from + length; i++) {
          const pixel = pixels.held[i >>> 18]![i & 0x3ffff]!;
          trial.cache[slot(pixel, trial.cacheBits)] = pixel;
        }
      }
    }
    if (matcher.at === pixels.length) this.phase = "weigh";
    return units;
  }

  /** ⚖️ Sizes the file of one cache choice per step, then keeps the pipeline if it beats the best so far and drops the loser's pixels. */
  private weigh(): number {
    const counts = this.trials.shift()!;
    const scratch = new BitCounter();
    this.transforms(scratch, this.kind);
    let bits = counts.extra + (counts.cacheBits ? 4 : 0);
    for (const table of counts.tables) {
      const code = writeCode(scratch, table);
      for (let symbol = 0; symbol < table.length; symbol++) bits += table[symbol]! * code.lengths[symbol]!;
    }
    bits += scratch.bitLength();
    if (!this.winner || bits < this.winner.bits) this.winner = { bits, counts };
    if (this.trials.length) return 1;
    const winner = this.winner;
    this.winner = null;
    let loser: Kind | null = this.kind;
    if (!this.best || winner.bits < this.best.bits) {
      loser = this.best?.kind ?? null;
      this.best = { kind: this.kind, width: this.matcher!.width, counts: winner.counts, bits: winner.bits };
    }
    if (loser === this.kind) this.tokens?.discard(this.trash);
    if (loser === this.kind) this.tokens = null;
    if (loser === "palette") this.indexed?.discard(this.trash);
    if (loser === "predictor") this.residual?.discard(this.trash);
    if (this.queue.length) this.begin();
    else this.phase = "head";
    return 1;
  }

  /** 🧾️ The transform list of one pipeline, with the palette or the predictor modes as literal-only images. */
  private transforms(writer: BitWriter, kind: Kind): void {
    writer.put(1, 1);
    if (kind === "palette") {
      const palette = this.palette!;
      writer.put(3, 2);
      writer.put(palette.length - 1, 8);
      literalImage(writer, palette.map((colour, index) => difference(colour, index ? palette[index - 1]! : 0)));
    } else {
      writer.put(2, 2);
      if (kind === "predictor") {
        writer.put(1, 1);
        writer.put(0, 2);
        writer.put(BLOCK_BITS - 2, 3);
        literalImage(writer, Uint32Array.from(this.modes!, mode => (0xff000000 | (mode << 8)) >>> 0));
      }
    }
    writer.put(0, 1);
  }

  private head(): number {
    const best = this.best!, writer = this.writer;
    for (let i = 0; i < 20; i++) writer.put(0, 8);
    writer.put(0x2f, 8);
    writer.put(this.width - 1, 14);
    writer.put(this.height - 1, 14);
    writer.put(this.opaque ? 0 : 1, 1);
    writer.put(0, 3);
    this.transforms(writer, best.kind);
    const { cacheBits } = best.counts;
    writer.put(cacheBits ? 1 : 0, 1);
    if (cacheBits) writer.put(cacheBits, 4);
    writer.put(0, 1);
    this.codes = best.counts.tables.map(table => writeCode(writer, table));
    this.cache = new Uint32Array(cacheBits ? 1 << cacheBits : 0);
    this.modes = this.palette = null;
    if (!this.tokens) this.matcher!.start(this.pixelsOf(best.kind), best.width, Math.min(WINDOW, this.green.length));
    this.at = this.token = 0;
    if (best.kind !== "none") this.green.discard(this.trash);
    this.phase = "emit";
    return 1;
  }

  private symbol(table: number, symbol: number): void {
    const code = this.codes[table]!;
    this.writer.put(code.bits[symbol]!, code.lengths[symbol]!);
  }

  /** ✍️ Writes the winner's tokens, taken from the kept pass or from a repeated match. */
  private emit(budget: number): number {
    const { kind, counts } = this.best!;
    const pixels = this.pixelsOf(kind), matcher = this.matcher!;
    const map = planeCodes(this.best!.width);
    const writer = this.writer, cacheBits = counts.cacheBits;
    let units = 0;
    while (this.at < pixels.length && units < budget) {
      const from = this.at;
      let length: number, distance: number;
      if (this.tokens) {
        const at = this.token++;
        const token = this.tokens.held[at >>> 18]![at & 0x3ffff]!;
        length = token >>> 19 || 1;
        distance = token & (WINDOW - 1);
      } else {
        length = matcher.step();
        distance = matcher.distance;
      }
      this.at += length;
      units += length;
      if (length === 1) {
        const pixel = pixels.held[from >>> 18]![from & 0x3ffff]!;
        if (cacheBits) {
          const index = slot(pixel, cacheBits);
          if (this.cache[index] === pixel) {
            this.symbol(0, 280 + index);
            continue;
          }
          this.cache[index] = pixel;
        }
        this.symbol(0, (pixel >>> 8) & 255);
        this.symbol(1, (pixel >>> 16) & 255);
        this.symbol(2, pixel & 255);
        this.symbol(3, pixel >>> 24);
        continue;
      }
      const [lengthSymbol, lengthBits, lengthExtra] = prefix(length);
      const [distanceSymbol, distanceBits, distanceExtra] = prefix(map.get(distance) ?? distance + 120);
      this.symbol(0, 256 + lengthSymbol);
      writer.put(lengthExtra, lengthBits);
      this.symbol(4, distanceSymbol);
      writer.put(distanceExtra, distanceBits);
      if (cacheBits) for (let i = from; i < from + length; i++) {
        const pixel = pixels.held[i >>> 18]![i & 0x3ffff]!;
        this.cache[slot(pixel, cacheBits)] = pixel;
      }
    }
    if (this.at === pixels.length) this.finish();
    return units;
  }

  private finish(): void {
    this.writer.finish();
    const file = this.writer.bytes, payload = file.length - 20;
    if (payload & 1) file.push(0);
    const word = (at: number, value: number) => {
      for (let i = 0; i < 4; i++) file.set(at + i, (value >>> (8 * i)) & 255);
    };
    [82, 73, 70, 70].forEach((byte, i) => file.set(i, byte));
    word(4, file.length - 8);
    [87, 69, 66, 80, 86, 80, 56, 76].forEach((byte, i) => file.set(8 + i, byte));
    word(16, payload);
    this.finished = true;
    this.green.discard(this.trash);
    this.residual?.discard(this.trash);
    this.indexed?.discard(this.trash);
    this.matcher!.discard(this.trash);
    this.tokens?.discard(this.trash);
    this.tokens = this.matcher = this.best = null;
    this.phase = "release";
  }
}

/** 🧱️ An image without cache or back references, as transform data is stored. */
function literalImage(writer: BitWriter, pixels: Uint32Array): void {
  writer.put(0, 1);
  const counts = histogram(0);
  for (const pixel of pixels) countLiteral(counts, pixel);
  const codes = counts.tables.map(table => writeCode(writer, table));
  for (const pixel of pixels) {
    for (const [table, symbol] of [[0, (pixel >>> 8) & 255], [1, (pixel >>> 16) & 255], [2, pixel & 255], [3, pixel >>> 24]] as const) writer.put(codes[table]!.bits[symbol]!, codes[table]!.lengths[symbol]!);
  }
}

const planes = new Map<number, ReadonlyMap<number, number>>();

/** 🧭️ The smallest of the 120 two-dimensional distance codes standing for each nearby pixel distance. */
function planeCodes(width: number): ReadonlyMap<number, number> {
  let map = planes.get(width);
  if (!map) {
    const next = new Map<number, number>();
    PLANE.forEach(([x, y], index) => {
      const distance = Math.max(1, x + y * width);
      if (!next.has(distance)) next.set(distance, index + 1);
    });
    planes.clear();
    planes.set(width, (map = next));
  }
  return map;
}

/** 🌐️ Encodes in one call; callers that must stay responsive drive [`WebpEncodeJob`] instead. */
export function encodeWebp(rgba: Uint8Array, width: number, height: number, options: { readonly transform?: WebpTransform } = {}): Uint8Array {
  const job = new WebpEncodeJob(width, height, options);
  if (rgba.length !== width * height * 4) throw new WebpEncodeError("band");
  const rows = Math.max(8, Math.floor(WEBP_MAXIMUM_BAND_BYTES / (width * 4)) & ~7);
  for (let row = 0; row < height; row += rows) job.pushRows(rgba.subarray(row * width * 4, Math.min(height, row + rows) * width * 4), row);
  while (!job.advance(WEBP_MAXIMUM_TURN).done) {}
  const file = new Uint8Array(job.outputLength());
  for (let at = 0, page = job.takePage(); page; page = job.takePage()) {
    file.set(page, at);
    at += page.length;
  }
  return file;
}
