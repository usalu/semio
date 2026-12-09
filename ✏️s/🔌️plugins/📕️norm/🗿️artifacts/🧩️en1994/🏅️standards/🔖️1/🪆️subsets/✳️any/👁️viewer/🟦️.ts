/** 👁️ EN 1994 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const EN1994_VIEWER_DIALECT = { artifactKind: "s.norm-eurocode-structural.en1994", standard: "1", subset: "*" } as const;

export const EN1994_VIEW_MODE_IDS = ["beams", "shear-connection", "slabs"] as const;

export const EN1994_VIEW_SIGNATURE_WINDOW_IDS = ["norm-en1994-composite", "norm-en1994-studs", "norm-en1994-slab"] as const;

