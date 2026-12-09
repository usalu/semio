/** 👁️ EN 1999 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const EN1999_VIEWER_DIALECT = { artifactKind: "s.norm-eurocode-materials.en1999", standard: "1", subset: "*" } as const;

export const EN1999_MODE_IDS = ["members", "haz", "stability"] as const;
export const EN1999_DEFAULT_MODE_ID = "members" as const;
