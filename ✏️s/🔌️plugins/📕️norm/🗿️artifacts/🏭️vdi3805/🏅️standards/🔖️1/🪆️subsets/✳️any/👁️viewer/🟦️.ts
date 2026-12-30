/** 👁️ VDI 3805 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const VDI3805_VIEWER_DIALECT = { artifactKind: "s.norm-product-data.vdi3805", standard: "1", subset: "*" } as const;

export const VDI3805_VIEWER_MODE_IDS = ["sheets", "families", "performance"] as const;

