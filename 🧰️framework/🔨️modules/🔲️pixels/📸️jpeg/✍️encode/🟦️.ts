/**
 * 📸️ Banded baseline JPEG encoding (JFIF, 4:4:4); twin of the Rust module, whose single-precision arithmetic it reproduces so both write the same bytes.
 * <https://www.w3.org/Graphics/JPEG/itu-t81.pdf> <https://www.w3.org/Graphics/JPEG/jfif3.pdf>
 */

export const JPEG_MAXIMUM_SIDE = 16_384;

const UNITS_PER_CALL = 16;
const LUMA_QUANT = [16,11,10,16,24,40,51,61,12,12,14,19,26,58,60,55,14,13,16,24,40,57,69,56,14,17,22,29,51,87,80,62,18,22,37,56,68,109,103,77,24,35,55,64,81,104,113,92,49,64,78,87,103,121,120,101,72,92,95,98,112,100,103,99] as const;
const CHROMA_QUANT = [17,18,24,47,99,99,99,99,18,21,26,66,99,99,99,99,24,26,56,99,99,99,99,99,47,66,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99] as const;
const ZIGZAG = [0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63] as const;
const DC_BITS = [[0,1,5,1,1,1,1,1,1,0,0,0,0,0,0,0],[0,3,1,1,1,1,1,1,1,1,1,0,0,0,0,0]] as const;
const DC_VALUES = [0,1,2,3,4,5,6,7,8,9,10,11] as const;
const AC_BITS = [[0,2,1,3,3,2,4,3,5,5,4,4,0,0,1,0x7d],[0,2,1,2,4,4,3,4,7,5,4,4,0,1,2,0x77]] as const;
const LUMA_AC_VALUES = [0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,0x22,0x71,0x14,0x32,0x81,0x91,0xa1,0x08,0x23,0x42,0xb1,0xc1,0x15,0x52,0xd1,0xf0,0x24,0x33,0x62,0x72,0x82,0x09,0x0a,0x16,0x17,0x18,0x19,0x1a,0x25,0x26,0x27,0x28,0x29,0x2a,0x34,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x83,0x84,0x85,0x86,0x87,0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe1,0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf1,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa] as const;
const CHROMA_AC_VALUES = [0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91,0xa1,0xb1,0xc1,0x09,0x23,0x33,0x52,0xf0,0x15,0x62,0x72,0xd1,0x0a,0x16,0x24,0x34,0xe1,0x25,0xf1,0x17,0x18,0x19,0x1a,0x26,0x27,0x28,0x29,0x2a,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x82,0x83,0x84,0x85,0x86,0x87,0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa] as const;

export type JpegRefusal = "jpeg-extent" | "jpeg-quality" | "jpeg-band-alignment";

export class JpegEncodeError extends RangeError {
  readonly refusal: JpegRefusal;
  constructor(refusal: JpegRefusal) {
    super(refusal);
    this.refusal = refusal;
  }
}

/** 🌳️ Canonical Huffman code and length of every symbol. */
type Codes = ReadonlyArray<readonly [number, number]>;

function codes(bits: readonly number[], values: readonly number[]): Codes {
  const table = Array.from({ length: 256 }, (): readonly [number, number] => [0, 0]);
  let code = 0, next = 0;
  bits.forEach((count, index) => {
    for (let taken = 0; taken < count && next < values.length; taken++) table[values[next++]!] = [code++, index + 1];
    code <<= 1;
  });
  return table;
}

const f = Math.fround;
const WEIGHTS = [
  [f(0.299), f(0.587), f(0.114)],
  [f(-0.168736), f(-0.331264), f(0.5)],
  [f(0.5), f(-0.418688), f(-0.081312)],
] as const;
const rounded = (value: number) => (value < 0 ? -Math.floor(0.5 - value) : Math.floor(value + 0.5));
const size = (value: number) => 32 - Math.clz32(Math.abs(value));

/** 📤️ Incremental JPEG writer of one `width` x `height` RGBA8 image; the caller drains the bytes it appends. */
export class JpegRowEncoder {
  private unit = 0;
  private started = false;
  private readonly predictors = [0, 0, 0];
  private accumulator = 0;
  private pending = 0;
  private readonly quant: readonly Uint8Array[];
  private readonly dc: readonly Codes[];
  private readonly ac: readonly Codes[];
  private readonly basis: readonly Float32Array[];
  private readonly width: number;
  private readonly height: number;
  private readonly background: readonly [number, number, number];

  /** 🎚️ `quality` is the libjpeg scale 1..=100; transparent pixels are composited over the opaque `background`. */
  constructor(width: number, height: number, quality: number, background: readonly [number, number, number]) {
    if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > JPEG_MAXIMUM_SIDE || height > JPEG_MAXIMUM_SIDE) throw new JpegEncodeError("jpeg-extent");
    if (!Number.isInteger(quality) || quality < 1 || quality > 100) throw new JpegEncodeError("jpeg-quality");
    this.width = width;
    this.height = height;
    this.background = background;
    const scale = quality < 50 ? Math.floor(5000 / quality) : 200 - 2 * quality;
    this.quant = [LUMA_QUANT, CHROMA_QUANT].map(base => Uint8Array.from(base, value => Math.max(1, Math.min(255, Math.floor((value * scale + 50) / 100)))));
    this.basis = Array.from({ length: 8 }, (_, u) => Float32Array.from({ length: 8 }, (_, x) => {
      const half = f((u === 0 ? f(Math.SQRT1_2) : 1) * 0.5);
      return f(half * f(Math.cos(f(f((2 * x + 1) * u * f(Math.PI)) / 16))));
    }));
    this.dc = DC_BITS.map(bits => codes(bits, DC_VALUES));
    this.ac = [codes(AC_BITS[0], LUMA_AC_VALUES), codes(AC_BITS[1], CHROMA_AC_VALUES)];
  }

  private units(): number { return Math.ceil(this.width / 8) * Math.ceil(this.height / 8); }

  done(): boolean { return this.unit === this.units(); }

  /** 🔢️ Units encoded and units of the whole image. */
  progress(): readonly [number, number] { return [this.unit, this.units()]; }

  /**
   * 🧱️ Appends the header and at most sixteen units (plus the end marker after the last one) from `band`, the packed RGBA rows starting at `firstRow`,
   * and returns the RGBA bytes those units span; zero means the next unit lies outside the band. A band starts on a multiple of eight and holds whole unit rows unless it ends the image.
   */
  encode(band: Uint8Array, firstRow: number, output: number[]): number {
    const stride = this.width * 4, end = firstRow + Math.floor(band.length / stride);
    if (firstRow % 8 !== 0 || (end < this.height && end % 8 !== 0)) throw new JpegEncodeError("jpeg-band-alignment");
    const columns = Math.ceil(this.width / 8);
    const planes = [new Float32Array(64), new Float32Array(64), new Float32Array(64)];
    let count = 0;
    for (; count < UNITS_PER_CALL && !this.done(); count++) {
      const x = (this.unit % columns) * 8, y = Math.floor(this.unit / columns) * 8;
      if (y < firstRow || y >= end) break;
      if (!this.started) {
        this.header(output);
        this.started = true;
      }
      for (let row = 0; row < 8; row++) {
        const line = (Math.min(y + row, this.height - 1) - firstRow) * stride;
        for (let column = 0; column < 8; column++) {
          const at = line + Math.min(x + column, this.width - 1) * 4, alpha = band[at + 3]!;
          const colour = this.background.map((under, channel) => Math.floor((band[at + channel]! * alpha + under * (255 - alpha) + 127) / 255));
          WEIGHTS.forEach((weights, plane) => {
            const sum = f(f(f(weights[0] * colour[0]!) + f(weights[1] * colour[1]!)) + f(weights[2] * colour[2]!));
            planes[plane]![row * 8 + column] = plane === 0 ? f(sum - 128) : sum;
          });
        }
      }
      planes.forEach((plane, component) => this.block(component, plane, output));
      this.unit++;
    }
    if (count !== 0 && this.done()) {
      if (this.pending !== 0) {
        const fill = 8 - this.pending;
        this.bits((1 << fill) - 1, fill, output);
      }
      output.push(0xff, 0xd9);
    }
    return count * 256;
  }

  private header(output: number[]): void {
    output.push(0xff, 0xd8, 0xff, 0xe0, 0, 16, 74, 70, 73, 70, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0);
    this.quant.forEach((table, id) => output.push(0xff, 0xdb, 0, 67, id, ...ZIGZAG.map(at => table[at]!)));
    output.push(0xff, 0xc0, 0, 17, 8, this.height >> 8, this.height & 255, this.width >> 8, this.width & 255, 3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1);
    const tables = [[0x00, DC_BITS[0], DC_VALUES], [0x10, AC_BITS[0], LUMA_AC_VALUES], [0x01, DC_BITS[1], DC_VALUES], [0x11, AC_BITS[1], CHROMA_AC_VALUES]] as const;
    for (const [kind, bits, values] of tables) output.push(0xff, 0xc4, (19 + values.length) >> 8, (19 + values.length) & 255, kind, ...bits, ...values);
    output.push(0xff, 0xda, 0, 12, 3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0);
  }

  private bits(value: number, length: number, output: number[]): void {
    this.accumulator = (this.accumulator << length) | value;
    this.pending += length;
    while (this.pending >= 8) {
      this.pending -= 8;
      const byte = (this.accumulator >>> this.pending) & 255;
      output.push(byte);
      if (byte === 0xff) output.push(0);
    }
    this.accumulator &= (1 << this.pending) - 1;
  }

  private value(code: readonly [number, number], value: number, length: number, output: number[]): void {
    this.bits(code[0], code[1], output);
    if (length !== 0) this.bits((value < 0 ? value - 1 : value) & ((1 << length) - 1), length, output);
  }

  private block(component: number, samples: Float32Array, output: number[]): void {
    const table = component === 0 ? 0 : 1;
    const rows = new Float32Array(64);
    for (let y = 0; y < 8; y++) {
      for (let u = 0; u < 8; u++) {
        let sum = 0;
        for (let x = 0; x < 8; x++) sum = f(sum + f(samples[y * 8 + x]! * this.basis[u]![x]!));
        rows[y * 8 + u] = sum;
      }
    }
    const coefficients = new Int32Array(64);
    for (let v = 0; v < 8; v++) {
      for (let u = 0; u < 8; u++) {
        let sum = 0;
        for (let y = 0; y < 8; y++) sum = f(sum + f(rows[y * 8 + u]! * this.basis[v]![y]!));
        coefficients[v * 8 + u] = rounded(f(sum / this.quant[table]![v * 8 + u]!));
      }
    }
    const difference = coefficients[0]! - this.predictors[component]!;
    this.predictors[component] = coefficients[0]!;
    this.value(this.dc[table]![size(difference)]!, difference, size(difference), output);
    let run = 0;
    for (let i = 1; i < 64; i++) {
      const value = Math.max(-1023, Math.min(1023, coefficients[ZIGZAG[i]!]!));
      if (value === 0) {
        run++;
        continue;
      }
      for (; run > 15; run -= 16) this.value(this.ac[table]![0xf0]!, 0, 0, output);
      this.value(this.ac[table]![(run << 4) | size(value)]!, value, size(value), output);
      run = 0;
    }
    if (run !== 0) this.value(this.ac[table]![0]!, 0, 0, output);
  }
}

/** 🖼️ Encodes a whole image in one call; callers that must stay responsive drive [`JpegRowEncoder`] themselves. */
export function encodeJpeg(rgba: Uint8Array, width: number, height: number, quality: number, background: readonly [number, number, number]): Uint8Array {
  const encoder = new JpegRowEncoder(width, height, quality, background);
  const output: number[] = [];
  while (!encoder.done()) encoder.encode(rgba, 0, output);
  return Uint8Array.from(output);
}
