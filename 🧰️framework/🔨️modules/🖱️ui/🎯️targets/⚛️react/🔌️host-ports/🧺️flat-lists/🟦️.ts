/** 🧺️ Growing lists, cell lists, pair numbering and radix order in flat typed arrays, for kernels that handle hundreds of thousands of small records. */

const NONE = -1;
const DIGIT_BITS = 11;
const DIGITS = 1 << DIGIT_BITS;

/** 📈️ A growing list of 32-bit integers. */
export class Ints {
  data: Int32Array;
  length = 0;

  constructor(capacity = 64) {
    this.data = new Int32Array(capacity);
  }

  push(value: number): number {
    if (this.length === this.data.length) {
      const larger = new Int32Array(Math.max(64, this.length * 2));
      larger.set(this.data);
      this.data = larger;
    }
    this.data[this.length] = value;
    return this.length++;
  }

  /** 🧹️ Drops the storage. */
  release() {
    this.data = new Int32Array(0);
    this.length = 0;
  }
}

/** 📏️ A growing list of double-precision numbers. */
export class Floats {
  data: Float64Array;
  length = 0;

  constructor(capacity = 64) {
    this.data = new Float64Array(capacity);
  }

  /** ➕️ Makes room for `count` more numbers, to be written to `data`, and returns the index of the first. */
  extend(count: number): number {
    const at = this.length;
    this.length += count;
    if (this.length > this.data.length) {
      const larger = new Float64Array(Math.max(64, this.length, this.data.length * 2));
      larger.set(this.data);
      this.data = larger;
    }
    return at;
  }

  /** 🧹️ Drops the storage. */
  release() {
    this.data = new Float64Array(0);
    this.length = 0;
  }
}

/** 🗃️ Lists of integers per grid cell in insertion order, linked through flat arrays. */
export class Cells {
  private readonly heads: Int32Array;
  private readonly tails: Int32Array;
  private readonly items = new Ints();
  private readonly links = new Ints();

  constructor(count: number) {
    this.heads = new Int32Array(count).fill(NONE);
    this.tails = new Int32Array(count).fill(NONE);
  }

  push(cell: number, item: number) {
    const at = this.items.push(item);
    this.links.push(NONE);
    if (this.heads[cell] === NONE) this.heads[cell] = at;
    else this.links.data[this.tails[cell]!] = at;
    this.tails[cell] = at;
  }

  get length(): number {
    return this.items.length;
  }

  first(cell: number): number {
    return this.heads[cell]!;
  }

  next(at: number): number {
    return this.links.data[at]!;
  }

  item(at: number): number {
    return this.items.data[at]!;
  }
}

/** 🔑️ Numbers pairs of integers in order of first appearance, see https://en.wikipedia.org/wiki/Open_addressing. */
export class Pairs {
  readonly first = new Ints();
  readonly second = new Ints();
  private slots = new Int32Array(32).fill(NONE);

  get length(): number {
    return this.first.length;
  }

  private slot(a: number, b: number): number {
    let hash = Math.imul(Math.imul(a, 0x9e3779b1) ^ b, 0x85ebca6b);
    hash ^= hash >>> 15;
    const mask = this.slots.length - 1;
    for (let at = hash & mask; ; at = (at + 1) & mask) {
      const id = this.slots[at]!;
      if (id === NONE || (this.first.data[id] === a && this.second.data[id] === b)) return at;
    }
  }

  /** 🔍️ The number of a pair, or -1. */
  find(a: number, b: number): number {
    return this.slots[this.slot(a, b)]!;
  }

  /** 🆕️ The number of a pair, or the complement of the number it has just been given. */
  add(a: number, b: number): number {
    const at = this.slot(a, b), known = this.slots[at]!;
    if (known !== NONE) return known;
    const id = this.first.push(a);
    this.second.push(b);
    this.slots[at] = id;
    if (2 * this.length > this.slots.length) {
      this.slots = new Int32Array(this.slots.length * 4).fill(NONE);
      for (let index = 0; index < this.length; index++) this.slots[this.slot(this.first.data[index]!, this.second.data[index]!)] = index;
    }
    return ~id;
  }

  release() {
    this.first.release();
    this.second.release();
    this.slots = new Int32Array(32).fill(NONE);
  }
}

/** 🗝️ One integer key of the records to order: the value at `offset` in every `stride` entries of `data`. */
export interface Key {
  readonly data: Int32Array;
  readonly stride: number;
  readonly offset: number;
}

/** 🎚️ Orders record numbers by several integer keys, the most significant one first; records with equal keys keep their order. See https://en.wikipedia.org/wiki/Radix_sort. */
export class Radix {
  private readonly count: number;
  private readonly keys: readonly Key[];
  order: Int32Array;
  private spare: Int32Array;
  private readonly buckets = new Int32Array(DIGITS);
  private lows: number[] = [];
  private spans: number[] = [];
  private key: number;
  private shift = 0;
  private stage: "range" | "count" | "place" = "range";
  private at = 0;

  constructor(count: number, keys: readonly Key[]) {
    this.count = count; this.keys = keys;
    this.order = new Int32Array(count);
    this.spare = new Int32Array(count);
    for (let record = 0; record < count; record++) this.order[record] = record;
    this.key = keys.length - 1;
  }

  /** 👟️ Handles at most `budget` records and answers whether `order` is complete. */
  step(budget: number): boolean {
    if (this.key < 0) return true;
    const { data, stride, offset } = this.keys[this.key]!, { order, spare, buckets, count, shift } = this;
    const end = Math.min(count, this.at + budget);
    if (this.stage === "range") {
      let low = this.at === 0 ? Infinity : this.lows[this.key]!, high = this.at === 0 ? -Infinity : this.spans[this.key]!;
      for (let record = this.at; record < end; record++) {
        const value = data[record * stride + offset]!;
        if (value < low) low = value;
        if (value > high) high = value;
      }
      this.lows[this.key] = low;
      this.spans[this.key] = high;
      this.at = end;
      if (end < count) return false;
      this.at = 0;
      this.spans[this.key] = high - low;
      if (high > low) this.stage = "count";
      else this.key--;
      return this.key < 0;
    }
    const low = this.lows[this.key]!;
    if (this.stage === "count") {
      for (let at = this.at; at < end; at++) buckets[((data[at * stride + offset]! - low) >>> shift) & (DIGITS - 1)]!++;
      this.at = end;
      if (end < count) return false;
      for (let digit = 0, total = 0; digit < DIGITS; digit++) {
        const size = buckets[digit]!;
        buckets[digit] = total;
        total += size;
      }
      this.at = 0;
      this.stage = "place";
      return false;
    }
    for (let at = this.at; at < end; at++) {
      const record = order[at]!;
      spare[buckets[((data[record * stride + offset]! - low) >>> shift) & (DIGITS - 1)]!++] = record;
    }
    this.at = end;
    if (end < count) return false;
    this.order = spare;
    this.spare = order;
    buckets.fill(0);
    this.at = 0;
    this.shift += DIGIT_BITS;
    this.stage = "count";
    if (this.shift >= 32 || this.spans[this.key]! >>> this.shift === 0) {
      this.shift = 0;
      this.stage = "range";
      this.key--;
    }
    return this.key < 0;
  }
}
