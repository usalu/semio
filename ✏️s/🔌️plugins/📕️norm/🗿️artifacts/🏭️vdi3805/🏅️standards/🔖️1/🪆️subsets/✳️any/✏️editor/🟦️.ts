/** ✏️ VDI 3805 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const VDI3805_EDITOR_DIALECT = { artifactKind: "s.norm-product-data.vdi3805", standard: "1", subset: "*" } as const;

export const VDI3805_EDITOR_MODE_IDS = ["sheets", "families", "performance"] as const;

