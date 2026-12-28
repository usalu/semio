import { resolveWindowPaneActionsV1, type AppDefinition } from "@semio-tech/framework";
import type { ShellCommand } from "@semio-tech/framework/shell";
import { commandAddressKey, type ResolvedCommand } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { resolveUtilities } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import type { AgentShellWindowV1 } from "../🟦️.ts";

type WindowTarget = AgentShellWindowV1 & { readonly app?: AppDefinition };
type EditorTargets = {
  readonly focusedApp: AppDefinition | null | undefined;
  readonly resolvedCommands: readonly ResolvedCommand[];
};

/** 🎯️ Validate register and draft writes against the controls available to their owner. */
export function acceptsEditorTargetV1(command: ShellCommand, core: EditorTargets, windows: readonly WindowTarget[]): boolean {
  switch (command.type) {
    case "setActiveTool":
      return !!core.focusedApp && (command.toolId === null || !!core.focusedApp.tools?.some(tool => tool.id === command.toolId));
    case "setCommandExpanded":
    case "stageCommandArg":
    case "resetCommandArgs": {
      if (command.commandId === null) return true;
      const entry = core.resolvedCommands.find(candidate => commandAddressKey(candidate.address) === command.commandId);
      return !!entry?.definition.inPalette && (command.type !== "stageCommandArg" || entry.definition.args.some(arg => arg.id === command.argId));
    }
    case "setActiveUtility":
    case "setActionPaneExpanded":
    case "stageActionArg":
    case "resetActionArgs": {
      const target = windows.find(window => window.windowId === command.windowId);
      const app = target?.app;
      const kind = app?.windowKinds.find(candidate => candidate.id === target?.kind);
      if (!app || !kind) return false;
      if (command.type === "setActiveUtility") return command.utilityId === null || resolveUtilities(app, kind).some(utility => utility.id === command.utilityId);
      if (command.actionId === null) return true;
      const action = resolveWindowPaneActionsV1(app, kind).find(candidate => candidate.id === command.actionId);
      return !!action && (command.type !== "stageActionArg" || action.args.some(arg => arg.id === command.argId));
    }
    default:
      return true;
  }
}
