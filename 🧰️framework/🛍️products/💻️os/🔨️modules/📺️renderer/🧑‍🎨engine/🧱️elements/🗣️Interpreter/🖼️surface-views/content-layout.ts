const edgelessKinds: ReadonlySet<string> = new Set(["canvas-2d", "world-3d", "node-graph", "paint-2d", "tiled-map", "board-2d", "icon-render", "ink-canvas"]);

/** 🪟️ Determines which window content fills the frame beneath its chrome. */
export function surfaceContentLayout(kind: string | undefined): "edgeless" | "chrome-aware" {
  return kind !== undefined && edgelessKinds.has(kind) ? "edgeless" : "chrome-aware";
}
