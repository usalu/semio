/** ✏️ DWG AC1018 editor — subset-level typed twin. Mirrors the editor manifest's mode/window
 * vocabulary; no mutation payload types beyond the shared window kit's own (this subset uses the
 * minimal command pattern — see `🦀️.rs`'s own doc comment for why). */

export const DWG_AC1018_EDITOR_DIALECT = { artifactKind: "s.stdio.dwg", standard: "ac1018", subset: "*" } as const;

export const DWG_AC1018_EDIT_MODE_ID = "edit" as const;

/** 🪟️ The main window is the one of AC1024 under this dialect, as in the Rust twin.
 * @see ./🦀️.rs */
export { DWG_AC1024_EDIT_WINDOW_KIND_ID as DWG_AC1018_EDIT_WINDOW_KIND_ID, DWG_AC1024_EDIT_BODY_KEY as DWG_AC1018_EDIT_BODY_KEY } from "../../../../🔟ac1024/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🟦️";
