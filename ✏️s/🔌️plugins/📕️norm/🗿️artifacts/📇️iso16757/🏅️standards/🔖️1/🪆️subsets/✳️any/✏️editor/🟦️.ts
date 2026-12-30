/** ✏️ ISO 16757 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const ISO16757_EDITOR_DIALECT = { artifactKind: "s.norm-product-data.iso16757", standard: "1", subset: "*" } as const;

export const ISO16757_EDITOR_MODE_IDS = ["catalogue", "product", "ports"] as const;

export * as viewportWindow from "./🪟️windows/🧊️viewport/🟦️";
