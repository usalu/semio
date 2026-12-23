/** 🧩️ The order in which a large drawing is painted: canvas tiles with their nodes in paint order, the visible tiles
 * first, produced a bounded step at a time, and tiles with an unchanged key reused. */

export const WIDE_TILES = 64;

export type Box = readonly [number, number, number, number];
export type TileItem = { bounds: Box; key: number };
export type Tile = { at: [number, number]; members: number[]; key: bigint; visible: boolean; reused: boolean };
export type TileStep = { kind: "working" } | { kind: "tile"; tile: Tile } | { kind: "done" };

const name = (x: number, y: number) => `${x}:${y}`;

/** 🗓️ A resumable schedule over one list of items. */
export class TileSchedule {
  private bins = new Map<string, { at: [number, number]; members: number[] }>();
  private wide: number[] = [];
  private order: [number, number][] = [];
  private binned = 0;
  private emitted = 0;
  private ordered = false;

  /** 🌱️ A schedule of square tiles of `size` document units for `viewport`, against the tiles of the last picture. */
  constructor(private readonly size: number, private readonly viewport: Box, private readonly previous: ReadonlyMap<string, { at: [number, number]; key: bigint }> = new Map()) {}

  private visible(x: number, y: number): boolean {
    const [x0, y0, x1, y1] = this.viewport;
    return x * this.size < x1 && (x + 1) * this.size > x0 && y * this.size < y1 && (y + 1) * this.size > y0;
  }

  private span(bounds: Box): [number, number, number, number] {
    return bounds.map(value => Math.floor(value / this.size)) as [number, number, number, number];
  }

  private bin(x: number, y: number): number[] {
    let entry = this.bins.get(name(x, y));
    if (entry === undefined) this.bins.set(name(x, y), (entry = { at: [x, y], members: [] }));
    return entry.members;
  }

  private arrange(): void {
    if (this.wide.length > 0) {
      const [x0, y0, x1, y1] = this.span(this.viewport);
      for (let x = x0; x <= x1; x++) for (let y = y0; y <= y1; y++) if (this.visible(x, y)) this.bin(x, y);
    }
    const [x0, y0, x1, y1] = this.viewport, centre = [(x0 + x1) / 2 / this.size, (y0 + y1) / 2 / this.size];
    const distance = ([x, y]: [number, number]) => (x + 0.5 - centre[0]!) ** 2 + (y + 0.5 - centre[1]!) ** 2;
    this.order = [...this.bins.values()].map(entry => entry.at).sort((a, b) => Number(this.visible(...b)) - Number(this.visible(...a)) || distance(a) - distance(b) || a[1] - b[1] || a[0] - b[0]);
    this.ordered = true;
  }

  /** 🏃️ Bins at most `budget` items, then arranges the tiles once, then returns one tile per call. */
  step(items: readonly TileItem[], budget: number): TileStep {
    if (this.binned < items.length) {
      const end = Math.min(items.length, this.binned + Math.max(1, budget));
      for (let index = this.binned; index < end; index++) {
        const bounds = items[index]!.bounds;
        if (!bounds.every(Number.isFinite)) continue;
        const [x0, y0, x1, y1] = this.span(bounds);
        if ((x1 - x0 + 1) * (y1 - y0 + 1) > WIDE_TILES) this.wide.push(index);
        else for (let x = x0; x <= x1; x++) for (let y = y0; y <= y1; y++) this.bin(x, y).push(index);
      }
      this.binned = end;
      return { kind: "working" };
    }
    if (!this.ordered) {
      this.arrange();
      return { kind: "working" };
    }
    const at = this.order[this.emitted];
    if (at === undefined) return { kind: "done" };
    this.emitted += 1;
    const members = [...this.bins.get(name(...at))!.members, ...this.wide].sort((a, b) => a - b);
    const key = members.reduce((hash, index) => BigInt.asUintN(64, (hash ^ BigInt(items[index]!.key)) * 0x100000001b3n), 0xcbf29ce484222325n);
    return { kind: "tile", tile: { at, members, key, visible: this.visible(...at), reused: this.previous.get(name(...at))?.key === key } };
  }

  /** 🗑️ Tiles of the last picture that hold nothing any more, once the schedule is arranged. */
  dropped(): [number, number][] {
    if (!this.ordered) return [];
    return [...this.previous].filter(([tile]) => !this.bins.has(tile)).map(([, entry]) => entry.at).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  }
}
