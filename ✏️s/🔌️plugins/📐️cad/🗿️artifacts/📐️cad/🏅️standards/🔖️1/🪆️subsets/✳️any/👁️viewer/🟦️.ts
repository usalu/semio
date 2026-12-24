/** 👁️ CAD viewer — subset-level typed twin. Read-only counterpart of `✏️editor/🟦️.ts`:
 * mirrors the viewer manifest's mode/window vocabulary, no mutation-shaped exports (no command
 * payload types, no config schema beyond the framework's own empty config). */

export const CAD_VIEWER_DIALECT = { artifactKind: "s.cad.cad", standard: "1", subset: "*" } as const;

export const CAD_VIEW_MODE_ID = "view" as const;

export * from "./🎭️modes/👁️view/🪟️windows/📐️shape/🟦️";
export * from "./🎭️modes/👁️view/🪟️windows/🏢️building/🟦️";
export * from "./🎭️modes/👁️view/🪟️windows/🔥️energy/🟦️";
export * from "./🎭️modes/👁️view/🪟️windows/🏛️structure-classic/🟦️";
