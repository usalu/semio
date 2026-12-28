// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/spawned-program/component.ts
/** 🪟️ A spawned program as a FIRST-CLASS member of the shell session — as an OWNED unit: no
 * React, no shell imports, so a law can drive the whole projection without building the shell's
 * element graph (the separation `⌨️window-scope` and `📌️panel` already keep).
 *
 * 🏁️ What this exists for: the React shell derived every window instance it shows from
 * `sessionWindowInstances(session.app, …)` alone, while `spawnProgram` put the spawned app in the
 * host panel and never made it the session. So a foreign program opened from the palette was
 * instantiated, focused and breadcrumbed — with NO windows: the canvas pruned the host app's leaves
 * against a window list that no longer contained them and painted "Drag windows from Display in the
 * navbar", and the Display menu offered the LANDING app's window kinds.
 * Measured 2026-09-20 on the real `s` host (ticket 26/09/18, slice S4 §5.2 → S5).
 *
 * 🧭️ The model is the wgpu shell's: one program owns the canvas at a time, it owns EVERY window kind
 * it declares, and the shell's window-scoped rules (active window, per-window utilities, the Actions
 * rail, chords) address that program's instances. The difference is only that React keeps the host
 * session mounted underneath instead of retiring it, so the ids must be namespaced per spawned
 * instance — two spawned instances of the same app declare the same window kinds. */
// #endregion 🧲️Header

import { type WindowLayoutNode, windowIdOf } from "@semio-tech/ui-layout";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";

//#region 🪟️SpawnedWindowIdentity
/** 🪟️ Separates a spawned instance's own id from the window KIND id it owns. `::` is refused by
 * `isSpacePanelState`'s identifier rule for neither half, so the split is done against the known
 * spawned ids ({@link spawnedIdOfWindowInstanceV1}) rather than by scanning for the separator. */
const SPAWNED_WINDOW_SEPARATOR = "::";

/** 🪟️ A window kind, reduced to what a window instance needs from it. */
export type SpawnedWindowKindV1 = { readonly id: string; readonly bodyKey: string };

/** 🪟️ One live window instance of a spawned program — the same triple
 * `sessionWindowInstances` yields for the session's own app, so every consumer reads one shape. */
export type SpawnedWindowInstanceV1 = { readonly id: string; readonly bodyKey: string; readonly windowKindId: string };

/** 🪟️ The shell-wide window instance id of one window kind of one spawned instance. */
export function spawnedWindowInstanceIdV1(spawnedId: string, windowKindId: string): string {
  return `${spawnedId}${SPAWNED_WINDOW_SEPARATOR}${windowKindId}`;
}

/** 🪟️ A window instance a program's OWN default layout declares beyond the one-per-kind instances — a
 * named instance of one of its window kinds (puzzle3d's `puzzle3d-main-top` / `-front` / `-right` /
 * `-perspective` views of kind `puzzle3d-main`). The id is the one the GUEST knows. */
export type SpawnedDeclaredInstanceV1 = { readonly id: string; readonly windowKindId: string };

/** 🪟️ Every window instance a spawned program contributes to the session, in declaration order — one
 * per window kind, then every instance its own default layout declares, exactly the set
 * `sessionWindowInstances` yields for a session app seeded from the same layout. Declared instances of a
 * kind the program does not declare, or that collide with a kind id, are skipped.
 *
 * 🧯️ Before declared instances belonged here, a program whose default layout names only instances (the
 * four puzzle3d views) opened with every leaf pruned — "Drag windows from Display in the navbar" — and its
 * seeded active window stayed the raw `puzzle3d-main-top`, so every later window-scoped shell note was
 * refused with "That window is no longer open." (measured inside `s`, ticket 26/09/23 S15). */
export function spawnedProgramWindowInstancesV1(spawnedId: string, windowKinds: readonly SpawnedWindowKindV1[], declaredInstances: readonly SpawnedDeclaredInstanceV1[] = []): readonly SpawnedWindowInstanceV1[] {
  return spawnedGuestWindowInstancesV1(windowKinds, declaredInstances).map((instance) => ({ ...instance, id: spawnedWindowInstanceIdV1(spawnedId, instance.id) }));
}

/** 🪟️ The same instances under the ids the GUEST knows — what a refresh request and a dispatched view
 * state address. */
export function spawnedGuestWindowInstancesV1(windowKinds: readonly SpawnedWindowKindV1[], declaredInstances: readonly SpawnedDeclaredInstanceV1[] = []): readonly SpawnedWindowInstanceV1[] {
  const bodyKeyByKindId = new Map(windowKinds.map((kind) => [kind.id, kind.bodyKey] as const));
  const seen = new Set<string>(bodyKeyByKindId.keys());
  const declared = declaredInstances.flatMap((instance) => {
    const bodyKey = bodyKeyByKindId.get(instance.windowKindId);
    if (bodyKey === undefined || seen.has(instance.id)) return [];
    seen.add(instance.id);
    return [{ id: instance.id, bodyKey, windowKindId: instance.windowKindId }];
  });
  return [...windowKinds.map((kind) => ({ id: kind.id, bodyKey: kind.bodyKey, windowKindId: kind.id })), ...declared];
}

/** 🪟️ The spawned instance a shell window id belongs to, or `null` for a session window. Resolved
 * against the live spawned ids so a spawned id containing the separator cannot mis-split, and the
 * LONGEST matching id wins for the same reason. */
export function spawnedIdOfWindowInstanceV1(windowId: string, spawnedIds: readonly string[]): string | null {
  let best: string | null = null;
  for (const spawnedId of spawnedIds) {
    if (!windowId.startsWith(`${spawnedId}${SPAWNED_WINDOW_SEPARATOR}`)) continue;
    if (best === null || spawnedId.length > best.length) best = spawnedId;
  }
  return best;
}

/** 🪦️ True when `windowId` is namespaced under a spawned program (`${id}::kind`) that is no longer in the live roster: the window belongs to a program that is gone, so nothing may be addressed through it. */
export function windowProgramGoneV1(windowId: string, spawnedIds: readonly string[]): boolean {
  return windowId.includes(SPAWNED_WINDOW_SEPARATOR) && spawnedIdOfWindowInstanceV1(windowId, spawnedIds) === null;
}

/** 🪟️ The guest's own window instance id a shell window id names within its spawned instance — a window
 * kind id, or an instance the program's default layout declares — or `null` when the id belongs to no
 * spawned instance. */
export function spawnedWindowKindOfInstanceV1(windowId: string, spawnedIds: readonly string[]): string | null {
  const spawnedId = spawnedIdOfWindowInstanceV1(windowId, spawnedIds);
  return spawnedId === null ? null : windowId.slice(spawnedId.length + SPAWNED_WINDOW_SEPARATOR.length);
}
/** 🪟️ The window id the GUEST knows, for a host window id. A spawned instance is a plugin instance
 * with exactly one set of windows, so its own window instance ids ARE the ids it declared — its window
 * kind ids and the instances its default layout names — the same identity a session app's windows have. The `${spawnedId}::` namespace is a HOST concern (two
 * spawned instances of one app must not collide in the layout, the utility map or the DOM), so it is
 * stripped at every boundary that speaks to the guest: the refresh request, the dispatched view
 * state, and the action invocation's `windowInstanceId`.
 *
 * 🧯️ Without this strip the guest is asked about a window it never declared, and
 * `undeclaredActionDiagnostic` drops the action with "no window kind declares it" — the exact shape
 * that made every foreign-kind verb unreachable. */
export function guestWindowIdV1(windowId: string | null | undefined, spawnedIds: readonly string[]): string | undefined {
  if (windowId === null || windowId === undefined) return undefined;
  return spawnedWindowKindOfInstanceV1(windowId, spawnedIds) ?? windowId;
}

/** 🌳️ The tree-window state one program is addressed with. A spawned window streams under its shell window id (`${spawnedId}::<guest window>`), so the session's own state must not carry it and a spawned program receives only its own windows, restated under the body key its guest window kind declares. `guestBodyKeyOf` maps the guest window id to that body key. */
export function treeWindowViewFieldsOfProgramV1<F extends { readonly treeWindows?: readonly { readonly bodyKey: string }[] }>(fields: F, spawnedId: string | null, spawnedIds: readonly string[], guestBodyKeyOf: (guestWindowId: string) => string | undefined): F {
  if (fields.treeWindows === undefined) return fields;
  const treeWindows = fields.treeWindows.flatMap((request) => {
    const owner = spawnedIdOfWindowInstanceV1(request.bodyKey, spawnedIds);
    if (spawnedId === null) return owner === null ? [request] : [];
    if (owner !== spawnedId) return [];
    const bodyKey = guestBodyKeyOf(request.bodyKey.slice(owner.length + SPAWNED_WINDOW_SEPARATOR.length));
    return bodyKey === undefined ? [] : [{ ...request, bodyKey }];
  });
  const { treeWindows: _dropped, ...rest } = fields;
  return (treeWindows.length > 0 ? { ...rest, treeWindows } : rest) as F;
}

/** 🧾️ What each spawned program's refresh passes agree on: the seed of the instance a program id currently stands for and the refresh cache built for that seed. Both are kept PER PROGRAM — one shared pair let the refresh of a background program (`stdio-office-3`) swap the seed under the pass of the program just opened (`stdio-office-4`), whose finished response was then dropped as stale and never asked for again: the editor stayed a skeleton until some unrelated refresh came by. */
export type SpawnedRefreshLedgerV1<C> = {
  /** 🌱️ Seats `seed` for the program `programId`, giving it a fresh cache when the seed changed, and returns that cache. */
  readonly enter: (programId: string, seed: string) => C;
  /** ✅️ Whether `seed` is still the one `programId` stands for — a pass whose seed moved on must not publish. */
  readonly current: (programId: string, seed: string) => boolean;
  /** 🧹️ Forgets every program that is no longer live. */
  readonly retire: (liveProgramIds: readonly string[]) => void;
};

export function createSpawnedRefreshLedgerV1<C>(fresh: () => C): SpawnedRefreshLedgerV1<C> {
  const entries = new Map<string, { readonly seed: string; readonly cache: C }>();
  return {
    enter: (programId, seed) => {
      const known = entries.get(programId);
      if (known?.seed === seed) return known.cache;
      const created = { seed, cache: fresh() };
      entries.set(programId, created);
      return created.cache;
    },
    current: (programId, seed) => entries.get(programId)?.seed === seed,
    retire: (liveProgramIds) => {
      for (const programId of [...entries.keys()]) if (!liveProgramIds.includes(programId)) entries.delete(programId);
    },
  };
}

/** 🪧️ The body key a panel tab of the program `spawnedId` streams its tree windows under: namespaced like its windows (`${spawnedId}::<bodyKey>`), because two programs declare the same `framework.history` body and a plain key would hand one program's open rows and windows to the other — and a plain key is never addressed to a spawned program at all ({@link treeWindowViewFieldsOfProgramV1}), so its nested windows stayed unanswered. `null` (the session's own app) keeps the plain key. */
export function spawnedPanelBodyKeyV1(spawnedId: string | null, bodyKey: string): string {
  return spawnedId === null ? bodyKey : spawnedWindowInstanceIdV1(spawnedId, bodyKey);
}

/** 🔎️ The guest body key a tree-window request addressed to a spawned program names once its namespace is stripped: the body of the window instance it spells, else the body key of one of the program's own panel tabs. */
export function spawnedGuestBodyKeyOfV1(windowInstances: readonly { readonly id: string; readonly bodyKey: string }[], panelBodyKeys: Iterable<string>): (guestId: string) => string | undefined {
  const panels = new Set(panelBodyKeys);
  return (guestId) => windowInstances.find((instance) => instance.id === guestId)?.bodyKey ?? (panels.has(guestId) ? guestId : undefined);
}

/** 🧭️ A shell-keyed record as ONE program knows it — the mode-level chrome (panel bodies, tool measures) of whichever
 * program owns the focused window. The session's own app keeps its plain keys; a spawned program's entries are stored
 * under `${spawnedId}::<id>` (two programs declare the same `framework.panel.toolRun` tab and the same `fill` tool) and
 * come back with that namespace stripped. `spawnedId === null` selects the entries that belong to no spawned program. */
export function programEntriesV1<T>(record: Readonly<Record<string, T>>, spawnedId: string | null, spawnedIds: readonly string[]): Record<string, T> {
  const entries: [string, T][] = [];
  for (const [key, value] of Object.entries(record)) {
    const owner = spawnedIdOfWindowInstanceV1(key, spawnedIds);
    if (owner !== spawnedId) continue;
    entries.push([owner === null ? key : key.slice(owner.length + SPAWNED_WINDOW_SEPARATOR.length), value]);
  }
  return Object.fromEntries(entries);
}

/** 🧭️ The entries a shell-keyed record holds after ONE program replaces its own slice with `entries` (already keyed the
 * way {@link programKeyedEntriesV1} stores them): every other program's entries stay as they are. The session's refresh
 * and a spawned program's refresh write the same panel-body and tool-measure records, and a writer replacing the whole
 * record erased the other program's ToolRun panel the moment its own refresh landed. */
export function withProgramEntriesV1<T>(record: Readonly<Record<string, T>>, spawnedId: string | null, spawnedIds: readonly string[], entries: readonly (readonly [string, T])[]): (readonly [string, T])[] {
  return [...Object.entries(record).filter(([key]) => spawnedIdOfWindowInstanceV1(key, spawnedIds) !== spawnedId), ...entries];
}

/** 🧭️ The inverse of {@link programEntriesV1}: one program's own entries under the shell's key for them. */
export function programKeyedEntriesV1<T>(spawnedId: string | null, entries: Readonly<Record<string, T>>): Record<string, T> {
  return spawnedId === null ? { ...entries } : Object.fromEntries(Object.entries(entries).map(([key, value]) => [spawnedWindowInstanceIdV1(spawnedId, key), value] as const));
}

/** 🧰️ The per-window active-utility map as ONE program sees it: for a spawned instance only its own
 * windows, keyed by the window kind ids it declared; for the session's own app only the windows that
 * belong to no spawned instance. Sending the whole shell-wide map would hand every guest the other
 * programs' window ids, and "active utility is per-window" then resolves against a foreign key. */
export function guestActiveUtilityByWindowIdV1(
  byWindowId: Readonly<Record<string, string | null>>,
  spawnedId: string | null,
  spawnedIds: readonly string[],
): Record<string, string | null> {
  const entries: [string, string | null][] = [];
  for (const [windowId, utilityId] of Object.entries(byWindowId)) {
    const owner = spawnedIdOfWindowInstanceV1(windowId, spawnedIds);
    if (owner !== spawnedId) continue;
    entries.push([owner === null ? windowId : windowId.slice(owner.length + SPAWNED_WINDOW_SEPARATOR.length), utilityId]);
  }
  return Object.fromEntries(entries);
}
//#endregion 🪟️SpawnedWindowIdentity

//#region 🪟️SpawnedLayout
/** 🪟️ Rewrites every window id (`instanceId ?? windowKindId`) in a contract layout tree through `rename` by
 * binding the renamed id as the window's `instanceId`, preserving structure, sizes, titles, corners and the
 * per-stack `activeWindowId`. This is what turns the spawned app's OWN declared default layout — whose leaves
 * are bare window-kind ids — into a layout over that instance's namespaced window ids, so a spawned program
 * opens in the arrangement its author declared instead of a synthesized stack. A leaf `rename` does not
 * answer for is left untouched. */
export function renameLayoutWindowIdsV1<T extends WindowLayoutNode>(node: T, rename: (windowId: string) => string | undefined): T {
  if (node.kind === "window") {
    const next = rename(windowIdOf(node));
    return next === undefined ? node : ({ ...node, instanceId: next } as T);
  }
  if (node.kind === "stack") {
    const children = node.children.map((child) => renameLayoutWindowIdsV1(child, rename));
    const activeWindowId = node.activeWindowId === undefined ? undefined : (rename(node.activeWindowId) ?? node.activeWindowId);
    return { ...node, children, ...(node.activeWindowId === undefined ? {} : { activeWindowId }) } as T;
  }
  return { ...node, children: node.children.map((child) => renameLayoutWindowIdsV1(child, rename)) } as T;
}

/** 🪟️ The rename a spawned instance's layout seed needs: every one of its own window instance ids — one
 * per KIND plus every instance its default layout declares — to the namespaced instance id, and nothing
 * else. Built as a map so an app whose default layout names a window kind it does not declare leaves that
 * leaf alone (and the canvas then prunes it), instead of minting a window instance the guest was never
 * asked to render. */
export function spawnedLayoutRenameV1(spawnedId: string, windowKinds: readonly SpawnedWindowKindV1[], declaredInstances: readonly SpawnedDeclaredInstanceV1[] = []): (windowId: string) => string | undefined {
  const byGuestId = new Map(spawnedGuestWindowInstancesV1(windowKinds, declaredInstances).map((instance) => [instance.id, spawnedWindowInstanceIdV1(spawnedId, instance.id)] as const));
  return (windowId: string) => byGuestId.get(windowId);
}
/** 🧬️ A validated guest layout projects exactly its mounted leaves, in layout traversal order.
 * @see ./🔣️layout-projection.schema.json */
export type SpawnedLayoutProjectionV1 =
  | { readonly ok: true; readonly windows: readonly SpawnedWindowInstanceV1[] }
  | { readonly ok: false; readonly error: "invalid-kinds" | "unknown-kind" | "duplicate-window" | "invalid-active" };

/** 🪟️ Projects a canonical-schema-validated layout, checking ownership-specific identity and focus. */
export function projectSpawnedGuestLayoutV1(layout: WindowLayoutNode, windowKinds: readonly SpawnedWindowKindV1[]): SpawnedLayoutProjectionV1 {
  const kinds = new Map<string, string>();
  for (const kind of windowKinds) {
    if (kinds.has(kind.id)) return { ok: false, error: "invalid-kinds" };
    kinds.set(kind.id, kind.bodyKey);
  }
  const windows: SpawnedWindowInstanceV1[] = [];
  const seen = new Set<string>();
  const pending: WindowLayoutNode[] = [layout];
  while (pending.length) {
    const node = pending.pop()!;
    if (node.kind === "window") {
      const bodyKey = kinds.get(node.windowKindId);
      if (bodyKey === undefined) return { ok: false, error: "unknown-kind" };
      const id = windowIdOf(node);
      if (seen.has(id)) return { ok: false, error: "duplicate-window" };
      seen.add(id);
      windows.push({ id, windowKindId: node.windowKindId, bodyKey });
    } else {
      if (node.kind === "stack" && node.activeWindowId !== undefined && !node.children.some(child => windowIdOf(child) === node.activeWindowId)) return { ok: false, error: "invalid-active" };
      for (let index = node.children.length - 1; index >= 0; index--) pending.push(node.children[index]!);
    }
  }
  return { ok: true, windows };
}

/** 🪟️ Namespaces every guest leaf and stack focus for one explicitly identified program. */
export function spawnedGuestLayoutToShellV1(owner: string, layout: WindowLayoutNode, kinds: readonly SpawnedWindowKindV1[]): WindowLayoutNode | null {
  const projected = projectSpawnedGuestLayoutV1(layout, kinds);
  if (!owner || !projected.ok || projected.windows.some(window => window.id.includes(SPAWNED_WINDOW_SEPARATOR))) return null;
  return renameLayoutWindowIdsV1(layout, id => spawnedWindowInstanceIdV1(owner, id));
}

/** 🪟️ Removes only the named owner's namespace and rejects mixed-owner layouts. */
export function spawnedShellLayoutToGuestV1(owner: string, layout: WindowLayoutNode, kinds: readonly SpawnedWindowKindV1[]): WindowLayoutNode | null {
  if (!owner || !projectSpawnedGuestLayoutV1(layout, kinds).ok) return null;
  const prefix = `${owner}${SPAWNED_WINDOW_SEPARATOR}`;
  let valid = true;
  const guest = renameLayoutWindowIdsV1(layout, id => {
    const stripped = id.slice(prefix.length);
    if (!id.startsWith(prefix) || !stripped || stripped.includes(SPAWNED_WINDOW_SEPARATOR)) { valid = false; return undefined; }
    return stripped;
  });
  return valid && projectSpawnedGuestLayoutV1(guest, kinds).ok ? guest : null;
}

//#endregion 🪟️SpawnedLayout

//#region 🪟️FocusedProgram
/** 🪟️ Which program owns the canvas: the focused spawned instance when there is one, otherwise the
 * session's own app. Deliberately a value, not a branch repeated at every call site — the defect
 * this unit exists for was exactly that branch being absent at seven of them. */
export type FocusedProgramV1 = {
  readonly pluginId: string;
  readonly instanceId: number;
  readonly appId: string;
  /** 🪟️ `null` when the session's own app is focused. */
  readonly spawnedId: string | null;
};

/** 🪟️ Resolves the focused program from the session and the host panel's focus. */
export function focusedProgramV1(
  session: { readonly pluginId: string; readonly instanceId: number; readonly appId: string } | null,
  spawned: { readonly id: string; readonly pluginId: string; readonly instanceId: number; readonly appId: string } | null | undefined,
): FocusedProgramV1 | null {
  if (spawned) return { pluginId: spawned.pluginId, instanceId: spawned.instanceId, appId: spawned.appId, spawnedId: spawned.id };
  return session ? { pluginId: session.pluginId, instanceId: session.instanceId, appId: session.appId, spawnedId: null } : null;
}

/** 🪟️ The identity a layout/active-window re-seed is keyed on. A re-seed must fire when the focused
 * PROGRAM changes — including from a spawned instance back to the session — and must NOT fire on an
 * ordinary refresh of the same program, which would throw away the user's live arrangement. */
export function focusedProgramKeyV1(focused: FocusedProgramV1 | null): string {
  return focused === null ? "" : `${focused.spawnedId ?? ""}|${focused.pluginId}:${focused.appId}:${focused.instanceId}`;
}

/** 🧰️ Project the addressed program's current windows, preserving explicit utility clears. */
export function windowUtilitiesV1(spawnedId: string | null, windows: readonly { readonly id: string }[], utilities: Readonly<Record<string, string | null>>) {
  const entries: [string, string | null][] = [];
  for (const { id } of windows) {
    const host = spawnedId === null ? id : spawnedWindowInstanceIdV1(spawnedId, id);
    if (Object.hasOwn(utilities, host)) entries.push([id, utilities[host]!]);
  }
  return Object.fromEntries(entries);
}

/** 🎛️ Refreshes and continuations read the addressed app's tool and the issuing pane's utility. */
export function programInputsV1(
  owner: FocusedProgramV1 | null,
  windows: readonly { readonly id: string }[],
  tools: { read(app: string): string | null },
  utilities: Readonly<Record<string, string | null>>,
  windowId?: string,
) {
  const activeUtilityByWindowId = owner ? windowUtilitiesV1(owner.spawnedId, windows, utilities) : {};
  const activeUtilityId = windowId && Object.hasOwn(activeUtilityByWindowId, windowId) ? activeUtilityByWindowId[windowId] ?? undefined : undefined;
  return { activeToolId: owner ? tools.read(focusedProgramKeyV1(owner)) ?? undefined : undefined, activeUtilityByWindowId, activeUtilityId };
}

/** 🛠️ Reads the document owner's tool even when another app or window has focus. */
export function programPresenceToolV1(
  session: { readonly pluginId: string; readonly instanceId: number; readonly app: { readonly id: string } },
  spawned: readonly NonNullable<Parameters<typeof focusedProgramV1>[1]>[],
  tools: { read(app: string): string | null },
): string | null {
  const { pluginId, instanceId, app } = session;
  const owner = spawned.find(entry => entry.pluginId === pluginId && entry.instanceId === instanceId && entry.appId === app.id);
  return tools.read(focusedProgramKeyV1(focusedProgramV1({ pluginId, instanceId, appId: app.id }, owner)));
}

/** 🎚️ A program's explicit mode wins, followed by its own default and declared mode order. */
export function programModeIdV1(app: { readonly id: string; readonly defaultModeId?: string; readonly modes?: readonly { readonly id: string }[] }, activeModeId?: string | null): string {
  return activeModeId ?? app.defaultModeId ?? app.modes?.[0]?.id ?? app.id;
}

/** 🪟️ The view state a spawned program's own dispatch and refresh must carry. A spawned session was
 * built as `{ …, viewState: session.viewState }` — the HOST app's view state — so every invocation
 * addressed the host's active MODE. Measured verbatim on the live `s` host:
 * `addLayer refused: dispatch-failed (window=draw-4::drawing-composite) — unknown action mode owner
 * explore`, where `explore` is `s.space.home`'s mode and `draw` declares none by that name. The mode
 * belongs to the app the action is addressed to, so it is restated here rather than inherited.
 *
 * 🪶️ `windowId`/`activeWindowKindId` are dropped for the same reason: they name the host's windows
 * and each dispatch stamps its own. */
export function spawnedProgramViewStateV1<T extends { activeModeId?: string; windowId?: string; activeWindowKindId?: string }>(
  viewState: T,
  app: { readonly id: string; readonly defaultModeId?: string; readonly modes?: readonly { readonly id: string }[] },
  activeModeId?: string,
): T {
  const { windowId: _windowId, activeWindowKindId: _activeWindowKindId, ...rest } = viewState;
  return { ...(rest as T), activeModeId: programModeIdV1(app, activeModeId) };
}
//#endregion 🪟️FocusedProgram

//#region 🧩️ContributionsReceiver
/** 🧩️ The session a contributions install's own effects run against. `setContributions` answers with the
 * receiver's re-arm (one `flowEvalTick` run start per attached preview); it belongs to the program the pack was
 * pushed into, so the pass addresses THAT program with ITS app: the live primary session when the receiver is the
 * primary itself (its fresh view state), otherwise the receiver with the primary's view state restated for the
 * receiver's app ({@link spawnedProgramViewStateV1}).
 *
 * 🏁️ The pass used to run as `{ …primary, pluginId, instanceId }`. In `s` the primary is Home, so a spawned
 * generation3d's re-arm was dispatched as a Home action, the guest refused it, the refusal was swallowed, and the
 * preview sat on "Computing 0/1 (0%)" — the seated example never evaluated and `exportDocument` was refused with
 * "no preview geometry" (measured 2026-09-28 on a local-only `s` serve, ticket 26/09/23 slice S19). */
export function contributionsReceiverSessionV1<
  S extends {
    readonly pluginId: string;
    readonly instanceId: number;
    readonly app: { readonly id: string; readonly defaultModeId?: string; readonly modes?: readonly { readonly id: string }[] };
    readonly viewState: { activeModeId?: string; windowId?: string; activeWindowKindId?: string };
  },
>(receiver: S, live: S, workspace?: { readonly binding: { readonly pluginId: string; readonly appId: string; readonly instanceId: number }; readonly activeModeId: string }): S {
  if (receiver.pluginId === live.pluginId && receiver.instanceId === live.instanceId) return live;
  const binding = workspace?.binding;
  const mode = binding && binding.pluginId === receiver.pluginId && binding.appId === receiver.app.id && binding.instanceId === receiver.instanceId ? workspace.activeModeId : undefined;
  return { ...receiver, viewState: spawnedProgramViewStateV1(live.viewState, receiver.app, mode) };
}
//#endregion 🧩️ContributionsReceiver

//#region 🧾️ProgramHistory
/** 🧾️ One program's identity as the history lane keys it — the `(pluginId, instanceId)` pair, which
 * is exactly the pair an `AppFrame::OperationCompleted` carries its `historyPatch` for. */
export function programHistoryKeyV1(program: { readonly pluginId: string; readonly instanceId: number } | null | undefined): string {
  return program ? `${program.pluginId}#${program.instanceId}` : "";
}

/** 🧾️ Every open program's history projection, keyed by {@link programHistoryKeyV1}. */
export type ProgramHistoryProjectionsV1<Projection> = Readonly<Record<string, Projection>>;

/** 🧾️ One program's projection, or the empty one for a program nothing has been read for yet. */
export function programHistoryProjectionV1<Projection>(projections: ProgramHistoryProjectionsV1<Projection>, key: string, empty: Projection): Projection {
  return projections[key] ?? empty;
}

/** ⏪️ Whether `program` holds an open time-travel session — the ONE predicate that decides both Save's refusal (`saveNaturalFile`) and the Save command row's "unavailable" hint, so they always read the same program's history. */
export function programTimeTravelActiveV1(projections: ProgramHistoryProjectionsV1<{ readonly timeTravel?: unknown }>, program: { readonly pluginId: string; readonly instanceId: number } | null | undefined): boolean {
  return programHistoryProjectionV1<{ readonly timeTravel?: unknown }>(projections, programHistoryKeyV1(program), {}).timeTravel != null;
}

/** 🧾️ Admits one `HistoryPatch` into the projection of the program that PRODUCED it.
 *
 * 🧯️ What this exists for, measured on the live `s` host (ticket 26/09/18 slice S7,
 * `🗑️generated/s7-history-hook-draw.txt`): the shell kept ONE history projection for the whole
 * window, and a patch was admitted by comparing its cursor against that single cursor. With a
 * spawned program on the canvas the two cursors belong to DIFFERENT documents, so the host's cursor
 * acts as a floor under the spawned document's own:
 *
 * ```
 * spawned-completion draw#4 operation=64  patchCursor=1 upserts=1
 * patch              patchCursor=1 currentCursor=3 applied=false   ← the studio's cursor, not draw's
 * spawned-completion draw#4 operation=128 patchCursor=2 upserts=1
 * patch              patchCursor=2 currentCursor=3 applied=false
 * ```
 *
 * The completion frames arrive on time — the drain and the per-instance subscription are not the
 * lag — and every one of them is DROPPED until the spawned document's own cursor climbs past the
 * host's. That is the "the host's reading of a spawned program is two dispatches behind" residual
 * (S5 §4.3, S6 §2): a cursor race between two documents sharing one projection, which is why it was
 * never latency and why no amount of host-side refreshing moved it.
 *
 * `admits` is the shell's own cursor rule (`historyPatchShouldApplyV1`), passed in so this unit
 * imports no shell code; `apply` produces the program's next projection. What this owns is the one
 * decision that was missing: WHOSE cursor the rule is taken against. */
export function programHistoryProjectionsAfterPatchV1<Projection extends { readonly cursor: number }>(
  projections: ProgramHistoryProjectionsV1<Projection>,
  key: string,
  empty: Projection,
  admits: (currentCursor: number) => boolean,
  apply: (current: Projection) => Projection,
): { readonly projections: ProgramHistoryProjectionsV1<Projection>; readonly applied: boolean } {
  const current = projections[key] ?? empty;
  if (!admits(current.cursor)) return { projections, applied: false };
  return { projections: { ...projections, [key]: apply(current) }, applied: true };
}

/** 🧾️ Drops the projections of programs that are no longer open, so a shell that spawns and closes
 * editors all day keeps one entry per LIVE program rather than a growing ledger of dead ones. The
 * session's own key is always retained, including before its first patch. */
export function programHistoryProjectionsRetainedV1<Projection>(
  projections: ProgramHistoryProjectionsV1<Projection>,
  liveKeys: readonly string[],
): ProgramHistoryProjectionsV1<Projection> {
  const live = new Set(liveKeys.filter((key) => key.length > 0));
  const kept = Object.entries(projections).filter(([key]) => live.has(key));
  return kept.length === Object.keys(projections).length ? projections : Object.fromEntries(kept);
}
/** 🗃️ Every open program's history projection OUTSIDE the shell's render state. A patch moves one program's entries on every
 * keystroke; only the readers of those entries (the History tab's live tree, `data-history-json`, the auto check-in clock)
 * follow it, and the shell re-renders only for a projection field it renders itself (ticket 26/09/23 F3: writer typing
 * re-rendered the whole shell twice per key for its history alone). `update` is synchronous: its caller learns at once
 * whether its patch applied. */
export type ProgramHistoryStoreV1<Projection> = {
  readonly get: () => ProgramHistoryProjectionsV1<Projection>;
  readonly update: (next: (projections: ProgramHistoryProjectionsV1<Projection>) => ProgramHistoryProjectionsV1<Projection>) => void;
  readonly subscribe: (listener: () => void) => () => void;
};

/** 🗃️ A {@link ProgramHistoryStoreV1} starting empty; an update that returns the same projections notifies nobody. */
export function createProgramHistoryStoreV1<Projection>(): ProgramHistoryStoreV1<Projection> {
  let projections: ProgramHistoryProjectionsV1<Projection> = {};
  const listeners = new Set<() => void>();
  return {
    get: () => projections,
    update: (next) => {
      const updated = next(projections);
      if (updated === projections) return;
      projections = updated;
      for (const listener of [...listeners]) listener();
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}
//#endregion 🧾️ProgramHistory

//#region 📇️SpawnedBridgeCensus
/** 📇️ One program as the agent bridge addresses it: an artifact handle plus the SHELL's own window
 * ids, which is what `ui_focus` and every window-scoped agent command take. */
export type BridgeProgramRefV1 = {
  readonly pluginId: string;
  readonly appId: string;
  readonly instanceId: string;
  readonly artifactRef: string;
  readonly windowIds: readonly string[];
  /** 🎯️ `true` for the ONE program that owns the canvas right now. A capability-less agent command
   * (`ReadArtifact` with no prepared action) has no other rule for choosing among several open
   * instances, and the shell's own answer to "which one does the user mean" is this one. */
  readonly focused: boolean;
};

/** 🪪️ The artifact reference the census publishes and every owner-bound agent call must name back. */
export const programArtifactRefV1 = (pluginId: string, appId: string, instanceId: number): string => `${pluginId}:${appId}:${instanceId}`;

/** 📇️ The census an MCP client sees: the live session PLUS every spawned program, with exactly one
 * row marked focused.
 *
 * 🧯️ S6 §5.2 measured the fault this answers — `agentBridgeInstances` was the live session and
 * nothing else, so an agent could drive only the landing app of the shell whose whole purpose is
 * hosting every other plugin's artifacts (`the shell reports 1 open instance(s)`). S6 fixed that
 * inside the component; this is the same decision as an owned value, plus the `focused` flag S6 §5.4
 * named as the missing tie-breaker (`the attached shell has 3 open instances — prepare an action
 * against the artifact first so the route binds`). */
export function spawnedBridgeCensusV1(
  session: { readonly pluginId: string; readonly appId: string; readonly instanceId: number; readonly windowIds: readonly string[] } | null,
  spawned: readonly { readonly id: string; readonly pluginId: string; readonly appId: string; readonly instanceId: number; readonly windowIds: readonly string[] }[],
  focused: FocusedProgramV1 | null,
): readonly BridgeProgramRefV1[] {
  const focusedKey = programHistoryKeyV1(focused);
  const row = (pluginId: string, appId: string, instanceId: number, windowIds: readonly string[]): BridgeProgramRefV1 => ({
    pluginId,
    appId,
    instanceId: String(instanceId),
    artifactRef: programArtifactRefV1(pluginId, appId, instanceId),
    windowIds,
    focused: programHistoryKeyV1({ pluginId, instanceId }) === focusedKey,
  });
  return [
    ...(session ? [row(session.pluginId, session.appId, session.instanceId, session.windowIds)] : []),
    ...spawned.map((entry) => row(entry.pluginId, entry.appId, entry.instanceId, entry.windowIds)),
  ];
}
//#endregion 📇️SpawnedBridgeCensus


//#region 🚫️SpawnProgramRefusal
/** 🚫️ Every way the shell's own `spawnProgram` can fail to open a program the user picked from the
 * palette or a studio row. Each used to be a bare `return` or an unawaited rejection: a guest whose
 * staged `core.wasm` answered 404 left `pageerror: WebAssembly.compile … HTTP status code is not ok`
 * and nothing on screen, so the open looked exactly like a click that was never made (measured on
 * the real `s` host, 2026-09-24, ticket 26/09/18 session-10 S3 §1). Authored with no shell i18n
 * import, like `📣️replay-refusal`. */
export type SpawnProgramRefusalReasonV1 = "program-not-installed" | "session-not-ready" | "open-failed";

export type SpawnProgramRefusalLabelV1 = { readonly en: string; readonly de: string };

/** 🗣️ Notice text per reason; `{program}` is the program's breadcrumb (`semio · raster`). */
export const SPAWN_PROGRAM_REFUSAL_LABELS_V1: Readonly<Record<SpawnProgramRefusalReasonV1, SpawnProgramRefusalLabelV1>> = {
  "program-not-installed": { en: "“{program}” is not installed in this shell.", de: "„{program}“ ist in dieser Shell nicht installiert." },
  "session-not-ready": { en: "The workspace is still loading — open “{program}” again in a moment.", de: "Der Arbeitsbereich lädt noch — „{program}“ bitte gleich erneut öffnen." },
  "open-failed": { en: "“{program}” could not be opened.", de: "„{program}“ konnte nicht geöffnet werden." },
};

/** 🗣️ The localized notice for one refusal; an unknown locale renders every language joined by ` | `. */
export function spawnProgramRefusalNoticeTextV1(reason: SpawnProgramRefusalReasonV1, program: string, locale: string): string {
  return localizedLabelTextV1(SPAWN_PROGRAM_REFUSAL_LABELS_V1[reason], locale).replaceAll("{program}", program);
}

/** 🩺️ The notice's fault code, shared by the notice, the console line and every probe. */
export function spawnProgramRefusalCodeV1(reason: SpawnProgramRefusalReasonV1): string {
  return `shell.spawnProgram.${reason}`;
}
//#endregion 🚫️SpawnProgramRefusal
