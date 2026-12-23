/** 🧱️ Images as content-addressed trees of 128×128 RGBA8 tiles, the TypeScript twin of `🦀️.rs`: encoding, region edits
 * that share unchanged tiles and region reads, each in bounded resumable steps. */
import { InflateCursor } from "../../🗜️deflate/📥️decode/🟦️.ts";
import { blake3Hex } from "../../🔏️hash/🟦️.ts";
import { BLOCK_TILES, MAXIMUM_BLOB_BYTES, MAXIMUM_PIXELS, MAXIMUM_SIDE, TILE_SIDE, type TiledImageRefV1, type TileEncodingV1, type TileProgress, type TileRect } from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";

/** 🗄️ Blobs by the hex BLAKE3 of their bytes; a `Map` is one. */
export type TileBlobs = { get(hash: string): Uint8Array | undefined; set(hash: string, bytes: Uint8Array): unknown };
export type TileRefusal = "extent" | "region" | "samples" | "missing-blob" | "corrupt-blob" | "malformed";

/** ⛔️ Why a tiled image cannot be built or read. */
export class TileError extends Error {
  readonly refusal: TileRefusal;
  readonly hash: string | undefined;
  constructor(refusal: TileRefusal, hash?: string) {
    super(hash === undefined ? refusal : `${refusal} ${hash}`);
    this.refusal = refusal;
    this.hash = hash;
  }
}

type Entry = Readonly<{ kind: 0 }> | Readonly<{ kind: 1; value: Uint8Array }> | Readonly<{ kind: 2; hash: string }>;
type Grid = Readonly<{ width: number; height: number; across: number; down: number; blocksAcross: number; blocks: number }>;

const EMPTY: Entry = { kind: 0 };
const NODE_MAGIC = [0x53, 0x4d, 0x54, 0x4e, 1];
const ROOT_MAGIC = [0x53, 0x4d, 0x54, 0x52, 1];
const RGBA8 = 1;

function grid(width: number, height: number): Grid {
  if (![width, height].every(side => Number.isInteger(side) && side >= 1 && side <= MAXIMUM_SIDE) || width * height > MAXIMUM_PIXELS) throw new TileError("extent");
  const across = Math.ceil(width / TILE_SIDE), down = Math.ceil(height / TILE_SIDE), blocksAcross = Math.ceil(across / BLOCK_TILES);
  return { width, height, across, down, blocksAcross, blocks: blocksAcross * Math.ceil(down / BLOCK_TILES) };
}
const block = (layout: Grid, index: number): TileRect => {
  const x = (index % layout.blocksAcross) * BLOCK_TILES, y = Math.floor(index / layout.blocksAcross) * BLOCK_TILES;
  return { x, y, width: Math.min(BLOCK_TILES, layout.across - x), height: Math.min(BLOCK_TILES, layout.down - y) };
};
const tileRect = (layout: Grid, column: number, row: number): TileRect => ({ x: column * TILE_SIDE, y: row * TILE_SIDE, width: Math.min(TILE_SIDE, layout.width - column * TILE_SIDE), height: Math.min(TILE_SIDE, layout.height - row * TILE_SIDE) });
const shared = (left: TileRect, right: TileRect): TileRect | undefined => {
  const x = Math.max(left.x, right.x), y = Math.max(left.y, right.y);
  const width = Math.min(left.x + left.width, right.x + right.width) - x, height = Math.min(left.y + left.height, right.y + right.height) - y;
  return width > 0 && height > 0 ? { x, y, width, height } : undefined;
};
const offset = (rect: TileRect, x: number, y: number): number => ((y - rect.y) * rect.width + x - rect.x) * 4;

function uniform(tile: Uint8Array): Entry | undefined {
  for (let at = 4; at < tile.length; at++) if (tile[at] !== tile[at - 4]) return undefined;
  return tile[0] || tile[1] || tile[2] || tile[3] ? { kind: 1, value: tile.slice(0, 4) } : EMPTY;
}
function file(blobs: TileBlobs, bytes: Uint8Array): string {
  const hash = blake3Hex(bytes);
  if (blobs.get(hash) === undefined) blobs.set(hash, bytes);
  return hash;
}
const classify = (blobs: TileBlobs, tile: Uint8Array): Entry => uniform(tile) ?? { kind: 2, hash: file(blobs, tile) };
function verified(blobs: TileBlobs, hash: string): Uint8Array {
  const bytes = blobs.get(hash);
  if (bytes === undefined) throw new TileError("missing-blob", hash);
  if (bytes.length > MAXIMUM_BLOB_BYTES || blake3Hex(bytes) !== hash) throw new TileError("corrupt-blob", hash);
  return bytes;
}
function loadTile(blobs: TileBlobs, entry: Entry, pixels: number): Uint8Array {
  if (entry.kind !== 2) {
    const tile = new Uint8Array(pixels * 4);
    if (entry.kind === 1) for (let at = 0; at < tile.length; at += 4) tile.set(entry.value, at);
    return tile;
  }
  const bytes = verified(blobs, entry.hash);
  if (bytes.length !== pixels * 4) throw new TileError("corrupt-blob", entry.hash);
  if (uniform(bytes)) throw new TileError("malformed", entry.hash);
  return bytes.slice();
}
const serialize = (header: readonly number[], entries: readonly Entry[]): Uint8Array => {
  const out = [...header];
  for (const entry of entries) {
    out.push(entry.kind);
    if (entry.kind === 1) out.push(...entry.value);
    if (entry.kind === 2) for (let at = 0; at < 64; at += 2) out.push(Number.parseInt(entry.hash.slice(at, at + 2), 16));
  }
  return Uint8Array.from(out);
};
function parse(bytes: Uint8Array, count: number): Entry[] | undefined {
  const entries: Entry[] = [];
  let at = 0;
  while (entries.length < count && at < bytes.length) {
    const tag = bytes[at++];
    if (tag === 0) entries.push(EMPTY);
    else if (tag === 1 && at + 4 <= bytes.length) {
      const value = bytes.slice(at, (at += 4));
      if (value.every(channel => channel === 0)) return undefined;
      entries.push({ kind: 1, value });
    } else if (tag === 2 && at + 32 <= bytes.length) entries.push({ kind: 2, hash: Array.from(bytes.subarray(at, (at += 32)), byte => byte.toString(16).padStart(2, "0")).join("") });
    else return undefined;
  }
  return entries.length === count && at === bytes.length ? entries : undefined;
}
const starts = (bytes: Uint8Array, magic: readonly number[]): boolean => magic.every((byte, at) => bytes[at] === byte);
const same = (left: Entry, right: Entry): boolean => left.kind === right.kind && (left.kind !== 1 || left.value.every((channel, at) => channel === (right as { value: Uint8Array }).value[at]));
const collapse = (entries: readonly Entry[]): Entry | undefined => {
  const first = entries[0];
  return first && first.kind !== 2 && entries.every(entry => same(first, entry)) ? first : undefined;
};
const seal = (blobs: TileBlobs, entries: readonly Entry[]): Entry => collapse(entries) ?? { kind: 2, hash: file(blobs, serialize(NODE_MAGIC, entries)) };
function loadNode(blobs: TileBlobs, entry: Entry, count: number): Entry[] {
  if (entry.kind !== 2) return new Array<Entry>(count).fill(entry);
  const bytes = verified(blobs, entry.hash);
  const entries = starts(bytes, NODE_MAGIC) ? parse(bytes.subarray(NODE_MAGIC.length), count) : undefined;
  if (!entries || collapse(entries)) throw new TileError("malformed", entry.hash);
  return entries;
}
const word = (value: number): number[] => [value & 255, (value >>> 8) & 255, (value >>> 16) & 255, value >>> 24];
const fileRoot = (blobs: TileBlobs, layout: Grid, entries: readonly Entry[]): string => file(blobs, serialize([...ROOT_MAGIC, ...word(layout.width), ...word(layout.height), RGBA8], entries));
function loadRoot(blobs: TileBlobs, hash: string, layout: Grid): Entry[] {
  const bytes = verified(blobs, hash);
  if (!starts(bytes, ROOT_MAGIC) || bytes.length < 14) throw new TileError("malformed", hash);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(5, true) !== layout.width || view.getUint32(9, true) !== layout.height) throw new TileError("extent");
  const entries = bytes[13] === RGBA8 ? parse(bytes.subarray(14), layout.blocks) : undefined;
  if (!entries) throw new TileError("malformed", hash);
  return entries;
}

/** 🚶️ The blocks and tiles a rectangle touches, visited block by block. */
class Walk {
  readonly blocks: number[] = [];
  readonly tiles: TileRect;
  at = 0;
  tile = 0;
  private readonly layout: Grid;
  constructor(layout: Grid, rect: TileRect) {
    this.layout = layout;
    if (![rect.x, rect.y, rect.width, rect.height].every(Number.isInteger) || rect.x < 0 || rect.y < 0 || rect.width < 1 || rect.height < 1 || rect.x + rect.width > layout.width || rect.y + rect.height > layout.height) throw new TileError("region");
    const x = Math.floor(rect.x / TILE_SIDE), y = Math.floor(rect.y / TILE_SIDE);
    this.tiles = { x, y, width: Math.ceil((rect.x + rect.width) / TILE_SIDE) - x, height: Math.ceil((rect.y + rect.height) / TILE_SIDE) - y };
    for (let index = 0; index < layout.blocks; index++) if (shared(block(layout, index), this.tiles)) this.blocks.push(index);
  }
  get tileCount(): number {
    return this.tiles.width * this.tiles.height;
  }
  current(): { column: number; row: number; index: number } | undefined {
    const bounds = block(this.layout, this.blocks[this.at]!), part = shared(bounds, this.tiles)!;
    if (this.tile >= part.width * part.height) return undefined;
    const column = part.x + (this.tile % part.width), row = part.y + Math.floor(this.tile / part.width);
    return { column, row, index: (row - bounds.y) * bounds.width + column - bounds.x };
  }
  nextBlock(): void {
    this.at++;
    this.tile = 0;
  }
}

/** 📦️ Encodes a contiguous image, one tile, node or root per work unit. */
export class EncodeJob {
  private readonly layout: Grid;
  private node: Entry[] = [];
  private readonly root: Entry[] = [];
  private completed = 0;
  result: TiledImageRefV1 | undefined;
  constructor(width: number, height: number) {
    this.layout = grid(width, height);
  }
  get progress(): TileProgress {
    return { completed: this.completed, total: this.layout.across * this.layout.down + this.layout.blocks + 1, done: this.result !== undefined };
  }
  step(pixels: Uint8Array, blobs: TileBlobs, units: number): TileProgress {
    if (pixels.length !== this.layout.width * this.layout.height * 4) throw new TileError("samples");
    for (let unit = 0; unit < units && !this.result; unit++, this.completed++) this.unit(pixels, blobs);
    return this.progress;
  }
  private unit(pixels: Uint8Array, blobs: TileBlobs): void {
    const { width, height, blocks } = this.layout;
    if (this.root.length === blocks) {
      this.result = { width, height, root: fileRoot(blobs, this.layout, this.root) };
      return;
    }
    const bounds = block(this.layout, this.root.length), index = this.node.length;
    if (index < bounds.width * bounds.height) {
      const tile = tileRect(this.layout, bounds.x + (index % bounds.width), bounds.y + Math.floor(index / bounds.width));
      const bytes = new Uint8Array(tile.width * tile.height * 4);
      for (let y = tile.y; y < tile.y + tile.height; y++) bytes.set(pixels.subarray((y * width + tile.x) * 4, (y * width + tile.x + tile.width) * 4), offset(tile, tile.x, y));
      this.node.push(classify(blobs, bytes));
      return;
    }
    this.root.push(seal(blobs, this.node));
    this.node = [];
  }
}

/** ✍️ Writes a rectangle into a tiled image; untouched tiles and nodes are shared with the base. A step that throws leaves
 * the job where it was. */
export class EditJob {
  private readonly layout: Grid;
  private readonly walk: Walk;
  private root: Entry[] | undefined;
  private node: Entry[] | undefined;
  private completed = 0;
  result: TiledImageRefV1 | undefined;
  private readonly base: TiledImageRefV1;
  private readonly rect: TileRect;
  constructor(base: TiledImageRefV1, rect: TileRect) {
    this.base = base;
    this.rect = rect;
    this.layout = grid(base.width, base.height);
    this.walk = new Walk(this.layout, rect);
  }
  get progress(): TileProgress {
    return { completed: this.completed, total: this.walk.tileCount + 2 * this.walk.blocks.length + 2, done: this.result !== undefined };
  }
  step(samples: Uint8Array, blobs: TileBlobs, units: number): TileProgress {
    if (samples.length !== this.rect.width * this.rect.height * 4) throw new TileError("samples");
    for (let unit = 0; unit < units && !this.result; unit++, this.completed++) this.unit(samples, blobs);
    return this.progress;
  }
  private unit(samples: Uint8Array, blobs: TileBlobs): void {
    if (!this.root) {
      this.root = loadRoot(blobs, this.base.root, this.layout);
      return;
    }
    const at = this.walk.blocks[this.walk.at];
    if (at === undefined) {
      this.result = { ...this.base, root: fileRoot(blobs, this.layout, this.root) };
      return;
    }
    if (!this.node) {
      const bounds = block(this.layout, at);
      this.node = loadNode(blobs, this.root[at]!, bounds.width * bounds.height);
      return;
    }
    const current = this.walk.current();
    if (!current) {
      this.root[at] = seal(blobs, this.node);
      this.node = undefined;
      this.walk.nextBlock();
      return;
    }
    const tile = tileRect(this.layout, current.column, current.row), part = shared(tile, this.rect);
    if (part) {
      const whole = part.width === tile.width && part.height === tile.height;
      const bytes = whole ? new Uint8Array(tile.width * tile.height * 4) : loadTile(blobs, this.node[current.index]!, tile.width * tile.height);
      for (let y = part.y; y < part.y + part.height; y++) {
        const from = offset(this.rect, part.x, y);
        bytes.set(samples.subarray(from, from + part.width * 4), offset(tile, part.x, y));
      }
      this.node[current.index] = classify(blobs, bytes);
    }
    this.walk.tile++;
  }
}

/** 📖️ Reads a rectangle into a caller buffer, one tile or node per work unit. */
export class ReadJob {
  private readonly layout: Grid;
  private readonly walk: Walk;
  private root: Entry[] | undefined;
  private node: Entry[] | undefined;
  private completed = 0;
  private readonly base: TiledImageRefV1;
  private readonly rect: TileRect;
  constructor(base: TiledImageRefV1, rect: TileRect) {
    this.base = base;
    this.rect = rect;
    this.layout = grid(base.width, base.height);
    this.walk = new Walk(this.layout, rect);
  }
  get progress(): TileProgress {
    return { completed: this.completed, total: this.walk.tileCount + 2 * this.walk.blocks.length + 1, done: this.root !== undefined && this.walk.at === this.walk.blocks.length };
  }
  step(output: Uint8Array, blobs: TileBlobs, units: number): TileProgress {
    if (output.length !== this.rect.width * this.rect.height * 4) throw new TileError("samples");
    for (let unit = 0; unit < units && !this.progress.done; unit++, this.completed++) this.unit(output, blobs);
    return this.progress;
  }
  private unit(output: Uint8Array, blobs: TileBlobs): void {
    if (!this.root) {
      this.root = loadRoot(blobs, this.base.root, this.layout);
      return;
    }
    const at = this.walk.blocks[this.walk.at]!;
    if (!this.node) {
      const bounds = block(this.layout, at);
      this.node = loadNode(blobs, this.root[at]!, bounds.width * bounds.height);
      return;
    }
    const current = this.walk.current();
    if (!current) {
      this.node = undefined;
      this.walk.nextBlock();
      return;
    }
    const tile = tileRect(this.layout, current.column, current.row), part = shared(tile, this.rect);
    if (part) {
      const bytes = loadTile(blobs, this.node[current.index]!, tile.width * tile.height);
      for (let y = part.y; y < part.y + part.height; y++) {
        const from = offset(tile, part.x, y);
        output.set(bytes.subarray(from, from + part.width * 4), offset(this.rect, part.x, y));
      }
    }
    this.walk.tile++;
  }
}

/** 📤️ The blob behind stored bytes, verified against `hash`. */
export function unwrapBlob(encoding: TileEncodingV1, stored: Uint8Array, hash: string): Uint8Array {
  const refuse = () => new TileError("corrupt-blob", hash);
  if (stored.length > MAXIMUM_BLOB_BYTES) throw refuse();
  let bytes = stored.slice();
  if (encoding === "deflate") {
    const cursor = new InflateCursor(32_768), out: number[] = [];
    let at = 0, pending: number | undefined;
    for (;;) {
      if (pending === undefined && at < stored.length) pending = stored[at++];
      const step = cursor.advance(pending, at >= stored.length);
      if (step.consumed) pending = undefined;
      if (step.value !== undefined && out.push(step.value) > MAXIMUM_BLOB_BYTES) throw refuse();
      if (step.done) break;
    }
    bytes = Uint8Array.from(out);
  }
  if (blake3Hex(bytes) !== hash) throw refuse();
  return bytes;
}

/** 🗺️ What a blob has to be for the image that names it. */
export type TileBlobKind = Readonly<{ kind: "root"; width: number; height: number }> | Readonly<{ kind: "node"; width: number; height: number; block: number }> | Readonly<{ kind: "tile"; bytes: number }>;
/** 🔗️ One named blob and what it has to be. */
export type TileLink = Readonly<{ hash: string; holds: TileBlobKind }>;

/** 🌲️ The link to the root of `image`, whose `root` is the hex address. */
export const imageLink = (image: Readonly<{ width: number; height: number; root: string }>): TileLink => ({ hash: image.root, holds: { kind: "root", width: image.width, height: image.height } });

/** 🚶️ Checks that `bytes` are the blob `link` asks for and names the blobs they name, in tree order; a tile names none. */
export function blobLinks(link: TileLink, bytes: Uint8Array): readonly TileLink[] {
  const blobs: TileBlobs = new Map([[link.hash, bytes]]);
  const holds = link.holds;
  if (holds.kind === "tile") {
    loadTile(blobs, { kind: 2, hash: link.hash }, holds.bytes / 4);
    return [];
  }
  const layout = grid(holds.width, holds.height);
  if (holds.kind === "root") return loadRoot(blobs, link.hash, layout).flatMap((entry, index) => (entry.kind === 2 ? [{ hash: entry.hash, holds: { kind: "node" as const, width: holds.width, height: holds.height, block: index } }] : []));
  if (!Number.isInteger(holds.block) || holds.block < 0 || holds.block >= layout.blocks) throw new TileError("region");
  const tiles = block(layout, holds.block);
  return loadNode(blobs, { kind: 2, hash: link.hash }, tiles.width * tiles.height).flatMap((entry, at) => {
    if (entry.kind !== 2) return [];
    const pixels = tileRect(layout, tiles.x + (at % tiles.width), tiles.y + Math.floor(at / tiles.width));
    return [{ hash: entry.hash, holds: { kind: "tile" as const, bytes: pixels.width * pixels.height * 4 } }];
  });
}
