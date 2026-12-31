/** 📨️ Plugin and window action invocation encoding, released-pointer bookkeeping, the window host event handlers and app command ownership checks.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHost}, which re-exports every public name below so import specifiers stay unchanged.
 */

import * as React from "../../⚛️react-port/🟦️.ts";
// #region 🔌️Adapters
import {
  HOST_EVENT_ACTION_ID,
  type HostEventKind,
  type ActionDescriptor,
  type ActionInvocation,
  type AppDefinition,
  type CommandInvocation
} from "@semio-tech/framework";
// #endregion 🔌️Adapters
import { type ActiveSession } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { type ExtraWindowInstance } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { sessionWindowInstances } from "../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { parseHubProgramIdV1 } from "@semio-tech/framework/plugin-module/hub-source/resolution";

//#region FrameworkOsShell
/** 🪪️ The plugin an invocation addresses for a program: its descriptor's own plugin id. A hub document's
 * catalog-resolved program id (`🌎️hub-source/🔍️resolution`) is a host identity only — the guest and the hub's verified
 * execution target know the plugin by its descriptor id, and refuse any other owner. */
export function invocationPluginIdV1(programId: string): string {
  return parseHubProgramIdV1(programId)?.pluginId ?? programId;
}

/** 🪟️ Builds the sole action wire shape from the exact target window instance and its owner chain. */
export function windowActionInvocation(
  session: ActiveSession,
  action: ActionDescriptor,
  extraInstances: readonly Pick<ExtraWindowInstance, "id" | "windowKindId">[] = [],
  requestedWindowId?: string,
  expectedDocumentRevision?: string,
): ActionInvocation {
  const instances = sessionWindowInstances(session.app, extraInstances);
  const windowInstanceId = requestedWindowId ?? session.viewState.windowId ?? session.viewState.activeWindowKindId ?? instances[0]?.id ?? session.app.windowKinds[0]?.id ?? "";
  const windowKindId = instances.find((instance) => instance.id === windowInstanceId)?.windowKindId ?? session.app.windowKinds.find((kind) => kind.id === windowInstanceId)?.id ?? session.app.windowKinds[0]?.id ?? "";
  return {
    ...(expectedDocumentRevision === undefined ? {} : { expectedDocumentRevision }),
    address: {
      pluginId: invocationPluginIdV1(session.pluginId),
      appId: session.app.id,
      modeId: session.viewState.activeModeId ?? session.app.defaultModeId ?? session.app.modes[0]?.id ?? session.app.id,
      windowKindId,
      windowInstanceId,
      actionId: action.action,
    },
    arguments: {
      ...(typeof action.args === "object" && action.args != null ? (action.args as Record<string, unknown>) : {}),
      windowId: windowInstanceId,
    },
  };
}

type PaneInput = { held: Set<number | string>; released: Set<number> };

const paneInputs = new WeakMap<Element, PaneInput>();

/** 🪟 A pane can rerender during a gesture. Its replacement never inherits held input. */
function paneInput(pane: Element): PaneInput {
  let input = paneInputs.get(pane);
  if (!input) {
    input = { held: new Set(), released: new Set() };
    paneInputs.set(pane, input);
  }
  return input;
}

/** 🪦️ End gestures only inside the recovering shell, suppressing the releases it causes. */
export function releaseWindowPointersV1(root: Element | null): void {
  if (!root) return;
  const boundary = "[data-window-focus-boundary]";
  const shell = root.closest("[data-shell-id]");
  const panes = root.matches(boundary) ? [root] : root.querySelectorAll(boundary);
  for (const pane of panes) {
    const input = paneInputs.get(pane);
    if (!input || pane.closest("[data-shell-id]") !== shell) continue;
    for (const pointer of input.held) {
      if (typeof pointer !== "number") continue;
      const owner = pane.hasPointerCapture?.(pointer) ? pane : Array.from(pane.querySelectorAll("*")).find(element => element.hasPointerCapture?.(pointer));
      if (!owner) continue;
      input.released.add(pointer);
      owner.releasePointerCapture(pointer);
    }
    input.held.clear();
  }
}

/** 🪟️ Addresses a typed lifecycle event to one exact pane. */
export function windowHostEventActionV1(controllerId: string, windowId: string, kind: HostEventKind): ActionDescriptor {
  return { controllerId, action: HOST_EVENT_ACTION_ID, args: { windowId, kind } };
}

/** 📨️ Forwards a window pane's focus loss and its lost pointer capture to the program as `hostEvent{windowId, kind}`, so
 * an open gesture there ends without a trace. A focus loss is forwarded only while a gesture can be open: a pointer or key
 * is held down in the pane, a surface in it states a running gesture (`data-gesture-open`), or `gestureMayBeOpen` says so
 * (an armed tool, an open prompt); every other one would cost a whole command for nothing. Focus moving within the pane is
 * no blur, and the implicit capture release after the pane's own `pointerup` is no loss — a `pointercancel` or a capture
 * taken away is. */
export function windowHostEventHandlersV1(controllerId: string, windowId: string, onAction: (action: ActionDescriptor) => unknown, gestureMayBeOpen: () => boolean): Pick<React.ComponentPropsWithoutRef<"div">, "onBlur" | "onPointerDownCapture" | "onPointerUpCapture" | "onPointerCancelCapture" | "onLostPointerCapture" | "onKeyDownCapture" | "onKeyUpCapture"> {
  const forward = (kind: HostEventKind) => void onAction(windowHostEventActionV1(controllerId, windowId, kind));
  return {
    onBlur: (event) => {
      const target = event.relatedTarget;
      const owner = event.currentTarget.dataset.windowFocusOwner;
      if (target instanceof Node && event.currentTarget.contains(target)) return;
      if (owner && target instanceof Element) {
        const portal = target.closest<HTMLElement>("[data-window-focus-portal-owner]");
        const targetOwner = portal?.dataset.windowFocusPortalOwner ?? target.closest<HTMLElement>("[data-window-focus-owner]")?.dataset.windowFocusOwner;
        if (targetOwner === owner) return;
      }
      const { held } = paneInput(event.currentTarget);
      const cut = held.size > 0 || event.currentTarget.querySelector("[data-gesture-open]") !== null || gestureMayBeOpen();
      held.clear();
      if (cut) forward("blur");
    },
    onPointerDownCapture: event => {
      const { held, released } = paneInput(event.currentTarget);
      released.delete(event.pointerId);
      held.add(event.pointerId);
    },
    onPointerUpCapture: event => {
      const { held, released } = paneInput(event.currentTarget);
      held.delete(event.pointerId);
      released.add(event.pointerId);
    },
    onPointerCancelCapture: event => {
      const { held, released } = paneInput(event.currentTarget);
      held.delete(event.pointerId);
      released.delete(event.pointerId);
    },
    onLostPointerCapture: event => {
      const { held, released } = paneInput(event.currentTarget);
      held.delete(event.pointerId);
      if (!released.delete(event.pointerId)) forward("captureLost");
    },
    onKeyDownCapture: event => {
      if (event.key !== "Tab") paneInput(event.currentTarget).held.add(event.code || event.key);
    },
    onKeyUpCapture: event => void paneInput(event.currentTarget).held.delete(event.code || event.key),
  };
}

/** 🧩️ Serializes the exact action invocation used by the retained actor and ordinary plugin routes. */
export function encodeWindowActionInvocation(session: ActiveSession, action: ActionDescriptor, extraInstances: readonly Pick<ExtraWindowInstance, "id" | "windowKindId">[] = [], requestedWindowId?: string, expectedDocumentRevision?: string): string {
  return JSON.stringify(windowActionInvocation(session, action, extraInstances, requestedWindowId, expectedDocumentRevision));
}

/** 🎛️ Addresses an app-owned command to the selected app. */
export function appCommandInvocation(pluginId: string, app: AppDefinition, commandId: string, args: Readonly<Record<string, unknown>>): CommandInvocation {
  return {
    address: { owner: { app: { pluginId: invocationPluginIdV1(pluginId), appId: app.id } }, commandId },
    arguments: { ...args },
  };
}

/** 📤️ Serializes an app-owned command for handles with a text boundary. */
export function encodeAppCommandInvocation(pluginId: string, app: AppDefinition, commandId: string, args: Readonly<Record<string, unknown>>): string {
  return JSON.stringify(appCommandInvocation(pluginId, app, commandId, args));
}

/** 📋️ Tests whether an app explicitly opts into a host-pushed command. */
export function appOwnsCommand(app: AppDefinition, commandId: string): boolean {
  return (app.commands ?? []).some((command) => command.id === commandId);
}

/** 📄️ Tests whether the app's OWN declaration of a host-pushed command includes `pageCount`.
 * The shell still sends exactly those arguments (`page: 0`, `pageCount: 1`) as ONE pack-encoded
 * `handleCommand`. It does not cut the payload into 4 KiB JSON pages
 * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). */
export function appCommandTakesPageRun(app: AppDefinition, commandId: string): boolean {
  const command = (app.commands ?? []).find((entry) => entry.id === commandId);
  return (command?.args ?? []).some((arg) => arg.id === "pageCount");
}
//#endregion FrameworkOsShell
