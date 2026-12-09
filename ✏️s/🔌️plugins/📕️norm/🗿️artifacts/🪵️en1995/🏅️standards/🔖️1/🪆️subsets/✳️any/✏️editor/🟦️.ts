/** ✏️ EN 1995 editor — subset-level typed twin. Mirrors the editor manifest's mode/
 * window vocabulary; namespaced re-exports (not a blanket `export *`) since every window twin
 * independently declares its own same-shaped `*ViewModel` interface. */

export const EN1995_EDITOR_DIALECT = { artifactKind: "s.norm-eurocode-materials.en1995", standard: "1", subset: "*" } as const;

export const EN1995_MODE_IDS = ["members", "connections", "fire"] as const;
export const EN1995_DEFAULT_MODE_ID = "members" as const;

