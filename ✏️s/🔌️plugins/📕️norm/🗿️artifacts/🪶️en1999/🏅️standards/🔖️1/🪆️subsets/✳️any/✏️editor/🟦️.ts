/** ✏️ EN 1999 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const EN1999_EDITOR_DIALECT = { artifactKind: "s.norm-eurocode-materials.en1999", standard: "1", subset: "*" } as const;

export const EN1999_MODE_IDS = ["members", "haz", "stability"] as const;
export const EN1999_DEFAULT_MODE_ID = "members" as const;
