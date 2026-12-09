/** 👁️ EN 1996 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped
 * exports (no command payload types, no config schema beyond the framework's own empty config). */

export const EN1996_VIEWER_DIALECT = { artifactKind: "s.norm-eurocode-materials.en1996", standard: "1", subset: "*" } as const;

export const EN1996_MODE_IDS = ["walls", "concentrated", "lateral"] as const;
export const EN1996_DEFAULT_MODE_ID = "walls" as const;

export * as viewportWindow from "./🎭️modes/👁️view/🪟️windows/🧊️viewport/🟦️";
export * as diagramsWindow from "./🎭️modes/👁️view/🪟️windows/📈️diagrams/🟦️";
