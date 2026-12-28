import { useLayoutEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { type AppDefinition, resolveWindowPaneActionsV1 } from "@semio-tech/framework";
import { actionRequiresStagedForm } from "../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { inputActionWithWindowV1 } from "../🎯️input-ledger/🟦️.ts";
import { useCommandOwnerV1 } from "../🔎️command-bar/🔸️command/🪪️owner/🟦️.ts";
import { captureWindowMountV1 } from "../⌨️window-scope/mount.ts";
import type { ShellCoreAfterDockAssembly } from "../🏗️dock-assembly/🟦️.ts";

type WindowMenuInput = Pick<ShellCoreAfterDockAssembly, "dispatch" | "onAction" | "mountedWindowOwnersRef" | "focusedProgram"> & {
  readonly app?: AppDefinition;
  readonly windows: ReadonlyMap<string, AppDefinition["windowKinds"][number]>;
};

/** 🪟️ Search and context menus share the mounted pane's roster and retain its lifetime across focus changes. */
export function useWindowMenuActions({ app, focusedProgram, windows, mountedWindowOwnersRef, dispatch, onAction }: WindowMenuInput) {
  const actions = useMemo(() => {
    const byKind = new Map<string, ReturnType<typeof resolveWindowPaneActionsV1>>();
    return new Map([...windows].map(([id, kind]) => {
      let definitions = byKind.get(kind.id);
      if (!definitions) {
        definitions = app ? resolveWindowPaneActionsV1(app, kind) : [];
        byKind.set(kind.id, definitions);
      }
      return [id, definitions] as const;
    }));
  }, [app, windows]);
  const ownsProgram = useCommandOwnerV1(focusedProgram);
  const mounts = useMemo(() => new Map<string, () => boolean>(), [windows, ownsProgram]);
  const live = useRef({ windows, actions, dispatch, onAction });
  useLayoutEffect(() => {
    live.current = { windows, actions, dispatch, onAction };
  });
  useLayoutEffect(() => {
    for (const id of windows.keys()) mounts.set(id, captureWindowMountV1(() => mountedWindowOwnersRef.current, id));
  }, [mounts, windows, mountedWindowOwnersRef]);
  return useMemo(() => ({
    actions,
    select(windowId: string, action: string, source: "search" | "context", args?: Record<string, unknown>) {
      if (!app || !ownsProgram() || !mounts.get(windowId)?.()) return;
      const current = live.current;
      if (current.windows.get(windowId)?.id !== windows.get(windowId)?.id) return;
      const { dispatch, onAction } = current;
      const definition = current.actions.get(windowId)?.find(entry => entry.id === action);
      if (!definition) return;
      if (source === "search") dispatch({ type: "SET_SEARCH_OPEN", value: false });
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: windowId });
      if (actionRequiresStagedForm(definition)) {
        dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId, value: false });
        dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId, value: action });
        return;
      }
      onAction(inputActionWithWindowV1({ controllerId: app.controllerId, action, ...(args && Object.keys(args).length ? { args } : {}) }, windowId));
    },
  }), [actions, app, mounts, ownsProgram, windows]);
}

export type WindowMenuActions = ReturnType<typeof useWindowMenuActions>;
