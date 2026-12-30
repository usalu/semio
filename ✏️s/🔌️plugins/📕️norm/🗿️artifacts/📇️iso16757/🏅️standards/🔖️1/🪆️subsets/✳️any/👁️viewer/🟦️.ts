/** 👁️ ISO 16757 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const ISO16757_VIEWER_DIALECT = { artifactKind: "s.norm-product-data.iso16757", standard: "1", subset: "*" } as const;

export const ISO16757_VIEWER_MODE_IDS = ["catalogue", "product", "ports"] as const;

export * as viewportWindow from "./🪟️windows/🧊️viewport/🟦️";
