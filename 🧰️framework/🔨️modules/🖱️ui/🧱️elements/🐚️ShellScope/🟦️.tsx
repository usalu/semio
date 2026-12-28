// #region 🧲️Header
// 💻️ framework/ui/elements/🫀️core/🐚️ShellScope/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header


// #region 🔌️Adapters
import * as React from "react";
import { type StoragePort, createBrowserStoragePort } from "../../🔨️modules/🗄️storage-port/🟦️.ts";
import { ephemeralBox, ephemeralSet } from "@semio-tech/framework-transient";
import { type UiLocale } from "../📚️I18n/🟦️.tsx";
import { createShellI18nInstance } from "../../🌐️i18n/🟦️.ts";
import { type UiI18nInstance } from "../../🌐️i18n/🔡️instance/🟦️.ts";
import { UiI18nProvider } from "../📚️I18n/⚛️context/🟦️.ts";
import { type MergeMode } from "@semio-tech/framework-interaction";
// #endregion 🔌️Adapters

// #region 🐚️ShellScope
/** 🪟️ Persistent selection gesture settings for one window instance within one shell. */
export interface SelectionModeStore {
  get(): MergeMode;
  set(mode: MergeMode): void;
  /** 👂️ Registers a callback invoked whenever `set` changes the mode. Returns an unsubscribe function. */
  subscribe(callback: () => void): () => void;
}

function createSelectionModeStore(): SelectionModeStore {
  let mode: MergeMode = "replace";
  const subscribers = new Set<() => void>();
  return {
    get: () => mode,
    set: (next) => {
      if (next === mode) return;
      mode = next;
      for (const callback of subscribers) callback();
    },
    subscribe: (callback) => {
      subscribers.add(callback);
      return () => subscribers.delete(callback);
    },
  };
}

/** 🧰️ Per-mounted-`FrameworkOsShell` scope — the seam every document-global mechanism (element
 * ids, theming, i18n, keybindings, storage, portals, ...) threads through so several shells can coexist
 * on one page. Populated incrementally: theming/i18n/keyboard fields land with their own waves. */
export interface ShellScope {
  readonly shellId: string;
  /** 🌳️ The shell's own root element (the `.semio-scope` div `FrameworkOsShell` renders into). */
  readonly rootRef: { current: HTMLElement | null };
  /** 🥞️ Fixed-position overlay layer, last child of the shell root — the portal target for menus, drag
   * ghosts, and dialogs so they never escape to `document.body` and collide with another shell. */
  readonly portalLayerRef: { current: HTMLElement | null };
  readonly storage: StoragePort;
  /** 👪️ True only for the shell `bootFrameworkOs` mounts as the sole app on its own page — gates the
   * handful of behaviors that are legitimately page-global (document title, browser history sync). */
  readonly ownsPage: boolean;
  /** 🔍️ `querySelector` scoped to this shell's root, replacing document-wide lookups. */
  query(selector: string): HTMLElement | null;
  /** 🔎️ `querySelectorAll` scoped to this shell's root, replacing document-wide lookups. */
  queryAll(selector: string): HTMLElement[];
  selection(windowId: string | null): SelectionModeStore;
  retireSelections(retired: (windowId: string) => boolean): void;
  /** 🥚️ This shell's own translation instance (see `createShellI18nInstance`) — `useUiTranslation`/`useLabel`
   * pick it up automatically via the nearest {@link UiI18nProvider} ancestor (`ShellScopeProvider` renders one
   * around its subtree), so no call site outside `ShellScope` plumbing itself needs to change. */
  readonly i18n: UiI18nInstance;
}

const shellScopeAutoIdSeq = ephemeralBox("framework.modules.ui.elements.core.ShellScope.component.tsx.shellScopeAutoIdSeq", 0);

/** 🆕️ Creates a fresh {@link ShellScope}. Call once per shell mount (e.g. from a lazy `useState`
 * initializer) — the scope's identity must stay stable for the shell instance's lifetime. */
export function createShellScope(options: { readonly shellId?: string; readonly storage: StoragePort; readonly ownsPage?: boolean; readonly initialLocale: UiLocale }): ShellScope {
  const selections = new Map<string | null, SelectionModeStore>();
  const shellId = options.shellId ?? `shell-${(shellScopeAutoIdSeq.current += 1)}`;
  const rootRef: { current: HTMLElement | null } = { current: null };
  const portalLayerRef: { current: HTMLElement | null } = { current: null };
  return {
    shellId,
    rootRef,
    portalLayerRef,
    storage: options.storage,
    ownsPage: options.ownsPage ?? false,
    query: (selector) => rootRef.current?.querySelector<HTMLElement>(selector) ?? null,
    queryAll: (selector) => (rootRef.current ? Array.from(rootRef.current.querySelectorAll<HTMLElement>(selector)) : []),
    selection(windowId) {
      const current = selections.get(windowId);
      if (current) return current;
      const store = createSelectionModeStore();
      selections.set(windowId, store);
      return store;
    },
    retireSelections(retired) {
      for (const id of selections.keys()) {
        if (id !== null && retired(id)) selections.delete(id);
      }
    },
    i18n: createShellI18nInstance(options.initialLocale),
  };
}

/** 🪪️ The page's one shell-scope context, held in the global symbol registry so every evaluation of this module shares it.
 * A second evaluation — the module served again under another URL while a page keeps its mounted providers, as a dev serve
 * does across its reloads — otherwise created a second context that no mounted `ShellScopeProvider` provides, and its hooks
 * threw `useShellScope called outside a ShellScopeProvider` at `FrameworkOsShellInner`, whose one render site is inside its
 * provider (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING follow-up 3, e2e finding 4). Each shell still provides its own
 * scope value; only the context identity is page-wide. */
const SHELL_SCOPE_CONTEXT_KEY = Symbol.for("semio.ui.elements.ShellScope.context");

function pageShellScopeContext(): React.Context<ShellScope | null> {
  const registry = globalThis as unknown as Record<symbol, React.Context<ShellScope | null> | undefined>;
  return (registry[SHELL_SCOPE_CONTEXT_KEY] ??= React.createContext<ShellScope | null>(null));
}

export const ShellScopeContext = pageShellScopeContext();

/** 🌐️ Also wraps `children` in a {@link UiI18nProvider} bound to `scope.i18n` — the only wiring
 * `useUiTranslation`/`useLabel` need to resolve this shell's own translations instead of the shared
 * `uiI18n` instance; no call site elsewhere changes. */
export function ShellScopeProvider({ scope, children }: { readonly scope: ShellScope; readonly children: React.ReactNode }): React.ReactElement {
  return React.createElement(ShellScopeContext.Provider, { value: scope }, React.createElement(UiI18nProvider, { instance: scope.i18n }, children));
}

/** 📖️ Reads the enclosing shell's scope — throws outside a {@link ShellScopeProvider} rather than
 * silently falling back to page-global state, so a missing provider fails loudly during development. */
export function useShellScope(): ShellScope {
  const scope = React.useContext(ShellScopeContext);
  if (!scope) throw new Error("useShellScope called outside a ShellScopeProvider");
  return scope;
}

/** ❓️ Like {@link useShellScope} but returns `null` outside a provider — for the rare leaf element
 * usable both inside a shell and standalone (e.g. a docs-site embed of a single component). */
export function useShellScopeOptional(): ShellScope | null {
  return React.useContext(ShellScopeContext);
}

/** 🗄️ Falls back to a plain (unnamespaced) browser storage port for the handful of standalone
 * hooks (`useUiTerminology`, `setUiLocale`, …) usable both inside a `ShellScopeProvider` and outside one
 * (a "TS-native product" that hasn't been wrapped yet) — matches pre-scoping behavior for the latter. */
export function shellScopeStorageOrBrowserFallback(scope: ShellScope | null): StoragePort {
  return scope?.storage ?? createBrowserStoragePort();
}

/** 🪟️ The ONE host every floating surface (select/dropdown/context menu, popover, tooltip hint,
 * dialog, command palette, drag ghost) mounts into. It MUST be the enclosing shell's own portal layer,
 * because appearance is a SCOPE, not a document flag: `applyElementsSurfaceChromeAppearanceDom` paints
 * `.dark` (and `--base`/`--foreground`) on the shell's `.semio-scope` root and leaves
 * `document.documentElement` on the light palette, so a surface portaled to `document.body` inherits
 * the light appearance's `--foreground`/`--base` and paints light-on-dark — measured at 1.19:1 on the
 * navbar example picker over the dark generation3d shell (ticket 26/09/09 PROCEDURAL-3D-END-TO-END,
 * `📓️popover-contrast-2026-09-14.md`). `document.body` stays the fallback ONLY for a surface rendered
 * outside any shell (storybook, a single-element unit test), where `documentElement` IS the scope.
 * @see https://drafts.csswg.org/css-variables/#cycles — inherited custom properties resolve against the
 * computed value of the DOM parent, so the portal target alone decides which appearance a surface reads. */
export function useShellFloatingSurfaceHost(): HTMLElement | null {
  const scope = useShellScopeOptional();
  const layer = scope?.portalLayerRef.current ?? null;
  const [, resolveAfterAttach] = React.useState(0);
  React.useEffect(() => {
    if ((scope?.portalLayerRef.current ?? null) !== layer) resolveAfterAttach((generation) => generation + 1);
  }, [layer, scope]);
  return layer ?? (typeof document === "undefined" ? null : document.body);
}
// #endregion 🐚️ShellScope

// #region 🐚️ShellActivity
/** 🎯️ Which registered shell root most recently received a `pointerdown`/`focusin` — generalizes
 * the `🪟️WindowChrome` region's `surfaceActiveRoots` tracker (which does the same thing for
 * panel/pane/window activity within ONE page) to the shell level, so a page hosting several mounted
 * shells can tell which one the user is actually interacting with. */
const shellActivityRoots = ephemeralSet<HTMLElement>("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivityRoots");
const shellSubscribers = ephemeralBox("framework.ui.shell.rootRegistrations", new WeakMap<HTMLElement, number>());
const activeShellRootValue = ephemeralBox<HTMLElement | null>("framework.modules.ui.elements.core.ShellScope.component.tsx.activeShellRootValue", null);
const shellActivitySubscribers = ephemeralSet<() => void>("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivitySubscribers");
const shellActivityListenersInstalled = ephemeralBox("framework.modules.ui.elements.core.ShellScope.component.tsx.shellActivityListenersInstalled", false);

function setActiveShellRoot(next: HTMLElement | null): void {
  if (activeShellRootValue.current === next) return;
  activeShellRootValue.current = next;
  shellActivitySubscribers.forEach((notify) => notify());
}

function resolveActiveShellRoot(target: EventTarget | null): HTMLElement | null {
  let node: Node | null = target instanceof Node ? target : null;
  while (node) {
    if (node instanceof HTMLElement && shellActivityRoots.has(node)) return node;
    node = node.parentNode;
  }
  return null;
}

function installShellActivityListeners(): void {
  if (shellActivityListenersInstalled.current || typeof document === "undefined") return;
  shellActivityListenersInstalled.current = true;
  const onActivity = (event: Event) => {
    const root = resolveActiveShellRoot(event.target);
    if (root) setActiveShellRoot(root);
  };
  document.addEventListener("pointerdown", onActivity, true);
  document.addEventListener("focusin", onActivity, true);
}

/** 📌️ Registers `root` as a candidate "active shell" — called once per mounted `FrameworkOsShell`.
 * The first (and, on a single-shell page, only) registered root starts active so keyboard dispatch works
 * immediately, before any pointer/focus activity. Returns an unregister function. */
export function registerShellActivityRoot(root: HTMLElement): () => void {
  installShellActivityListeners();
  const counts = shellSubscribers.current;
  counts.set(root, (counts.get(root) ?? 0) + 1);
  shellActivityRoots.add(root);
  if (activeShellRootValue.current === null) setActiveShellRoot(root);
  let registered = true;
  return () => {
    if (!registered) return;
    registered = false;
    const remaining = (counts.get(root) ?? 1) - 1;
    if (remaining > 0) {
      counts.set(root, remaining);
      return;
    }
    counts.delete(root);
    shellActivityRoots.delete(root);
    if (activeShellRootValue.current === root) setActiveShellRoot(shellActivityRoots.values().next().value ?? null);
  };
}

/** 👑️ The shell root most recently interacted with, among registered roots — `null` before any
 * shell has registered. */
export function activeShellRoot(): HTMLElement | null {
  return activeShellRootValue.current;
}

/** 🎯️ The innermost editor owns a direct event. Page-level shortcuts follow the active shell. */
export function shellOwnsInputV1(root: HTMLElement | null, target: EventTarget | null): boolean {
  if (!root || !target) return false;
  const page = root.ownerDocument;
  if (target === page.defaultView || target === page || target === page.body || target === page.documentElement) return activeShellRoot() === root;
  const owner = resolveActiveShellRoot(target);
  if (owner) return owner === root;
  if (!(target instanceof Element)) return false;
  const scope = target.closest("[data-shell-id]");
  return scope ? scope === root.closest("[data-shell-id]") : root.contains(target);
}

/** ✅️ True when `rootRef.current` is the page's {@link activeShellRoot} — re-renders on activity
 * changes so shell-gated hotkeys (introduction Next/Back/Skip, …) enable/disable with focus instead of
 * reading a stale snapshot once at mount. Outside any registered shell, returns true so single-shell /
 * storybook call sites keep working without an activity root. */
export function useIsActiveShellRoot(rootRef: { readonly current: HTMLElement | null }): boolean {
  return React.useSyncExternalStore(
    (onStoreChange) => {
      shellActivitySubscribers.add(onStoreChange);
      return () => {
        shellActivitySubscribers.delete(onStoreChange);
      };
    },
    () => {
      const root = rootRef.current;
      if (!root || shellActivityRoots.size === 0) return true;
      return activeShellRootValue.current === root;
    },
    () => true,
  );
}

/** 🚦️ When a listener is asked for a key: the reserved shortcuts first, then the shortcuts, the typed line only after every shortcut has had the chance to take it. */
export type ShellKeyTurn = "reserved" | "shortcut" | "typing";

const shellKeyListeners: Readonly<Record<ShellKeyTurn, Set<(event: KeyboardEvent) => void>>> = { reserved: new Set(), shortcut: new Set(), typing: new Set() };

/** 🚏️ Asks every listener of one turn. */
const askShellKeyTurn = (turn: ShellKeyTurn) => (event: Event): void => {
  for (const ask of [...shellKeyListeners[turn]]) ask(event as KeyboardEvent);
};

/** 🚉️ The one `keydown` listener of all shells per turn: the turn decides who is asked first, never the order in which listeners subscribed. */
const dispatchShellKeydown: Readonly<Record<ShellKeyTurn, (event: Event) => void>> = { reserved: askShellKeyTurn("reserved"), shortcut: askShellKeyTurn("shortcut"), typing: askShellKeyTurn("typing") };

/**
 * ⌨️ A `keydown` listener gated to one shell and asked in its `turn`: fires `handler` only when the
 * event's target is inside `rootRef.current`, or — for a keystroke that lands on `document`/`body` with
 * nothing focused (the common case for a global hotkey) — when this shell is {@link activeShellRoot}.
 * The root and the handler are read when the key arrives, so a root attached or replaced after the last render is heard.
 * A handler that takes a key calls `preventDefault()`; the later ones ask `defaultPrevented`.
 * `typing` is for a handler that takes the printable keys nobody claimed: it listens on `window`, behind every shortcut on
 * `document`, whichever of them registered last.
 * `reserved` is for the few document shortcuts that must beat the browser and every field: it listens in the capture phase.
 */
export function useShellKeydown(rootRef: { readonly current: HTMLElement | null }, handler: (event: KeyboardEvent) => void, turn: ShellKeyTurn = "shortcut"): void {
  const handlerRef = React.useRef(handler);
  handlerRef.current = handler;
  const rootRefRef = React.useRef(rootRef);
  rootRefRef.current = rootRef;
  const activityRef = React.useRef<Readonly<{ root: HTMLElement; release: () => void }> | null>(null);
  const follow = React.useCallback((root: HTMLElement | null) => {
    if ((activityRef.current?.root ?? null) === root) return;
    activityRef.current?.release();
    activityRef.current = root ? { root, release: registerShellActivityRoot(root) } : null;
  }, []);
  React.useEffect(() => follow(rootRefRef.current.current));
  React.useEffect(() => {
    const ask = (event: KeyboardEvent): void => {
      const root = rootRefRef.current.current;
      follow(root);
      if (!shellOwnsInputV1(root, event.target)) return;
      handlerRef.current(event);
    };
    const listening = turn === "shortcut" ? document : window;
    const capture = turn === "reserved";
    shellKeyListeners[turn].add(ask);
    listening.addEventListener("keydown", dispatchShellKeydown[turn], capture);
    return () => {
      shellKeyListeners[turn].delete(ask);
      follow(null);
      if (shellKeyListeners[turn].size === 0) listening.removeEventListener("keydown", dispatchShellKeydown[turn], capture);
    };
  }, [turn, follow]);
}

/** 🕳️ Stable no-op root for {@link useShellKeydown} call sites rendered outside a `ShellScopeProvider` (unit tests, storybook) — the hook's `if (!root) return;` guard makes this permanently inert rather than throwing. */
export const NULL_SHELL_ROOT_REF: { readonly current: HTMLElement | null } = { current: null };
// #endregion 🐚️ShellActivity
