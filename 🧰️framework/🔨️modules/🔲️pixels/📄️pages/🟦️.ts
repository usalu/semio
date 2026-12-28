/** 📄️ Image-sized arrays held in pages of at most one mebibyte; pages are born and leave one at a time. Twin of the Rust crate. */

export const PAGE_BYTES = 1 << 20;

type Sample = Uint8Array | Uint32Array;

/** 📚️ A paged array of bytes or 32-bit words. Hot loops index `held[at >>> shift][at & mask]` while no page was taken. */
export class Pages<A extends Sample> {
  readonly held: A[] = [];
  readonly shift: number;
  readonly mask: number;
  readonly items: number;
  length: number;
  private gone = 0;
  private backed = 0;
  private readonly kind: new (length: number) => A;

  /** 🌱️ `length` zero samples without any page yet (`grow` births them), or an empty array that `push` extends. */
  constructor(kind: { new (length: number): A; readonly BYTES_PER_ELEMENT: number }, length = 0) {
    this.kind = kind;
    this.items = PAGE_BYTES / kind.BYTES_PER_ELEMENT;
    this.shift = 31 - Math.clz32(this.items);
    this.mask = this.items - 1;
    this.length = length;
  }

  /** 🎟️ Bytes the next `grow` allocates. */
  demand(): number {
    return Math.max(0, Math.min(this.items, this.length - this.backed)) * (PAGE_BYTES / this.items);
  }

  /** ➕️ Births the next page and reports whether every sample has one. */
  grow(): boolean {
    const missing = Math.min(this.items, this.length - this.backed);
    if (missing > 0) {
      this.held.push(new this.kind(missing));
      this.backed += this.items;
    }
    return this.backed >= this.length;
  }

  /** ➕️ Appends one sample, allocating a whole page when the last one is full. */
  push(value: number): void {
    if (this.length === this.backed) {
      this.held.push(new this.kind(this.items));
      this.backed += this.items;
    }
    this.held[(this.length >>> this.shift) - this.gone]![this.length & this.mask] = value;
    this.length++;
  }

  get(at: number): number { return this.held[(at >>> this.shift) - this.gone]![at & this.mask]!; }

  set(at: number, value: number): void { this.held[(at >>> this.shift) - this.gone]![at & this.mask] = value; }

  /** 📖️ Copies the samples from `from` into `into`; positions outside the array read as zero. Only while no page was taken. */
  read(from: number, into: A): void {
    const skipped = Math.min(into.length, Math.max(0, -from));
    const end = Math.max(skipped, Math.min(into.length, this.length - from));
    into.fill(0, 0, skipped);
    into.fill(0, end);
    for (let done = skipped; done < end; ) {
      const at = from + done, offset = at & this.mask;
      const count = Math.min(end - done, this.items - offset);
      into.set(this.held[at >>> this.shift]!.subarray(offset, offset + count), done);
      done += count;
    }
  }

  /** 📤️ Takes the first page still held, cut to its used length. */
  popFront(): A | null {
    const page = this.held.shift();
    if (!page) return null;
    const used = this.length - this.gone * this.items;
    this.gone++;
    return (used < page.length ? page.subarray(0, used) : page) as A;
  }

  /** 🧺️ Moves every held page into `trash` without releasing any of them. */
  discard(trash: Sample[]): void {
    trash.push(...this.held.splice(0));
    this.length = this.backed = this.gone = 0;
  }

  /** 🧷️ All held samples in one array, for callers outside a bounded turn. */
  toArray(): A {
    const first = this.gone * this.items;
    const all = new this.kind(Math.max(0, this.length - first));
    this.held.forEach((page, index) => all.set(page.subarray(0, Math.min(page.length, all.length - index * this.items)), index * this.items));
    return all;
  }

  static from<A extends Sample>(kind: { new (length: number): A; readonly BYTES_PER_ELEMENT: number }, values: ArrayLike<number>): Pages<A> {
    const pages = new Pages<A>(kind);
    for (let i = 0; i < values.length; i++) pages.push(values[i]!);
    return pages;
  }
}
