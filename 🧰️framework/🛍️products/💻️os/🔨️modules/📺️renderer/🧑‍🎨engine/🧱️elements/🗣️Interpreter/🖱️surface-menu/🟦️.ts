/** 🖱️ The scene-host context menu contract: the shell fallback context, the surface menu title keys and opener, the app keybinding context and hooks, and the mapping of plugin menu specs onto menu rows.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}, which re-exports its public names; `ShellHost` re-exports the keybinding hooks and `World3dHost` re-exports `mapContextMenuSpecs`, so import specifiers stay unchanged while `NodeGraph` reads them here.
 */

import { captureEditorSurfaceOwner, editorOwnsEscape } from "../../⌨️editor-input/🟦️.ts";
import { useLocalDocumentOwnerV1 } from "../🧭️local-document-owner/🟦️.ts";
import { createContext, useCallback, useContext, useLayoutEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { keybindingControlIdV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { formatKeybindingShortcut, useUiKeybindingsByControlId, type ContextMenuItem, type UiTranslationKey } from "@semio-tech/ui-react";
import { isIconName } from "@semio-tech/framework/assets";
import type { ContextMenuItemSpec, PluginContextMenuRequest } from "@semio-tech/framework";
import { contextMenuGroupLabel } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { WindowInstanceIdContext, wireLabel } from "../🌉️scene-host-contract/🟦️.ts";
import { asPersonChoice } from "../🙋️person-choice/🟦️.ts";

export const ShellContextMenuFallbackContext = createContext<((windowId?: string | null) => ContextMenuItem[]) | undefined>(undefined);

export function useShellContextMenuFallback(): (() => ContextMenuItem[]) | undefined {
  const fallback = useContext(ShellContextMenuFallbackContext);
  const windowId = useContext(WindowInstanceIdContext);
  return useMemo(() => fallback && (() => fallback(windowId)), [fallback, windowId]);
}

export type SurfaceContextMenuResult = {
  readonly items: ContextMenuItem[];
  readonly titleKey: UiTranslationKey;
};

export const contextMenuSurfaceTitleKeys = {
  blockList: "ui.surfaceContextMenu.step",
  board2d: "ui.surfaceContextMenu.board",
  canvas2d: "ui.surfaceContextMenu.canvas",
  diffView: "ui.surfaceContextMenu.diff",
  eventFeed: "ui.surfaceContextMenu.event",
  graphTimeline: "ui.surfaceContextMenu.history",
  inkCanvas: "ui.surfaceContextMenu.ink",
  nodeGraph: "ui.surfaceContextMenu.flow",
  paint2d: "ui.surfaceContextMenu.paint",
  table: "ui.surfaceContextMenu.row",
  textEditor: "ui.surfaceContextMenu.editor",
  tiledMap: "ui.surfaceContextMenu.map",
  virtualFileSystem: "ui.surfaceContextMenu.file",
  world3d: "ui.surfaceContextMenu.scene",
} as const satisfies Record<string, UiTranslationKey>;

const contextMenuTargetTitleKeys = {
  architecture: "ui.surfaceContextMenu.architecture",
  attraction: "ui.surfaceContextMenu.attraction",
  block: "ui.surfaceContextMenu.block",
  edge: "ui.surfaceContextMenu.edge",
  entry: "ui.surfaceContextMenu.entry",
  feature: "ui.surfaceContextMenu.feature",
  group: "ui.surfaceContextMenu.group",
  handle: "ui.surfaceContextMenu.handle",
  layer: "ui.surfaceContextMenu.layer",
  node: "ui.surfaceContextMenu.node",
  object: "ui.surfaceContextMenu.object",
  part: "ui.surfaceContextMenu.part",
  path: "ui.surfaceContextMenu.path",
  pixel: "ui.surfaceContextMenu.pixel",
  position: "ui.surfaceContextMenu.position",
  reference: "ui.surfaceContextMenu.reference",
  route: "ui.surfaceContextMenu.route",
  row: "ui.surfaceContextMenu.row",
  slider: "ui.surfaceContextMenu.slider",
  vortex: "ui.surfaceContextMenu.vortex",
} as const satisfies Record<string, UiTranslationKey>;

export function surfaceContextMenuTitleKey(request: PluginContextMenuRequest): UiTranslationKey {
  const hitDomain = request.surface?.hits?.[0]?.domain;
  if (hitDomain && hitDomain in contextMenuTargetTitleKeys) return contextMenuTargetTitleKeys[hitDomain as keyof typeof contextMenuTargetTitleKeys];
  const surfaceKind = request.surface?.kind;
  if (surfaceKind && surfaceKind in contextMenuSurfaceTitleKeys) return contextMenuSurfaceTitleKeys[surfaceKind as keyof typeof contextMenuSurfaceTitleKeys];
  return "ui.surfaceContextMenu.workspace";
}

/** 🎯️ Where a surface's picks go: the interaction domain and granularity its items select under. */
export type ContextPickTargetV1 = { readonly domainId: string; readonly granularity: string };

/** 👆️ The selection a right-click or menu key makes before its menu opens: the pointed item alone when it is not selected yet, none when it already is (a multi-selection stays). */
export function contextPickV1(pick: ContextPickTargetV1 | null | undefined, hitId: string | null | undefined, selected: readonly string[]): { readonly action: "interactionSelect"; readonly args: { readonly domainId: string; readonly targets: string; readonly merge: "replace"; readonly method: "pick" } } | null {
  if (!pick || !hitId || selected.includes(hitId)) return null;
  return { action: "interactionSelect", args: { domainId: pick.domainId, targets: JSON.stringify([{ granularity: pick.granularity, id: hitId }]), merge: "replace", method: "pick" } };
}

export async function openSurfaceContextMenu(
  requestContextMenu: ((request: PluginContextMenuRequest) => Promise<readonly ContextMenuItemSpec[]>) | undefined,
  request: PluginContextMenuRequest,
  mapSpecs: (specs: readonly ContextMenuItemSpec[]) => ContextMenuItem[],
  shellFallback: (() => ContextMenuItem[]) | undefined,
): Promise<SurfaceContextMenuResult> {
  const titleKey = surfaceContextMenuTitleKey(request);
  if (!requestContextMenu) return { items: shellFallback?.() ?? [], titleKey };
  try {
    return { items: mapSpecs(await requestContextMenu(request)), titleKey };
  } catch {
    return { items: [], titleKey };
  }
}

type BindSurfaceMenu = (items: readonly ContextMenuItem[]) => ContextMenuItem[];

function bindSurfaceMenu(items: readonly ContextMenuItem[], owns: () => boolean): ContextMenuItem[] {
  return items.map(({ onSelect, onHover, onHoverEnd, children, ...item }) => ({
    ...item,
    onSelect: onSelect && (event => { if (owns()) onSelect(event); }),
    onHover: onHover && (() => { if (owns()) onHover(); }),
    onHoverEnd: onHoverEnd && (() => { if (owns()) onHoverEnd(); }),
    children: children && bindSurfaceMenu(children, owns),
  }));
}

type SurfaceMenuOpener = (...args: Parameters<typeof openSurfaceContextMenu>) => Promise<SurfaceContextMenuResult | null>;

/** 🪟️ Addresses a request to the mounted pane and retires it on dismissal, replacement or a newer request. */
export function useWindowSurfaceMenuV1(controller: string | object, surfaceId: string, enabled: boolean | "local" = true, reset?: (empty: null) => void) {
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const ownerId = useLocalDocumentOwnerV1()?.id;
  const pending = useRef<(() => void) | null>(null);
  const revision = useRef(0);
  useLayoutEffect(() => {
    reset?.(null);
    return () => {
      revision.current++;
      pending.current?.();
    };
  }, [controller, surfaceId, enabled, ownerId, windowInstanceId, reset]);
  return useCallback(async (host: Element | null, prepare: (open: SurfaceMenuOpener, current: () => boolean, bind: BindSurfaceMenu) => Promise<void>, focusTarget?: HTMLElement, ownsContent?: () => boolean) => {
    pending.current?.();
    if (!enabled || !host) return;
    reset?.(null);
    const view = host.ownerDocument.defaultView;
    const dismiss = () => {
      view?.removeEventListener("focusin", focus, true);
      view?.removeEventListener("pointerdown", dismiss, true);
      view?.removeEventListener("keydown", key, true);
      view?.removeEventListener("blur", dismiss);
      focusTarget?.removeEventListener("blur", dismiss);
      if (pending.current === dismiss) pending.current = null;
    };
    const key = (event: KeyboardEvent) => {
      if (editorOwnsEscape(host, event)) dismiss();
    };
    const attached = captureEditorSurfaceOwner(host, host);
    const focus = (event: FocusEvent) => {
      if (!(event.target instanceof Element) || !attached(event.target)) dismiss();
    };
    pending.current = dismiss;
    view?.addEventListener("focusin", focus, true);
    view?.addEventListener("pointerdown", dismiss, true);
    view?.addEventListener("keydown", key, true);
    view?.addEventListener("blur", dismiss);
    focusTarget?.addEventListener("blur", dismiss);
    const token = ++revision.current;
    const owns = () => revision.current === token && attached() && (ownsContent?.() ?? true);
    const current = () => pending.current === dismiss && owns();
    const bind: BindSurfaceMenu = items => bindSurfaceMenu(items, owns);
    const open: SurfaceMenuOpener = async (requestMenu, request, map, fallback) => {
      if (!current()) return null;
      const result = await openSurfaceContextMenu(requestMenu, { ...request, windowInstanceId: windowInstanceId ?? undefined }, map, fallback);
      return current() ? { ...result, items: bind(result.items) } : null;
    };
    try {
      await prepare(open, current, bind);
    } finally {
      dismiss();
    }
  }, [enabled, windowInstanceId, reset]);
}

const EMPTY_KEYS_BY_ACTION_ID = new Map<string, string>();

/** ⌨️ Last-wins app keybindings for enriching context-menu shortcut labels in scene hosts. */
export const AppKeybindingsContext = createContext<ReadonlyMap<string, string>>(EMPTY_KEYS_BY_ACTION_ID);

/** ⌨️ Resolves action→keys bindings from the nearest {@link AppKeybindingsContext} provider. */
export function useAppKeybindingsByActionId(): ReadonlyMap<string, string> {
  return useContext(AppKeybindingsContext);
}

/** ⌨️ One app keybinding as the manifest declares it: its chord and the action it dispatches, with the arguments it passes. */
export type AppArgumentKeybindingV1 = { readonly keys: string; readonly action: { readonly action: string; readonly args?: unknown } };

/** ⌨️ The app's keybindings, for menu rows that carry arguments. */
export const AppArgumentKeybindingsContext = createContext<readonly AppArgumentKeybindingV1[]>([]);

/** ⌨️ The chord of a menu row that dispatches `action` with `args`: the binding of that action whose arguments the row all carries with equal values, the most specific one winning; none otherwise. */
export function argumentShortcutKeysV1(bindings: readonly AppArgumentKeybindingV1[], action: string, args: unknown): string | undefined {
  const row = args !== null && typeof args === "object" ? (args as Readonly<Record<string, unknown>>) : {};
  let best: { readonly keys: string; readonly size: number } | undefined;
  for (const binding of bindings) {
    if (binding.action.action !== action || binding.action.args === null || typeof binding.action.args !== "object") continue;
    const entries = Object.entries(binding.action.args as Readonly<Record<string, unknown>>);
    if (entries.length > (best?.size ?? 0) && entries.every(([name, value]) => JSON.stringify(row[name]) === JSON.stringify(value))) best = { keys: binding.keys, size: entries.length };
  }
  return best?.keys;
}

/** 🖱️ Maps program context-menu specs with app keybinding shortcut enrichment. */
export function useMapContextMenuSpecs(dispatch: (action: string, args?: Record<string, unknown>) => void) {
  const map = useSurfaceMenuMapper();
  return useCallback((specs: readonly ContextMenuItemSpec[]) => map(specs, dispatch), [map, dispatch]);
}

/** 🪟️ Binds shortcuts once while each menu request supplies its own action recipient. */
export function useSurfaceMenuMapper() {
  const keysByActionId = useAppKeybindingsByActionId();
  const declaredBindings = useContext(AppArgumentKeybindingsContext);
  const controlBindings = useUiKeybindingsByControlId();
  const argumentBindings = useMemo(
    () =>
      declaredBindings.map((binding) => {
        const controlId = keybindingControlIdV1(binding.action.action, binding.action.args);
        return controlId === binding.action.action ? binding : { ...binding, keys: controlBindings.get(controlId) ?? binding.keys };
      }),
    [declaredBindings, controlBindings],
  );
  return useCallback((specs: readonly ContextMenuItemSpec[], dispatch: Parameters<typeof mapContextMenuSpecs>[1]) => mapContextMenuSpecs(specs, dispatch, keysByActionId, argumentBindings), [keysByActionId, argumentBindings]);
}

/** 🖱️ Maps plugin-authored {@link ContextMenuItemSpec} rows onto UI {@link ContextMenuItem} rows, binding select/hover to host `dispatch`.
 *
 * 🗂️ A `menu.group.<category>` row travels from the guest with `label: undefined` by contract — the
 * taxonomy is chrome vocabulary the SHELL owns, not app vocabulary (`plugin/🦀️.rs`'s `Menu::group`,
 * asserted by `plugin-runtime-plugin-builder-contract`'s "group rows travel with no label"). So the
 * label is resolved here from the same EN/DE `ui.ribbon.parent.*` bundle the ribbon reads, exactly
 * like the wgpu target's `shell_context_menu_item_from_spec` does through `ribbon_parent_label` —
 * including its default folder icon. Without this the React shell rendered the raw ids
 * (`menu.group.history`, `menu.group.selection`, …), measured 2026-09-09 21:05. */
export function mapContextMenuSpecs(
  specs: readonly ContextMenuItemSpec[] | null | undefined,
  dispatch: (action: string, args?: Record<string, unknown>) => void,
  keysByActionId?: ReadonlyMap<string, string>,
  argumentBindings: readonly AppArgumentKeybindingV1[] = [],
): ContextMenuItem[] {
  return (specs ?? []).map((spec) => {
    const boundKeys = !spec.action ? undefined : spec.args ? argumentShortcutKeysV1(argumentBindings, spec.action, spec.args) : keysByActionId?.get(spec.action);
    const shortcut = spec.shortcut ?? (boundKeys ? formatKeybindingShortcut(boundKeys) : undefined);
    const groupLabel = spec.label === undefined ? contextMenuGroupLabel(spec.id) : undefined;
    return {
      id: spec.id,
      action: spec.action,
      label: spec.label === undefined ? groupLabel : wireLabel(spec.label),
      icon: spec.icon && isIconName(spec.icon) ? spec.icon : groupLabel === undefined ? undefined : "folder",
      color: spec.color,
      shortcut,
      disabled: spec.disabled,
      reason: spec.disabled && spec.reason ? wireLabel(spec.reason) : undefined,
      separator: spec.separator,
      checked: spec.checked,
      destructive: spec.destructive,
      onSelect: spec.action
        ? (event) => {
            const clientX = event && "clientX" in event && typeof event.clientX === "number" ? event.clientX : undefined;
            const clientY = event && "clientY" in event && typeof event.clientY === "number" ? event.clientY : undefined;
            const pointArgs = (spec.action === "openVortexSuggestions" || spec.action === "openHandleSuggestions") && clientX != null && clientY != null ? { x: clientX, y: clientY } : undefined;
            asPersonChoice(() => dispatch(spec.action!, { ...spec.args, ...pointArgs }));
          }
        : undefined,
      onHover: spec.hoverAction ? () => dispatch(spec.hoverAction!, spec.hoverArgs) : undefined,
      children: spec.children?.length ? mapContextMenuSpecs(spec.children, dispatch, keysByActionId, argumentBindings) : undefined,
    };
  });
}
