/** 🧱️ Growable per-node storage in fixed pages, which allocates only what a caller grants and reports every byte. */

/** 📄️ Entries of one page. */
export const PAGE = 256;
const FIRST_DIRECTORY = 8;
/** 📇️ Bytes of one directory entry on a 32-bit guest; a 64-bit host holds twice as many. */
export const DIRECTORY_ENTRY_BYTES = 8;

/** 📏️ A granted allocation or release: the bytes it moved, or the bytes it needs. */
export type Funded = { done: number } | { needed: number };

/** 📚️ A table of numbers in pages of `PAGE` entries; only `grow` allocates and only `release` frees. */
export class PagedNodes {
  private pages: BigUint64Array[] = [];
  private directory = 0;
  length = 0;

  constructor(private readonly entryBytes: number = DIRECTORY_ENTRY_BYTES) {}

  get capacity(): number {
    return this.pages.length * PAGE;
  }

  get allocatedBytes(): number {
    return this.pages.reduce((sum, page) => sum + page.byteLength, 0) + this.directory * this.entryBytes;
  }

  private directoryGrowth(): number {
    return this.pages.length < this.directory ? 0 : Math.max(this.directory * 2, FIRST_DIRECTORY);
  }

  get nextGrowthBytes(): number {
    return PAGE * BigUint64Array.BYTES_PER_ELEMENT + this.directoryGrowth() * this.entryBytes;
  }

  grow(granted: number): Funded {
    const needed = this.nextGrowthBytes;
    if (granted < needed) return { needed };
    this.directory = this.directoryGrowth() || this.directory;
    this.pages.push(new BigUint64Array(PAGE));
    return { done: needed };
  }

  push(value: bigint): boolean {
    if (this.length === this.capacity) return false;
    this.pages[Math.floor(this.length / PAGE)]![this.length % PAGE] = value;
    this.length += 1;
    return true;
  }

  get(at: number): bigint | undefined {
    return at < this.length ? this.pages[Math.floor(at / PAGE)]![at % PAGE] : undefined;
  }

  set(at: number, value: bigint): boolean {
    if (at >= this.length) return false;
    this.pages[Math.floor(at / PAGE)]![at % PAGE] = value;
    return true;
  }

  release(granted: number): Funded {
    const needed = this.pages.length === 0 ? this.directory * this.entryBytes : PAGE * BigUint64Array.BYTES_PER_ELEMENT;
    if (granted < needed) return { needed };
    if (this.pages.pop() !== undefined) this.length = Math.min(this.length, this.capacity);
    else this.directory = 0;
    return { done: needed };
  }
}

/** 🔲️ A growable bit set on paged words; bits outside the capacity read as unset. */
export class PagedBits {
  private words = new PagedNodes();

  get capacity(): number {
    return this.words.capacity * 64;
  }

  get allocatedBytes(): number {
    return this.words.allocatedBytes;
  }

  grow(granted: number): Funded {
    const result = this.words.grow(granted);
    if ("done" in result) while (this.words.push(0n));
    return result;
  }

  release(granted: number): Funded {
    return this.words.release(granted);
  }

  contains(at: number): boolean {
    const word = this.words.get(Math.floor(at / 64));
    return word !== undefined && ((word >> BigInt(at % 64)) & 1n) === 1n;
  }

  insert(at: number): boolean {
    const index = Math.floor(at / 64), word = this.words.get(index);
    return word !== undefined && this.words.set(index, word | (1n << BigInt(at % 64)));
  }

  remove(at: number): void {
    const index = Math.floor(at / 64), word = this.words.get(index);
    if (word !== undefined) this.words.set(index, word & ~(1n << BigInt(at % 64)));
  }
}
