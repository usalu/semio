/** 🖼️ Lowpoly editor — UV window: typed twin of `🦀️.rs`'s `render()` boundary. The 2D
 * UV editor and paint surface over the texture channel. */

/** 🎨️ One paint layer's live pixel-cache entry, keyed by object id — the TS mirror of the Rust
 * `texture_cache: &HashMap<String, String>` render parameter (base64 PNG per active object). */
export type LowpolyUvTextureCache = Record<string, string>;

/** 🖼️ One 2D canvas layer of this window's scene: the meta record naming the armed utility, the paint texture image, or a path of
 * filled or stroked outlines (checker, stretch, net, seams, selection, open box or lasso). */
export type LowpolyUvPathSegment = { kind: "move" | "line"; to: [number, number] } | { kind: "close" };

export type LowpolyUvCanvasLayer =
  | { id: "uv-meta"; role: "meta"; utility: string }
  | { id: "uv-paint-texture"; kind: "image"; x: number; y: number; width: number; height: number; dataUrl: string }
  | { id: string; segments: LowpolyUvPathSegment[]; fill: { color: [number, number, number, number] } }
  | { id: string; segments: LowpolyUvPathSegment[]; stroke: { color: [number, number, number, number]; width: number; screenSpace: true; dash?: number[] } };

/** 🖼️ The UV window's typed view-model — the TS mirror of the Rust `render()` boundary's inputs
 * (`LowpolyView` = snapshot + config, the loaded compute-session document, the per-object texture
 * cache). */
export interface LowpolyUvViewModel {
  windowKindId: "lowpoly-uv";
  bodyKey: "lowpoly.play.uv";
  surfaceId: "lowpoly.play.uv";
  textureCache: LowpolyUvTextureCache;
  layers: LowpolyUvCanvasLayer[];
}

export const LOWPOLY_UV_WINDOW_KIND_ID = "lowpoly-uv" as const;
export const LOWPOLY_UV_BODY_KEY = "lowpoly.play.uv" as const;
export const LOWPOLY_UV_SURFACE_ID = "lowpoly.play.uv" as const;
