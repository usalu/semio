/** 🧱️ The schema of a tiled image reference and its limits (`🔣️.json`). */
export type TiledImageRefV1 = Readonly<{ width: number; height: number; root: string }>;
export type TileEncodingV1 = "raw" | "deflate";
export type TileRect = Readonly<{ x: number; y: number; width: number; height: number }>;
export type TileProgress = Readonly<{ completed: number; total: number; done: boolean }>;
export const TILE_SIDE = 128;
export const BLOCK_TILES = 16;
export const MAXIMUM_BLOB_BYTES = 65_536;
export const MAXIMUM_SIDE = 16_384;
export const MAXIMUM_PIXELS = 67_108_864;
