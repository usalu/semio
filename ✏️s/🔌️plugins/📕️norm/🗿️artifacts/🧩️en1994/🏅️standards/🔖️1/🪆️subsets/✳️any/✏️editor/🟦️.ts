/** ✏️ EN 1994 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const EN1994_EDITOR_DIALECT = { artifactKind: "s.norm-eurocode-structural.en1994", standard: "1", subset: "*" } as const;

export const EN1994_MODE_IDS = ["beams", "shear-connection", "slabs"] as const;

export const EN1994_SIGNATURE_WINDOW_IDS = ["norm-en1994-composite", "norm-en1994-studs", "norm-en1994-slab"] as const;

