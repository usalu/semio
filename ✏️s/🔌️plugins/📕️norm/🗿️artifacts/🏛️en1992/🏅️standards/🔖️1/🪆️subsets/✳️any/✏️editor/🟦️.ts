/** ✏️ EN 1992 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const EN1992_EDITOR_DIALECT = { artifactKind: "s.norm-eurocode-structural.en1992", standard: "1", subset: "*" } as const;

export const EN1992_MODE_IDS = ["sections", "members", "serviceability"] as const;

export const EN1992_SIGNATURE_WINDOW_IDS = ["norm-en1992-section", "norm-en1992-strain", "norm-en1992-interaction", "norm-en1992-crack"] as const;

