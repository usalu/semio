// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/surface-switch/component.ts
/** 🔀️ The navbar's two switching axes — surface ROLE (`…#editor` ⇄ `…#viewer`, a different app
 * instance) and app MODE (a different layout of the same instance) — plus the in-place session switch
 * both share, as an OWNED unit: no React, no shell imports, so a law can drive it without pulling the
 * shell's element graph (the same separation `🛠️ShellHelpers/🧩️contributions` keeps).
 * Ticket 26/09/09/PROCEDURAL-3D-END-TO-END. */
// #endregion 🧲️Header

import { unthrottledPause } from "@semio-tech/framework/async/continuation";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { dialectCoordinate, type AppRole, type ArtifactDialect } from "@semio-tech/framework";

/** 👁️✏️ The manifest fields surface-role resolution reads — narrower than `AppDefinition` so every law
 * here is fixture-drivable without building a whole manifest. */
export type RoleSurfaceAppV1 = { readonly id: string; readonly role: AppRole; readonly dialect?: ArtifactDialect };

/** 👁️✏️ Focus order of the navbar role group — editor first, viewer second, matching the order the
 * surface-role chip and the default-apps rows already present the two roles in. */
export const SURFACE_ROLE_ORDER: readonly AppRole[] = ["editor", "viewer"];

/** 👁️✏️ DOM ids of the navbar role buttons, which double as their keybinding control ids (see
 * `SHELL_KEYBINDINGS`) so each button renders its own chord badge, tooltip and Settings row. */
export const SURFACE_ROLE_CONTROL_IDS: Readonly<Record<AppRole, string>> = {
  editor: "playground.navbar.roles.editor",
  viewer: "playground.navbar.roles.viewer",
};

/** 🎛️ Control ids of the two framework mode-cycling verbs (`SHELL_KEYBINDINGS`), republished by the
 * navbar mode group's `aria-keyshortcuts`. Positional because mode ids are plugin-authored while that
 * table is static. */
export const MODE_STEP_CONTROL_IDS = { next: "ui.shell.mode.next", previous: "ui.shell.mode.previous" } as const;

/** 👁️✏️ Both surfaces one plugin declares for ONE dialect, or `null` when it declares fewer than two —
 * which is exactly when the navbar role group must not render at all. */
export function surfaceRoleAppsV1<T extends RoleSurfaceAppV1>(apps: readonly T[], dialect: ArtifactDialect | undefined): Readonly<Record<AppRole, T>> | null {
  if (dialect === undefined) return null;
  const coordinate = dialectCoordinate(dialect);
  const editor = apps.find((app) => app.role === "editor" && app.dialect !== undefined && dialectCoordinate(app.dialect) === coordinate);
  const viewer = apps.find((app) => app.role === "viewer" && app.dialect !== undefined && dialectCoordinate(app.dialect) === coordinate);
  return editor !== undefined && viewer !== undefined ? { editor, viewer } : null;
}

/** 🔓️ Whether a navbar role button is disabled: only the OTHER role, while a switch is mid-flight or the hub refuses it. In-flight session work never disables it — the switch itself drains that work ({@link quiesceSessionWorkV1}), and gating on it left the Editor button dead for as long as a viewer-side solve stayed pending. */
export function roleButtonDisabledV1(isActive: boolean, switchBusy: boolean, refused: boolean): boolean {
  return !isActive && (switchBusy || refused);
}

/** 👁️✏️ What a role request asks of the shell: nothing for the role already mounted, the sibling to open, or a refusal
 * the user is told when no sibling is declared for the open document's dialect. */
export type RoleSwitchRequestV1<T> = Readonly<{ kind: "none" }> | Readonly<{ kind: "unavailable" }> | Readonly<{ kind: "switch"; app: T }>;

export function roleSwitchRequestV1<T extends RoleSurfaceAppV1>(apps: readonly T[], dialect: ArtifactDialect | undefined, currentRole: AppRole, requested: AppRole): RoleSwitchRequestV1<T> {
  if (currentRole === requested) return { kind: "none" };
  const app = surfaceRoleAppsV1(apps, dialect)?.[requested];
  return app === undefined ? { kind: "unavailable" } : { kind: "switch", app };
}

/** 👁️✏️ Picks the app a non-host session boots into from the three boot axes, role LAST-WINS over the
 * app-id axis.
 *
 * `pinnedAppId` (`VITE_SEMIO_APP_ID`) and `defaultAppId` (the playground registry's `app` column) both
 * name ONE artifact surface, and a surface app id is `<dialect>#<role>` by construction
 * (`surfaceAppId`) — so an anchor that names the wrong role is an anchor that named the right
 * DIALECT. Projecting it onto `appRole` is what makes `?role=viewer` reach
 * `s.procedural.generation3d@1/*#viewer` even though the `generation3d` playground pins `…#editor`;
 * without the projection the pin silently wins and the viewer stays unreachable
 * (`📓️audit-window-inventory-2026-09-12.md` §4 P0 item 2).
 *
 * Returns `undefined` only when `pinnedAppId` names no declared app at all — the caller raises that as
 * a boot error. A plugin that declares no sibling for the requested role keeps the anchor rather than
 * failing: asking for a viewer of an editor-only artifact is a downgrade to the surface that exists,
 * never a dead boot. An absent `appRole` (nobody stated one) disables the projection: the app id alone names the role, and with no anchor the editor
 * surface is preferred. */
export function resolveBootPrimaryAppV1<T extends RoleSurfaceAppV1>(apps: readonly T[], pinnedAppId: string | undefined, defaultAppId: string | undefined, appRole: AppRole | undefined): T | undefined {
  const anchorId = pinnedAppId ?? defaultAppId;
  const anchor = anchorId === undefined ? undefined : apps.find((app) => app.id === anchorId);
  if (pinnedAppId !== undefined && anchor === undefined) return undefined;
  if (anchor === undefined) return apps.find((app) => app.role === (appRole ?? "editor")) ?? apps[0];
  if (appRole === undefined || anchor.role === appRole) return anchor;
  const anchorDialect = anchor.dialect;
  const sibling = anchorDialect === undefined ? undefined : apps.find((app) => app.role === appRole && app.dialect !== undefined && dialectCoordinate(app.dialect) === dialectCoordinate(anchorDialect));
  return sibling ?? anchor;
}

/** 🪪️ The mounted session as this unit sees it — structurally `ActiveSession`, restated locally so the
 * module keeps zero shell imports. */
export type SessionAppSwitchSessionV1<TApp, TViewState> = {
  readonly pluginId: string;
  readonly instanceId: number;
  readonly app: TApp;
  readonly viewState: TViewState;
};

/** 🧊️ One `(pluginId, instanceId)` coordinate as a single comparable key — what the retired ledger
 * stores and what every late effect is matched against. Instance ids are per plugin handle, so the
 * plugin id is part of the identity. */
export function sessionInstanceKeyV1(pluginId: string, instanceId: number): string {
  return `${pluginId}#${instanceId}`;
}

/** 🪦️ The handle-scoped set of instances a switch has SEALED — sealed means "this instance is being torn down; every
 * effect, completion, refresh and action still addressed to it is stale". Sealing happens BEFORE the
 * close ladder runs, which is the whole point: the ladder's own first step (closing document sessions)
 * already revokes the guest actor, so a completion frame that arrives between that revocation and the
 * ladder's last step would otherwise reach a dead actor and surface as
 * `plugin-ui.intake-rejected:intake:actor-activation.revoked` / `no actor for instance N` — measured on
 * 6018 as a page error plus one failure per later user action
 * (`🗑️generated/journey-3/console.txt`, ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
 *
 * Bounded: the newest {@link SEALED_INSTANCE_LEDGER_SLOTS} keys are retained and older ones fall out —
 * a stale effect for an instance retired that long ago cannot exist, and an unbounded set in a
 * long-lived shell is a leak. */
export const SEALED_INSTANCE_LEDGER_SLOTS = 64;

export type SealedInstanceLedgerV1 = {
  readonly seal: (owner: object, pluginId: string, instanceId: number) => void;
  readonly unseal: (owner: object, pluginId: string, instanceId: number) => void;
  readonly sealed: (owner: object | null, pluginId: string, instanceId: number) => boolean;
  readonly forget: (owner: object) => void;
  readonly size: () => number;
};

export function createSealedInstanceLedgerV1(slots: number = SEALED_INSTANCE_LEDGER_SLOTS): SealedInstanceLedgerV1 {
  const entries: { owner: object; key: string }[] = [];
  const remove = (owner: object, key?: string): void => {
    for (let index = entries.length - 1; index >= 0; index--) if (entries[index]!.owner === owner && (key === undefined || entries[index]!.key === key)) entries.splice(index, 1);
  };
  return {
    seal: (owner, pluginId, instanceId) => {
      const key = sessionInstanceKeyV1(pluginId, instanceId);
      if (entries.some(entry => entry.owner === owner && entry.key === key)) return;
      entries.push({ owner, key });
      while (entries.length > Math.max(0, slots)) entries.shift();
    },
    unseal: (owner, pluginId, instanceId) => remove(owner, sessionInstanceKeyV1(pluginId, instanceId)),
    sealed: (owner, pluginId, instanceId) => entries.some(entry => entry.owner === owner && entry.key === sessionInstanceKeyV1(pluginId, instanceId)),
    forget: owner => remove(owner),
    size: () => entries.length,
  };
}

/** 🪦️ The session a shell-chrome note may address: the one live at call time, and only while its program is loaded and its
 * instance unsealed. A long-lived window callback that captured a session before a replacement resolves here to the
 * successor — or to `null` — so no command is ever dispatched to a sealed instance. */
export function liveNoteTargetV1<T extends Readonly<{ pluginId: string; instanceId: number }>>(live: T | null, handle: object | null, sealed: SealedInstanceLedgerV1): T | null {
  return live === null || handle === null || sealed.sealed(handle, live.pluginId, live.instanceId) ? null : live;
}

/** 🔇️ The ONE typed diagnostic a sealed instance's late work is allowed to produce. Everything a
 * retired instance is still addressed by — a queued action, a completion's host-effect pass, an
 * extension answer landing after the round trip — resolves to this and stops, instead of reaching
 * `requireActorId` and surfacing as `no actor for instance N` with a stack (twenty of those, plus one
 * `pageerror`, is what the 6018 journey measured after one role chord). `code` is the stable half:
 * laws and log greps match on it, never on the prose. */
export const SEALED_INSTANCE_DROP_CODE = "shell.surface-switch.sealed-instance";

export type SealedInstanceDropV1 = { readonly code: typeof SEALED_INSTANCE_DROP_CODE; readonly instance: string; readonly what: string; readonly detail: string | null };

export function sealedInstanceDropV1(pluginId: string, instanceId: number, what: string, detail?: string): SealedInstanceDropV1 {
  return { code: SEALED_INSTANCE_DROP_CODE, instance: sessionInstanceKeyV1(pluginId, instanceId), what, detail: detail ?? null };
}

/** 🔇️ One line, one drop — the exact text the shell prints and the probe greps. */
export function sealedInstanceDropTextV1(drop: SealedInstanceDropV1): string {
  return `${drop.code} dropped ${drop.what} for ${drop.instance}${drop.detail === null ? "" : ` (${drop.detail})`}`;
}

/** 🚦️ The refusal the user SEES when a switch is declined because the mounted surface is still busy
 * (`draining`) or another switch is already running (`busy`). Authored here, in the unit that decides
 * the refusal, rather than in the shell's i18n dictionary: no shell import, so the fixture asserts both
 * languages, and there is no default language — `locale` picks, and an unknown locale reads both. */
export type SurfaceSwitchLabelV1 = { readonly en: string; readonly de: string };
export const SURFACE_SWITCH_BUSY_LABEL: SurfaceSwitchLabelV1 = { en: "Finishing the current operation…", de: "Laufender Vorgang wird abgeschlossen…" };
export function surfaceSwitchBusyTextV1(locale: string): string {
  return localizedLabelTextV1(SURFACE_SWITCH_BUSY_LABEL, locale);
}

/** ⏳️ What the host's quiesce pass answers: whether the predecessor went quiet, and how much work was
 * still outstanding when the pass gave up. `settled === false` REFUSES the switch — a switch over a
 * busy instance is exactly the mid-chain tear-down this unit exists to prevent. */
export type SessionAppSwitchQuiesceV1 = { readonly settled: boolean; readonly pending: number };

/** ⏳️ The two kinds of guest-bound work a switch has to outlive. A typed operation is admitted on the
 * guest's first reactor turn and finishes turns later (`OperationCompleted`); an extension invocation
 * is a host-brokered round trip (`invokeExtension` → the extension's own turn → `Completed` back into
 * the requester). BOTH hold a captured actor activation for the whole round trip, which is why
 * retiring the instance underneath either one surfaces as
 * `plugin-ui.intake-rejected:intake:actor-activation.revoked` rather than a clean cancel. */
export type SessionWorkKindV1 = "typed-operation" | "extension-invocation";

/** ⏳️ Counts the guest-bound work outstanding per `(pluginId, instanceId)`. Deliberately a COUNTER and
 * not a promise set: the shell starts this work from a dozen call sites that already own their own
 * error handling, and a ledger that had to own their promises would have to re-own their failures too.
 * `begin` answers a release that is idempotent, so a `finally` that runs twice cannot drive the count
 * negative. */
export type SessionWorkLedgerV1 = {
  readonly begin: (pluginId: string, instanceId: number, kind: SessionWorkKindV1) => () => void;
  readonly pending: (pluginId: string, instanceId: number) => number;
  readonly outstanding: (pluginId: string, instanceId: number) => string;
  readonly subscribe: (listener: () => void) => () => void;
  readonly total: () => number;
};

/** ⏳️ Keyed by instance AND kind, so a refused switch can SAY what it was waiting on
 * ({@link SessionWorkLedgerV1.outstanding}) instead of only how much — the difference between a
 * diagnosable `draining` and an unexplained one. `pending` is the sum, which is what the quiesce pass
 * polls. */
function sessionWorkKeyV1(pluginId: string, instanceId: number, kind: SessionWorkKindV1): string {
  return `${sessionInstanceKeyV1(pluginId, instanceId)}|${kind}`;
}

export function createSessionWorkLedgerV1(): SessionWorkLedgerV1 {
  const counts = new Map<string, number>();
  const listeners = new Set<() => void>();
  const kinds: readonly SessionWorkKindV1[] = ["typed-operation", "extension-invocation"];
  const at = (pluginId: string, instanceId: number, kind: SessionWorkKindV1): number => counts.get(sessionWorkKeyV1(pluginId, instanceId, kind)) ?? 0;
  const notify = () => { for (const listener of listeners) listener(); };
  return {
    begin: (pluginId, instanceId, kind) => {
      const key = sessionWorkKeyV1(pluginId, instanceId, kind);
      counts.set(key, (counts.get(key) ?? 0) + 1);
      notify();
      let released = false;
      return () => {
        if (released) return;
        released = true;
        const next = (counts.get(key) ?? 1) - 1;
        if (next <= 0) counts.delete(key);
        else counts.set(key, next);
        notify();
      };
    },
    pending: (pluginId, instanceId) => kinds.reduce((sum, kind) => sum + at(pluginId, instanceId, kind), 0),
    outstanding: (pluginId, instanceId) => kinds.map((kind) => `${kind}=${at(pluginId, instanceId, kind)}`).join(" "),
    subscribe: (listener) => {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    total: () => [...counts.values()].reduce((sum, count) => sum + count, 0),
  };
}

/** ⏳️ How long a switch waits for its predecessor to go quiet before refusing. Sized off the measured
 * worst case on 6018: one `interactionSelect` whose continuation turns plus a `flow-extension-brep`
 * `evaluate` round trip took 4.2 s end to end (`🗑️generated/journey-3/console.txt`, 347.2 s → 351.4 s).
 * A budget under that turns every switch pressed during an evaluation into a refusal, which is the
 * WRONG answer for a chord the user just pressed; a budget far over it makes an actually wedged
 * instance feel like a hang. */
export const SESSION_SWITCH_QUIESCE_BUDGET_MS = 12_000;
export const SESSION_SWITCH_QUIESCE_POLL_MS = 40;

/** ⏳️ Polls `pending` until it reads zero or the budget runs out. Pure over its clock and its sleeper
 * so a law can drive it with a fake one — the shipped caller passes `setTimeout`/`Date.now`.
 *
 * Answering `{ settled: false }` is not a failure to be retried inside this function: the caller turns
 * it into a `draining` outcome, which leaves the predecessor mounted and untouched. That is the entire
 * point — a predecessor that will not go quiet must keep its instance, not lose it mid-turn. */
export async function quiesceSessionWorkV1(
  pending: () => number,
  options?: { readonly budgetMs?: number; readonly pollMs?: number; readonly now?: () => number; readonly sleep?: (ms: number) => Promise<void> },
): Promise<SessionAppSwitchQuiesceV1> {
  const budgetMs = options?.budgetMs ?? SESSION_SWITCH_QUIESCE_BUDGET_MS;
  const pollMs = options?.pollMs ?? SESSION_SWITCH_QUIESCE_POLL_MS;
  const now = options?.now ?? (() => Date.now());
  const sleep = options?.sleep ?? unthrottledPause;
  const deadline = now() + budgetMs;
  let outstanding = pending();
  while (outstanding > 0 && now() < deadline) {
    await sleep(pollMs);
    outstanding = pending();
  }
  return { settled: outstanding === 0, pending: outstanding };
}

/** 🔭️ Every ordered step of one switch, as a typed diagnostic rather than free-text logging — the
 * fixture asserts this exact vocabulary, and the shell prints it, so the browser console and the law
 * read the same word for the same step. */
export type SessionAppSwitchStepV1 = "quiesce" | "seal" | "unseal" | "create" | "create-failed" | "retire-started" | "retire" | "retire-failed" | "publish" | "seed" | "refresh" | "in-place";

/** 🚦️ How a switch request ended.
 * - `switched` — a predecessor was quiesced, sealed, retired, and the successor is mounted.
 * - `mounted` — there was no predecessor (a cold shell); the successor is mounted.
 * - `republished` / `unchanged` — the request named the app that is already mounted.
 * - `unresolvable` — `(pluginId, appId)` names no declared app; nothing was created or retired.
 * - `busy` — another switch is still running (the gate refused this one).
 * - `draining` — the predecessor did not go quiet; nothing was created or retired.
 * - `refused` — the successor was discarded because replacement lost its admission. */
export type SessionAppSwitchStatusV1 = "switched" | "mounted" | "republished" | "unchanged" | "unresolvable" | "busy" | "draining" | "refused";

export type SessionAppSwitchOutcomeV1<TApp, TViewState> = {
  readonly status: SessionAppSwitchStatusV1;
  readonly session: SessionAppSwitchSessionV1<TApp, TViewState> | null;
  readonly pending: number;
};

/** 🔌️ Everything one in-place app switch needs from its host. `quiesce` drains (or cancels) whatever
 * the predecessor still has in flight; `seal` marks it stale for every late effect; `retire` is the
 * caller's own close ladder; `seedLayout` is where host-only bookkeeping lives, behind the caller's
 * `hostMode` guard. */
export type SessionAppSwitchPortsV1<TApp, TViewState> = {
  readonly session: SessionAppSwitchSessionV1<TApp, TViewState> | null;
  readonly resolveApp: (pluginId: string, appId: string) => TApp | null;
  readonly appId: (app: TApp) => string;
  readonly quiesce: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => Promise<SessionAppSwitchQuiesceV1>;
  readonly seal: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => void;
  readonly unseal: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => void;
  readonly createInstance: (pluginId: string, app: TApp) => Promise<number>;
  /** 🔁️ Whether the guest swaps this app's role projection on the live instance (declared co-resident roles), so no instance is created. */
  readonly inPlace?: (session: SessionAppSwitchSessionV1<TApp, TViewState>, app: TApp) => boolean;
  /** 🔁️ The single bounded command; transactional, so a throw leaves the session exactly as it was. */
  readonly switchInPlace?: (session: SessionAppSwitchSessionV1<TApp, TViewState>, app: TApp) => Promise<void>;
  readonly retire: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => Promise<void>;
  readonly retirementPublication?: Readonly<{
    /** 📰️ Publishes synchronously under the predecessor's admission, before asynchronous cleanup. */
    start(session: SessionAppSwitchSessionV1<TApp, TViewState>, publish: () => void): Readonly<{ published: boolean; cleanup: Promise<void> }>;
    discard(session: SessionAppSwitchSessionV1<TApp, TViewState>): Promise<void>;
  }>;
  readonly defaultViewState: (app: TApp) => TViewState;
  readonly publish: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => void;
  readonly seedLayout: (app: TApp) => void;
  readonly refresh: (session: SessionAppSwitchSessionV1<TApp, TViewState>) => Promise<void>;
  readonly trace?: (step: SessionAppSwitchStepV1, detail: string) => void;
};

/** 🪦️ One TRANSACTIONAL switch of the mounted session to `(pluginId, appId)`.
 *
 * The order is the law, and it is the fix for the mid-chain tear-down measured on 6018: pressing the
 * role chord while a typed operation and an extension invocation were still in flight retired the
 * predecessor underneath them, so the completion pass landed on a revoked actor and every later action
 * failed with `no actor for instance 1` while the shell still showed the OLD surface
 * (`🗑️generated/journey-3/console.txt`, `📓️role-switch-runtime-2026-09-12.md` §2).
 *
 * 1. `quiesce(current)` — the predecessor must be QUIET first. A predecessor that will not go quiet
 *    refuses the switch (`draining`) instead of being torn down under its own in-flight work; the
 *    caller shows that as a busy state and the user's next press succeeds.
 * 2. `seal(current)` — from here every late effect addressed to the predecessor is dropped by the
 *    caller's ledger with one typed diagnostic. It seals BEFORE `createInstance`, not after, because
 *    `createApp` itself revokes the predecessor's captured activation: measured on 6018 as four
 *    `actor-activation.revoked` failures (a completion pass, a history-snapshot read and two scheduled
 *    `flowEvalTick` dispatches) landing 26 ms after the `create` trace and 0 ms after the old `seal`
 *    position — i.e. the window this step exists to close was open for exactly one `createApp`.
 * 3. `createInstance` — before the retire, so a successor that cannot be created leaves the session
 *    exactly as it was rather than blanking the shell. It publishes nothing, so no effect can flow to
 *    it yet. A create that throws `unseal`s the predecessor and rethrows: the surface the user is still
 *    looking at must not stay sealed.
 * 4. `retire(current)` — the caller's close ladder, STARTED but never awaited. A sealed predecessor
 *    owns nothing the successor needs: it publishes nothing, answers nothing and is dropped by the
 *    ledger, so the only thing awaiting its ladder buys is latency. Measured on 6018
 *    (`🗑️generated/journey-5/console.txt`, `🗑️generated/role-switch-runtime/switch-3`): the ladder ran
 *    62–87 s after a long editor session and then threw
 *    `plugin-ui.lifecycle-close-budget-exhausted`, and the successor was published only afterwards —
 *    so the user's ⌘⌥V sat on the old surface for over a minute and then landed on a viewer whose
 *    predecessor had never finished. A retirement that fails is reported through `onRetireFailed`
 *    when it finishes; it can no longer delay, and never blocks, the successor.
 * 5. `publish` → `seedLayout` → `refresh` — the successor's session starts immediately, while the
 *    predecessor retires behind it. No render observes two live instances because the predecessor is
 *    sealed and unpublished from the moment step 2 ran.
 *
 * Switching to the app that is already mounted creates and retires nothing: with a `viewState` it is a
 * view-state republish, without one it is a no-op that answers the live session. */
export async function runSessionAppSwitchV1<TApp, TViewState>(
  ports: SessionAppSwitchPortsV1<TApp, TViewState>,
  request: { readonly pluginId: string; readonly appId: string; readonly viewState?: TViewState; readonly replaceCurrent?: boolean },
  onRetireFailed?: (session: SessionAppSwitchSessionV1<TApp, TViewState>, error: unknown) => void,
): Promise<SessionAppSwitchOutcomeV1<TApp, TViewState>> {
  const trace = ports.trace ?? (() => {});
  const app = ports.resolveApp(request.pluginId, request.appId);
  if (app === null) return { status: "unresolvable", session: ports.session, pending: 0 };
  const current = ports.session;
  if (!request.replaceCurrent && current !== null && current.pluginId === request.pluginId && ports.appId(current.app) === request.appId) {
    if (request.viewState === undefined) return { status: "unchanged", session: current, pending: 0 };
    const republished = { ...current, viewState: request.viewState };
    trace("publish", ports.appId(republished.app));
    ports.publish(republished);
    trace("refresh", ports.appId(republished.app));
    await ports.refresh(republished);
    return { status: "republished", session: republished, pending: 0 };
  }
  const inPlace = current !== null && ports.inPlace?.(current, app) === true && ports.switchInPlace !== undefined;
  if (current !== null) {
    const quiet = await ports.quiesce(current);
    trace("quiesce", `${quiet.settled ? "settled" : "pending"}:${quiet.pending}`);
    if (!quiet.settled) return { status: "draining", session: current, pending: quiet.pending };
    if (inPlace) {
      await ports.switchInPlace!(current, app);
      trace("in-place", `${current.pluginId}#${current.instanceId}:${ports.appId(app)}`);
      const rolled: SessionAppSwitchSessionV1<TApp, TViewState> = { ...current, app, viewState: request.viewState ?? ports.defaultViewState(app) };
      trace("publish", ports.appId(app));
      ports.publish(rolled);
      trace("seed", ports.appId(app));
      ports.seedLayout(app);
      trace("refresh", ports.appId(app));
      await ports.refresh(rolled);
      return { status: "switched", session: rolled, pending: 0 };
    }
    trace("seal", `${current.pluginId}#${current.instanceId}`);
    ports.seal(current);
  }
  let instanceId: number;
  let nextViewState: TViewState;
  try {
    nextViewState = request.viewState ?? ports.defaultViewState(app);
    instanceId = await ports.createInstance(request.pluginId, app);
  } catch (createError) {
    trace("create-failed", ports.appId(app));
    if (current !== null) {
      trace("unseal", `${current.pluginId}#${current.instanceId}`);
      ports.unseal(current);
    }
    throw createError;
  }
  trace("create", `${ports.appId(app)}:${instanceId}`);
  const next: SessionAppSwitchSessionV1<TApp, TViewState> = { pluginId: request.pluginId, instanceId, app, viewState: nextViewState };
  const publish = () => {
    trace("publish", ports.appId(app));
    ports.publish(next);
  };
  if (current === null) publish();
  else {
    trace("retire-started", `${current.pluginId}#${current.instanceId}`);
    const publication = ports.retirementPublication?.start(current, publish);
    const cleanup = publication?.cleanup ?? ports.retire(current);
    void cleanup.then(
      () => trace("retire", `${current.pluginId}#${current.instanceId}`),
      (retireError: unknown) => {
        trace("retire-failed", `${current.pluginId}#${current.instanceId}`);
        onRetireFailed?.(current, retireError);
      },
    );
    if (publication === undefined) publish();
    else if (!publication.published) {
      trace("unseal", `${current.pluginId}#${current.instanceId}`);
      ports.unseal(current);
      await ports.retirementPublication!.discard(next);
      return { status: "refused", session: current, pending: 0 };
    }
  }
  trace("seed", ports.appId(app));
  ports.seedLayout(app);
  trace("refresh", ports.appId(app));
  await ports.refresh(next);
  return { status: current === null ? "mounted" : "switched", session: next, pending: 0 };
}

/** 🚦️ Serializes {@link runSessionAppSwitchV1} so two chords (or a chord and a click) can never
 * interleave two tear-downs — the second request is REFUSED with `busy` rather than queued, because a
 * queued role switch is a switch the user has already stopped wanting by the time it runs. `busy()` is
 * what the caller renders as the role group's `aria-busy`/disabled state. */
export type SessionAppSwitchGateV1<TApp, TViewState> = {
  readonly busy: () => boolean;
  readonly run: (
    ports: SessionAppSwitchPortsV1<TApp, TViewState>,
    request: { readonly pluginId: string; readonly appId: string; readonly viewState?: TViewState; readonly replaceCurrent?: boolean },
    onRetireFailed?: (session: SessionAppSwitchSessionV1<TApp, TViewState>, error: unknown) => void,
  ) => Promise<SessionAppSwitchOutcomeV1<TApp, TViewState>>;
};

export function createSessionAppSwitchGateV1<TApp, TViewState>(): SessionAppSwitchGateV1<TApp, TViewState> {
  let running = false;
  return {
    busy: () => running,
    run: async (ports, request, onRetireFailed) => {
      if (running) return { status: "busy", session: ports.session, pending: 0 };
      running = true;
      try {
        return await runSessionAppSwitchV1(ports, request, onRetireFailed);
      } finally {
        running = false;
      }
    },
  };
}

/** 🔗️ The shell's hub connection surface. It is an OVERLAY route: the workspace opens over whatever is already open and
 * never touches the session, precisely so the app stays usable while no hub is reachable. `parseShellRoute` (owned by
 * `ShellHelpers`) has no `/hub` concept and classifies it `notFound`, so every consumer of that classification must exempt
 * this one path or it undoes the overlay contract — which is what tore the host app's canvas down the moment anyone
 * opened the hub workspace to sign in (ticket 26/09/18, S3: `s-home-main` present signed out, gone after the sign-in,
 * canvas reading `Route not found: /hub`). */
export const SHELL_HUB_ROUTE = "/hub";

/** 🔗️ Whether `uri` addresses an overlay rather than a session: the route effect opens or closes the overlay on the
 * spot and never hands such a route to {@link createShellSessionLaneV1}, where it would wait behind a session switch
 * (G10 S4, ticket 26/09/23 U5: "Open Hub and Spaces" set `/hub` and showed no overlay while a space route was in
 * flight). Rows: `🧫️fixtures/🧭️session-lane/🔣️.json` `routes`. */
export function shellRouteIsOverlayV1(uri: string): boolean {
  return (uri.split(/[?#]/u, 1)[0] ?? "/") === SHELL_HUB_ROUTE;
}

/** 🪟️ The route the SESSION stands at for a shell URI: the URI itself, or — while an overlay is open — the route the
 * overlay was opened over. The shell keeps that route while `/hub` is shown, so a session replaced under the overlay (a
 * sign-in re-establishing Home for the new human) is brought back to it; the route effect used to skip every overlay URI,
 * which left the human on Home behind the hub pane, the agent pane unbound (`data-semio-hub-agent-space=""`) and their
 * delegation unreachable (ticket 26/09/23 U5, G10 S4 relay). Rows: `🧫️fixtures/🧭️session-lane/🔣️.json` `sessionRoutes`. */
export function shellSessionRouteV1(uri: string, underlying: string | null): Readonly<{ overlay: boolean; sessionRoute: string | null }> {
  const overlay = shellRouteIsOverlayV1(uri);
  return { overlay, sessionRoute: overlay ? underlying : uri };
}

/** 🪪️ Where the shell's hub identity stands. `local-only`: no hub configured. `signed-out`: no session, or the hub refused
 * the one held. `pending`: a session is held and the hub has not confirmed it yet. `signed-in`: the hub confirmed it and the
 * shell's identity names the same human. `hub-unavailable`: a session is held but the hub is not answering, so it cannot be
 * confirmed. Rows: `🧫️fixtures/🧭️session-lane/🔣️.json` `identities`. */
export type ShellIdentityResolutionV1 = "local-only" | "signed-out" | "pending" | "signed-in" | "hub-unavailable";

export function shellIdentityResolutionV1(state: Readonly<{ hubConfigured: boolean; sessionHeld: boolean; refused: boolean; confirmed: boolean; offline: boolean }>): ShellIdentityResolutionV1 {
  if (!state.hubConfigured) return "local-only";
  if (!state.sessionHeld || state.refused) return "signed-out";
  if (state.confirmed) return "signed-in";
  return state.offline ? "hub-unavailable" : "pending";
}

/** 🪪️ What a change of the signed-in human asks of the session the shell shows. `keep`: the same human. `refresh`: the same
 * human under a new display name, or a first human for a session assembled signed-out — signed out is a state every
 * surface renders (Home: an empty spaces table), so the session is re-rendered with the human and the directory owner binds
 * it; re-establishing it instead replaced Home 5–8 s after every sign-in and closed whatever the human had opened on it
 * meanwhile (the Create Space dialog, C11 run b3-3). `re-establish`: the session was assembled for another human (or the
 * human signed out), and a surface built for one human never serves another. Rows: `🧫️fixtures/🧭️session-lane/🔣️.json`
 * `humanChanges`. */
export type ShellHumanChangeRecoveryV1 = "keep" | "refresh" | "re-establish";

export type ShellHumanV1 = Readonly<{ userId: string; displayName: string }>;

export function shellHumanChangeRecoveryV1(previous: ShellHumanV1 | null, current: ShellHumanV1 | null): ShellHumanChangeRecoveryV1 {
  const before = previous?.userId ?? "";
  const after = current?.userId ?? "";
  if (before !== after) return before === "" ? "refresh" : "re-establish";
  return (previous?.displayName ?? "") === (current?.displayName ?? "") ? "keep" : "refresh";
}

/** 🚪️ Whether a session route may be applied under an identity resolution. A space route addresses hub data, so it waits
 * for the human it is opened for: applied before a restored session was confirmed, the space mounted, the confirmation
 * re-established Home for the "new" human ~5–7 s later and the route mounted the space a second time — closing
 * everything opened in between (`space index opening failed: document closed`, C10 relay). `await-identity` holds it until
 * the hub confirms, `await-sign-in` until the human signs in, and `apply-offline` is the typed path of a hub that does not
 * answer: the space opens from what this device holds instead of waiting for a link that may not come back soon. Every
 * other route applies at once. Rows: `🧫️fixtures/🧭️session-lane/🔣️.json` `admissions`. */
export type ShellRouteAdmissionV1 = "apply" | "apply-offline" | "await-identity" | "await-sign-in";

export function shellRouteAdmissionV1(route: string, identity: ShellIdentityResolutionV1): ShellRouteAdmissionV1 {
  if (!/^\/spaces\/[^/?#]+(?:[/?#]|$)/u.test(route) || identity === "local-only" || identity === "signed-in") return "apply";
  if (identity === "hub-unavailable") return "apply-offline";
  return identity === "pending" ? "await-identity" : "await-sign-in";
}

/** 🚪️ What the shell says while a space route waits or opens without its hub, in both languages; `action` names the
 * control that ends the wait, if the human has one. No default language: `locale` picks, and only an unknown locale reads
 * English. */
export const SHELL_ROUTE_ADMISSION_LABELS: Readonly<Record<Exclude<ShellRouteAdmissionV1, "apply">, Readonly<{ en: string; de: string; action: Readonly<{ en: string; de: string }> | null }>>> = {
  "await-identity": { en: "Opening this space as soon as the hub confirms your session…", de: "Dieser Space öffnet sich, sobald der Hub deine Sitzung bestätigt…", action: null },
  "await-sign-in": { en: "Sign in to the hub to open this space.", de: "Melde dich beim Hub an, um diesen Space zu öffnen.", action: { en: "Sign in", de: "Anmelden" } },
  "apply-offline": { en: "The hub is not answering — this space opens with what this device has.", de: "Der Hub antwortet nicht — dieser Space öffnet sich mit dem, was dieses Gerät hat.", action: null },
};

export function shellRouteAdmissionTextV1(admission: Exclude<ShellRouteAdmissionV1, "apply">, locale: string): Readonly<{ text: string; action: string | null }> {
  const label = SHELL_ROUTE_ADMISSION_LABELS[admission];
  return { text: localizedLabelTextV1({ en: label.en, de: label.de }, locale), action: label.action === null ? null : localizedLabelTextV1(label.action, locale) };
}

/** 🧭️ The ONE lane for everything that replaces the shell's session from outside a user gesture: applying the
 * route and re-establishing the session for a new human. Jobs run one at a time in request order; a route
 * request waiting at the END of the lane absorbs a later one (latest wins), so a burst of re-renders costs one
 * application of the newest route, and nothing is ever dropped.
 *
 * It replaces a reentrancy guard that DROPPED every route asked for while another application was in flight:
 * a hard load of `/spaces/<id>` whose hub identity was restored mid-route re-established Home, and the route
 * application that should have followed was the one the guard threw away — 2 of 3 loads ended on Home with the
 * URL still naming the space (ticket 26/09/23 U5, C10 relay; `wp-u5/generated/u5-space-route-revoked-b.json`).
 * The same serial order keeps the identity re-establishment from interleaving with a route's own session
 * switch. Laws: `🧪️tests/🔀️surface-switch` over `🧫️fixtures/🧭️session-lane/🔣️.json`, with a `p-limit`
 * oracle. */
export type ShellSessionLaneV1<TRoute> = {
  readonly route: (request: TRoute) => Promise<void>;
  readonly run: (job: () => Promise<void>) => Promise<void>;
  readonly idle: () => boolean;
};

export function createShellSessionLaneV1<TRoute>(applyRoute: (request: TRoute) => Promise<void>): ShellSessionLaneV1<TRoute> {
  let tail: Promise<void> = Promise.resolve();
  let queued = 0;
  let waitingRoute: { request: TRoute; done: Promise<void> } | null = null;
  const enqueue = (job: () => Promise<void>): Promise<void> => {
    queued += 1;
    const done = tail.then(job).finally(() => {
      queued -= 1;
    });
    tail = done.catch(() => undefined);
    return done;
  };
  return {
    route: (request) => {
      if (waitingRoute !== null) {
        waitingRoute.request = request;
        return waitingRoute.done;
      }
      const slot: { request: TRoute; done: Promise<void> } = { request, done: Promise.resolve() };
      waitingRoute = slot;
      slot.done = enqueue(() => {
        if (waitingRoute === slot) waitingRoute = null;
        return applyRoute(slot.request);
      });
      return slot.done;
    },
    run: (job) => {
      waitingRoute = null;
      return enqueue(job);
    },
    idle: () => queued === 0,
  };
}

/** 🎛️ The mode one step away from `activeModeId` in declaration order, wrapping at both ends, or `null`
 * when the app declares fewer than two modes. The keyboard half of the navbar mode group
 * (`ui.shell.mode.next`/`.previous`): positional rather than one binding per mode id, because mode ids
 * are plugin-authored while `SHELL_KEYBINDINGS` is a static framework table. An unknown
 * `activeModeId` steps from the first mode, so a session whose mode was dropped by a hot swap still
 * has a keyboard path. */
export function stepModeIdV1(modeIds: readonly string[], activeModeId: string | undefined, step: 1 | -1): string | null {
  if (modeIds.length <= 1) return null;
  const activeIndex = modeIds.indexOf(activeModeId ?? "");
  const from = activeIndex < 0 ? 0 : activeIndex;
  return modeIds[(((from + step) % modeIds.length) + modeIds.length) % modeIds.length] ?? null;
}
