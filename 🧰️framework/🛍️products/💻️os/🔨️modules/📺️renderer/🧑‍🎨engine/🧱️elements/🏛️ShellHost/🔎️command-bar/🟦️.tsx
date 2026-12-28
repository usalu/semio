import type { ShellCoreAfterCheckInAndSync } from "../✅️check-in-sync/🟦️.tsx";
import { useScopeState } from "./🔶️scope/🟦️.tsx";
import { useCommandState } from "./🔸️command/🟦️.tsx";

export type ShellCoreAfterCommandBar = ShellCoreAfterCheckInAndSync & ReturnType<typeof useCommandBar>;

//#region FrameworkOsShell
/** 🔎️ Joins the scope of the command bar with its commands; the whole scope state, `documentOpening` included, reaches the commands in one piece. */
export function useCommandBar(core: ShellCoreAfterCheckInAndSync) {
  const state = useScopeState({ core });
  const { focusedPluginManifest, exampleOptions, dispatchActiveExample, exampleSelectElement, modeSwitcherElement, mobileModeMenuElement, roleSwitcherElement, resolvedCommands } = state;
  const { onCommand, commandCategoryTabs, toolTabs } = useCommandState(state);
  return {
    focusedPluginManifest, exampleOptions, dispatchActiveExample, exampleSelectElement, modeSwitcherElement, mobileModeMenuElement,
    roleSwitcherElement, resolvedCommands, onCommand, commandCategoryTabs, toolTabs
  };
}

//#endregion FrameworkOsShell
