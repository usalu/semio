/** 👁️ DWG AC1018 viewer — subset-level typed twin. Read-only counterpart of
 * `✏️editor/🟦️.ts`: mirrors the viewer manifest's mode/window vocabulary, no
 * mutation-shaped exports. */

export const DWG_AC1018_VIEWER_DIALECT = { artifactKind: "s.stdio.dwg", standard: "ac1018", subset: "*" } as const;

export const DWG_AC1018_VIEW_MODE_ID = "view" as const;

/** 🪟️ The main window is the one of AC1024 under this dialect, as in the Rust twin.
 * @see ./🦀️.rs */
export { DWG_AC1024_VIEW_WINDOW_KIND_ID as DWG_AC1018_VIEW_WINDOW_KIND_ID, DWG_AC1024_VIEW_BODY_KEY as DWG_AC1018_VIEW_BODY_KEY } from "../../../../🔟ac1024/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🟦️";
