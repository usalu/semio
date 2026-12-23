/** 🌐️ Lowpoly viewer — Model windows: typed twin of `🦀️.rs`. One read-only world-3d scene per display mode, the three modes being three tabs of one stack. */

/** 🎨️ The display modes in tab order; each is its own window kind and body. */
export const LOWPOLY_VIEW_DISPLAY_MODES = [
  { mode: "textured", windowKindId: "framework.window.mesh", label: { en: "Textured", de: "Texturiert" } },
  { mode: "edges", windowKindId: "lowpoly.view.edges", label: { en: "Edges", de: "Kanten" } },
  { mode: "clay", windowKindId: "lowpoly.view.clay", label: { en: "Clay", de: "Ton" } },
] as const;

/** 👁️ One object placed in the scene: its own mesh, its document transform stood up into the z-up view. */
export interface LowpolyViewModelInstance {
  id: string;
  meshId: string;
  position: [number, number, number];
  rotation: [number, number, number, number];
  scale: [number, number, number];
  label: string;
  smoothShading: boolean;
}

export const LOWPOLY_VIEW_MODEL_WINDOW_KIND_ID = "framework.window.mesh" as const;
export const LOWPOLY_VIEW_MODEL_BODY_KEY = "framework.window.mesh" as const;
