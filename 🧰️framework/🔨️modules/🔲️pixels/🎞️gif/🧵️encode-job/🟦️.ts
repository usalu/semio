/**
 * ✍️ GIF writing as resumable work: variable-width LZW and the single-frame GIF89a file; twin of the Rust crate.
 * <https://www.w3.org/Graphics/GIF/spec-gif89a.txt>
 */
import { PAGE_BYTES, Pages } from "../../📄️pages/🟦️.ts";
import { GIF_MAXIMUM_PIXELS, GIF_MAXIMUM_TURN, type GifIndexedImage } from "../🎨️quantize/🟦️.ts";

export type GifEncodeRefusal = "extent" | "indexLength" | "palette" | "index";
export interface GifEncodeProgress { readonly completed: number; readonly total: number; readonly done: boolean; readonly cancelled: boolean }

export class GifEncodeError extends RangeError {
  readonly refusal: GifEncodeRefusal;
  constructor(refusal: GifEncodeRefusal) {
    super(refusal);
    this.refusal = refusal;
  }
}

/**
 * 🧬️ Resumable GIF LZW over one index array: clear and end codes, widths up to 12 bits, table reset when full.
 * The width grows one entry later than a decoder's, because the encoder learns each string one symbol earlier.
 */
export class GifLzwEncoder {
  private readonly minimum: number;
  private readonly dictionary = new Map<number, number>();
  private held = 0;
  private bits = 0;
  private codeSize: number;
  private nextCode: number;
  private current = -1;
  private fresh = false;
  private started = false;

  /** 🌱️ `minimumCodeSize` is 2 to 8 and every index is below `1 << minimumCodeSize`. */
  constructor(minimumCodeSize: number) {
    this.minimum = minimumCodeSize;
    this.codeSize = minimumCodeSize + 1;
    this.nextCode = (1 << minimumCodeSize) + 2;
  }

  private write(code: number, emit: (byte: number) => void): void {
    this.held |= code << this.bits;
    this.bits += this.codeSize;
    while (this.bits >= 8) {
      emit(this.held & 255);
      this.held >>>= 8;
      this.bits -= 8;
    }
  }

  private grow(): void {
    if (this.nextCode > 1 << this.codeSize && this.codeSize < 12) this.codeSize++;
  }

  private start(emit: (byte: number) => void): void {
    if (!this.started) this.write(1 << this.minimum, emit);
    this.started = true;
  }

  /** ▶️ Consumes the next indices of the stream and emits the finished code bytes. */
  feed(indices: Uint8Array, emit: (byte: number) => void): void {
    this.start(emit);
    const clear = 1 << this.minimum;
    for (let i = 0; i < indices.length; i++) {
      const symbol = indices[i]!;
      if (this.current < 0) {
        this.current = symbol;
        continue;
      }
      const key = (this.current << 8) | symbol;
      const known = this.dictionary.get(key);
      if (known !== undefined) {
        this.current = known;
        continue;
      }
      this.write(this.current, emit);
      this.fresh = true;
      this.dictionary.set(key, this.nextCode++);
      this.grow();
      if (this.nextCode >= 4096) {
        this.write(clear, emit);
        this.dictionary.clear();
        this.codeSize = this.minimum + 1;
        this.nextCode = clear + 2;
        this.fresh = false;
      }
      this.current = symbol;
    }
  }

  /** 🏁️ Emits the last code, the end code and the partial byte. */
  finish(emit: (byte: number) => void): void {
    this.start(emit);
    if (this.current >= 0) this.write(this.current, emit);
    if (this.fresh) {
      this.nextCode++;
      this.grow();
    }
    this.write((1 << this.minimum) + 1, emit);
    if (this.bits > 0) emit(this.held & 255);
    this.dictionary.clear();
  }
}

/** 🧬️ The whole LZW code stream of `indices` in one call, without sub-block framing. */
export function lzwEncode(indices: Uint8Array, minimumCodeSize: number): Uint8Array {
  const out: number[] = [];
  const emit = (byte: number) => void out.push(byte);
  const lzw = new GifLzwEncoder(minimumCodeSize);
  lzw.feed(indices, emit);
  lzw.finish(emit);
  return Uint8Array.from(out);
}

/** 🧮️ The largest size in bytes of every buffer a writer job holds; its dictionary is a map of at most 4096 entries. */
export const GIF_WRITE_BUFFERS = { page: PAGE_BYTES, subBlock: 255, palette: 256 * 3 } as const;

/**
 * 📤️ Resumable single-frame file. Work is counted in pixels. It consumes the image's index pages, releasing each when encoded, and its file leaves
 * page by page: `takePage` may be called at any time, so only the pages not yet taken are held, besides a 4096-entry dictionary.
 */
export class GifEncodeJob {
  private readonly indices: Pages<Uint8Array>;
  private readonly total: number;
  private readonly entries: number;
  private readonly lzw: GifLzwEncoder;
  private readonly file = new Pages(Uint8Array);
  private readonly block = new Uint8Array(255);
  private filled = 0;
  private at = 0;
  private readonly trash: ArrayBufferView[] = [];
  private finished = false;
  private cancelled = false;

  constructor(image: GifIndexedImage) {
    const { width, height, palette, indices, transparentIndex } = image;
    if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > 65535 || height > 65535 || width * height > GIF_MAXIMUM_PIXELS) throw new GifEncodeError("extent");
    if (indices.length !== width * height) throw new GifEncodeError("indexLength");
    this.entries = palette.length / 3;
    if (!Number.isInteger(this.entries) || this.entries < 1 || this.entries > 256) throw new GifEncodeError("palette");
    if (transparentIndex !== null && transparentIndex >= this.entries) throw new GifEncodeError("index");
    this.indices = indices;
    this.total = indices.length;
    let size = 0;
    while (1 << (size + 1) < this.entries) size++;
    const minimum = Math.max(2, size + 1);
    this.lzw = new GifLzwEncoder(minimum);
    for (const byte of [71, 73, 70, 56, 57, 97, width & 255, width >> 8, height & 255, height >> 8, 0x80 | size, 0, 0]) this.file.push(byte);
    for (let i = 0; i < (1 << (size + 1)) * 3; i++) this.file.push(palette[i] ?? 0);
    for (const byte of [0x21, 0xf9, 4, transparentIndex === null ? 0 : 1, 0, 0, transparentIndex ?? 0, 0, 0x2c, 0, 0, 0, 0, width & 255, width >> 8, height & 255, height >> 8, 0, minimum]) this.file.push(byte);
  }

  /** 🛑️ Stops the job; further `advance` calls release one page each until `released`. */
  cancel(): void {
    this.cancelled = true;
    this.indices.discard(this.trash);
    this.file.discard(this.trash);
  }

  released(): boolean { return this.trash.length === 0; }

  progress(): GifEncodeProgress {
    return { completed: this.at, total: this.total, done: this.finished && !this.trash.length && !this.cancelled, cancelled: this.cancelled };
  }

  /** 📤️ The next page of the file, at most 1 MiB: a full one while encoding, any remaining one once done; else `null`. */
  takePage(): Uint8Array | null {
    if (this.cancelled || (!this.progress().done && this.file.held.length < 2)) return null;
    return this.file.popFront();
  }

  /** 🧱️ Buffers one code stream byte and writes each full sub-block of 255. */
  private data(byte: number): void {
    this.block[this.filled++] = byte;
    if (this.filled === 255) this.flush();
  }

  private flush(): void {
    if (!this.filled) return;
    this.file.push(this.filled);
    for (let i = 0; i < this.filled; i++) this.file.push(this.block[i]!);
    this.filled = 0;
  }

  advance(maximum: number): GifEncodeProgress {
    if (this.trash.length) {
      this.trash.pop();
      return this.progress();
    }
    if (this.cancelled || this.finished || maximum <= 0) return this.progress();
    const emit = (byte: number) => this.data(byte);
    const page = this.indices.held[0]!, offset = this.at & this.indices.mask;
    const chunk = page.subarray(offset, offset + Math.min(maximum, GIF_MAXIMUM_TURN, this.total - this.at));
    for (let i = 0; i < chunk.length; i++) if (chunk[i]! >= this.entries) throw new GifEncodeError("index");
    this.lzw.feed(chunk, emit);
    this.at += chunk.length;
    if ((this.at & this.indices.mask) === 0 || this.at === this.total) this.trash.push(this.indices.popFront()!);
    if (this.at === this.total) {
      this.lzw.finish(emit);
      this.flush();
      this.file.push(0);
      this.file.push(0x3b);
      this.finished = true;
    }
    return this.progress();
  }
}

/** 🎞️ Encodes in one call and consumes the image's indices; callers that must stay responsive drive [`GifEncodeJob`] instead. */
export function encodeGif(image: GifIndexedImage): Uint8Array {
  const job = new GifEncodeJob(image);
  const pages: Uint8Array[] = [];
  const drain = () => {
    for (let page = job.takePage(); page; page = job.takePage()) pages.push(page);
  };
  while (!job.advance(GIF_MAXIMUM_TURN).done) drain();
  drain();
  const file = new Uint8Array(pages.reduce((sum, page) => sum + page.length, 0));
  pages.reduce((at, page) => (file.set(page, at), at + page.length), 0);
  return file;
}
