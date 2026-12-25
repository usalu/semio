/** 👆️ What a press on a tree row with an activation does.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}.
 */

export type TreeRowPressV1 = "activate" | "pick" | "toggle";

/** 🖱️ A plain press activates the row. A modifier press keeps multi-selection: it picks the row where the tree's
 * interaction domain covers it, else flips the row's selection toggle, and activates a row that has neither. */
export function treeRowPressV1(modifiers: { readonly ctrlKey?: boolean; readonly metaKey?: boolean; readonly shiftKey?: boolean }, pickable: boolean, togglable: boolean): TreeRowPressV1 {
  if (!modifiers.ctrlKey && !modifiers.metaKey && !modifiers.shiftKey) return "activate";
  return pickable ? "pick" : togglable ? "toggle" : "activate";
}
