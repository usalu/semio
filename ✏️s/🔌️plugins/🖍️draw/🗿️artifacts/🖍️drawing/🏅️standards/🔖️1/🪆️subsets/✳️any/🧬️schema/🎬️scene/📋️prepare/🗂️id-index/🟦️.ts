/** 🗂️ Node indices found by node id in constant expected time, in funded pages, grown and rehashed a chunk at a time. */
import { PAGE, PagedNodes, type Funded } from "../../🧱️paged-nodes/🟦️.ts";

export type IdStep = { kind: "ready" } | { kind: "moved" } | { kind: "grew" | "freed" | "needs"; bytes: number };

/** #️⃣️ Seeded FNV-1a over the UTF-8 bytes of an id, finished by an avalanche so that every seed bit reaches the slot. */
export const idHash = (seed: number, key: string): number => {
  let hash = new TextEncoder().encode(key).reduce((hash, byte) => Math.imul(hash ^ byte, 0x01000193) >>> 0, (0x811c9dc5 ^ seed) >>> 0);
  hash = Math.imul(hash ^ (hash >>> 16), 0x85ebca6b) >>> 0;
  hash = Math.imul(hash ^ (hash >>> 13), 0xc2b2ae35) >>> 0;
  return (hash ^ (hash >>> 16)) >>> 0;
};

const place = (table: PagedNodes, entry: bigint): void => {
  const mask = table.length - 1;
  let at = Number(entry >> 32n) & mask;
  while (table.get(at) !== 0n) at = (at + 1) & mask;
  table.set(at, entry);
};

/** 🗂️ Open addressing over `hash << 32 | index + 1` slots, at most half full. Ids are read through the caller. */
export class IdIndex {
  private table = new PagedNodes();
  private old = new PagedNodes();
  private next = new PagedNodes();
  private moved = 0;
  length = 0;

  /** 🌱️ An empty index whose slot order depends on `seed`; take one a document author cannot know, per job. */
  constructor(private readonly seed: number) {}

  get allocatedBytes(): number {
    return this.table.allocatedBytes + this.old.allocatedBytes + this.next.allocatedBytes;
  }

  private get moving(): boolean {
    return this.moved < this.old.length;
  }

  private get full(): boolean {
    return (this.length + 1) * 2 > this.table.length;
  }

  /** 🏃️ One bounded step towards room for one more id: a page allocated, `PAGE` slots rehashed or a page freed. */
  advance(granted: number): IdStep {
    if (this.moving) {
      const end = Math.min(this.old.length, this.moved + PAGE);
      for (let at = this.moved; at < end; at++) {
        const entry = this.old.get(at)!;
        if (entry !== 0n) place(this.table, entry);
      }
      this.moved = end;
      return { kind: "moved" };
    }
    const freed = this.old.release(granted);
    if ("needed" in freed) return { kind: "needs", bytes: freed.needed };
    if (freed.done > 0) return { kind: "freed", bytes: freed.done };
    if (!this.full) return { kind: "ready" };
    const target = Math.max(this.table.length * 2, PAGE);
    const grown = this.next.grow(granted);
    if ("needed" in grown) return { kind: "needs", bytes: grown.needed };
    while (this.next.push(0n));
    if (this.next.length >= target) {
      [this.old, this.table, this.next] = [this.table, this.next, new PagedNodes()];
      this.moved = 0;
    }
    return { kind: "grew", bytes: grown.done };
  }

  insert(key: string, index: number): boolean {
    if (this.moving || this.full) return false;
    place(this.table, (BigInt(idHash(this.seed, key)) << 32n) | BigInt(index + 1));
    this.length += 1;
    return true;
  }

  /** 🔎️ The lowest node index with `key` which `accept` admits. */
  find(key: string, id: (index: number) => string, accept: (index: number) => boolean = () => true): number | undefined {
    const table = this.moving ? this.old : this.table;
    if (table.length === 0) return undefined;
    const mask = table.length - 1, hash = idHash(this.seed, key);
    let best: number | undefined;
    for (let at = hash & mask; ; at = (at + 1) & mask) {
      const entry = table.get(at)!;
      if (entry === 0n) return best;
      if (Number(entry >> 32n) !== hash) continue;
      const index = Number(entry & 0xffffffffn) - 1;
      if ((best === undefined || index < best) && id(index) === key && accept(index)) best = index;
    }
  }

  release(granted: number): Funded {
    this.length = 0;
    this.moved = this.old.length;
    for (const table of [this.next, this.old, this.table]) {
      const freed = table.release(granted);
      if ("needed" in freed || freed.done > 0) return freed;
    }
    return { done: 0 };
  }
}
