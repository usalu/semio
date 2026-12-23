/** 🧭️ The tiles a set of pixel rectangles touches: the work list of a tile-wise pixel operation, twin of `🦀️.rs`. */
import { TILE_SIDE } from "../🧱️tiles/🧬️schema/🟦️.ts";

export type CoverRect = { x: number; y: number; width: number; height: number };

/** 🔲️ Every tile of a `width × height` image that shares a pixel with one of `rects`, once each, row major and clipped to
 * the image. */
export function coverTiles(rects: Iterable<CoverRect>, width: number, height: number): CoverRect[] {
  const across = Math.ceil(width / TILE_SIDE), found = new Set<number>();
  for (const rect of rects) {
    const right = Math.min(rect.x + rect.width, width), bottom = Math.min(rect.y + rect.height, height);
    if (rect.x >= right || rect.y >= bottom) continue;
    for (let row = Math.floor(rect.y / TILE_SIDE); row < Math.ceil(bottom / TILE_SIDE); row++)
      for (let column = Math.floor(rect.x / TILE_SIDE); column < Math.ceil(right / TILE_SIDE); column++) found.add(row * across + column);
  }
  return [...found].sort((left, right) => left - right).map(index => {
    const x = (index % across) * TILE_SIDE, y = Math.floor(index / across) * TILE_SIDE;
    return { x, y, width: Math.min(TILE_SIDE, width - x), height: Math.min(TILE_SIDE, height - y) };
  });
}
