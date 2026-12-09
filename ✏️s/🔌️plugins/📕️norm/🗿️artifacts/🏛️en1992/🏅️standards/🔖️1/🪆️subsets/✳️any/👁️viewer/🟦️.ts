/** 👁️ EN 1992 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const EN1992_VIEWER_DIALECT = { artifactKind: "s.norm-eurocode-structural.en1992", standard: "1", subset: "*" } as const;

export const EN1992_VIEW_MODE_IDS = ["sections", "members", "serviceability"] as const;

export const EN1992_VIEW_SIGNATURE_WINDOW_IDS = ["norm-en1992-section", "norm-en1992-strain", "norm-en1992-interaction", "norm-en1992-crack"] as const;

