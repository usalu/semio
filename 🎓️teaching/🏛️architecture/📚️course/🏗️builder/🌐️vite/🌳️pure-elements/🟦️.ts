/** 🌳️ Which modules the bundle may drop when nothing of them is used: the React elements of the shared UI. The UI's chrome barrel re-exports every element, and an element builds its contexts and forwarded refs when it loads, which the bundler must keep as side effects; the course names none of them, so each unused element (popover, dialog, toggles) would stay in the entry script. An element holds no side effect of its own — its module is kept whole when any export is used.
 *
 * @see https://rollupjs.org/configuration-options/#treeshake-modulesideeffects
 * @see ../🟦️.ts — the build that passes it
 */
export function courseModuleHasSideEffects(id: string): boolean {
  const path = id.replaceAll("\\", "/").split("?")[0]!;
  return !(path.includes("/🖱️ui/🧱️elements/") && path.endsWith(".tsx"));
}
