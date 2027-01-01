/** 🗨️ Exact ephemeral session and mount ownership for Shell dialog effects. */
export type ShellDialogOriginV1 = Readonly<{
  pluginId: string;
  appId: string;
  controllerId: string;
  sessionInstanceId: number;
  document: Readonly<{
    runtimeKey: string;
    clientInstanceId: string;
    scope: Readonly<{ spaceId: string; documentId: string }> | null;
  }> | null;
}>;

export type ShellDialogWindowV1 = Readonly<{ id: string; mount: symbol | null }>;

export type ShellDialogV1 = Readonly<{
  openingId: number;
  dialogId: string;
  origin: ShellDialogOriginV1;
  seedArgs?: Readonly<Record<string, unknown>>;
  /** 🎯️ The exact hosted app instance and document mount that own the reply. */
  target?: Readonly<{ origin: ShellDialogOriginV1; spawnedId: string }>;
  window?: ShellDialogWindowV1;
}>;

/** 📬️ Addresses a dialog reply to its declaring program irrespective of subsequent focus. */
export function shellDialogProgramV1(dialog: ShellDialogV1) {
  const { pluginId, appId, sessionInstanceId: instanceId } = dialog.target?.origin ?? dialog.origin;
  return { pluginId, appId, instanceId, spawnedId: dialog.target?.spawnedId ?? null };
}

export type ShellDialogSessionV1 = Readonly<{
  pluginId: string;
  instanceId: number;
  app: Readonly<{ id: string; controllerId: string }>;
}>;

export type ShellDialogMountV1 = Readonly<{
  session: ShellDialogSessionV1;
  runtimeKey: string;
  clientInstanceId: string;
  scope?: Readonly<{ spaceId: string; documentId: string }> | null;
}>;

/** 🪪️ Numeric instances are never identities across plugins or apps. */
export function shellDialogSessionIsCurrentV1(owner: ShellDialogSessionV1 | null, current: ShellDialogSessionV1 | null): boolean {
  return owner !== null && current !== null && owner.pluginId === current.pluginId && owner.instanceId === current.instanceId
    && owner.app.id === current.app.id && owner.app.controllerId === current.app.controllerId;
}

/** 🔑️ The string that is equal exactly while {@link shellDialogSessionIsCurrentV1} holds, so an effect keyed on it re-runs only when the session changes identity and not when its view state is republished; `null` has the empty key. */
export function shellDialogSessionKeyV1(session: ShellDialogSessionV1 | null): string {
  return session === null ? "" : [session.pluginId, session.instanceId, session.app.id, session.app.controllerId].join("\u0000");
}

/** 📍️ Copies one unambiguous mount, or a documentless session without document authority. */
export function shellDialogOriginV1(session: ShellDialogSessionV1 | null, mounts: readonly ShellDialogMountV1[]): ShellDialogOriginV1 | null {
  if (session === null) return null;
  const matches = mounts.filter((mount) => shellDialogSessionIsCurrentV1(session, mount.session));
  if (matches.length > 1) return null;
  const mount = matches[0];
  return {
    pluginId: session.pluginId,
    appId: session.app.id,
    controllerId: session.app.controllerId,
    sessionInstanceId: session.instanceId,
    document: mount === undefined ? null : {
      runtimeKey: mount.runtimeKey,
      clientInstanceId: mount.clientInstanceId,
      scope: mount.scope == null ? null : { ...mount.scope },
    },
  };
}

/** 🔒️ Refuses mount replacement, scope substitution and detached owners before any UI dispatch. */
export function shellDialogOriginIsCurrentV1(owner: ShellDialogOriginV1 | null, current: ShellDialogOriginV1 | null): boolean {
  if (owner === null || current === null || owner.pluginId !== current.pluginId || owner.appId !== current.appId
    || owner.controllerId !== current.controllerId || owner.sessionInstanceId !== current.sessionInstanceId) return false;
  if (owner.document === null || current.document === null) return owner.document === current.document;
  return owner.document.runtimeKey === current.document.runtimeKey && owner.document.clientInstanceId === current.document.clientInstanceId
    && (owner.document.scope === null || current.document.scope === null
      ? owner.document.scope === current.document.scope
      : owner.document.scope.spaceId === current.document.scope.spaceId && owner.document.scope.documentId === current.document.scope.documentId);
}

/** 🎭️ An effect source must remain the primary app or an exact live spawned app, with its original mount. */
export function shellEffectSourceIsCurrentV1(
  source: ShellDialogOriginV1 | null,
  mounted: ShellDialogOriginV1 | null,
  primary: ShellDialogSessionV1 | null,
  spawned: readonly Readonly<{ pluginId: string; appId: string; instanceId: number }>[],
): boolean {
  if (source === null || !shellDialogOriginIsCurrentV1(source, mounted) || primary === null) return false;
  return (source.pluginId === primary.pluginId && source.appId === primary.app.id
    && source.controllerId === primary.app.controllerId && source.sessionInstanceId === primary.instanceId)
    || spawned.some((entry) => entry.pluginId === source.pluginId && entry.appId === source.appId && entry.instanceId === source.sessionInstanceId);
}

/** 🎭️ Whether an effect pass may still run: the shell that PRESENTS it is still the primary session's current origin,
 * and its SOURCE is still the primary app or an exact live spawned app ({@link shellEffectSourceIsCurrentV1}). A program's
 * own lanes — operation progress, operation completion, deferred effects — are presented by the primary session like
 * every action is; capturing the PROGRAM as the presentation made every spawned program's pass fail this check, so its
 * live progress never reached the screen and only an unrelated action's refresh repainted it (a Tasks row stayed
 * "suspended" after Resume; ticket 26/09/23 U5). */
export function shellEffectOwnerIsCurrentV1(
  owner: Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null }>,
  current: Readonly<{ presentation: ShellDialogOriginV1 | null; mounted: ShellDialogOriginV1 | null; primary: ShellDialogSessionV1 | null; spawned: readonly Readonly<{ pluginId: string; appId: string; instanceId: number }>[] }>,
): boolean {
  return shellDialogOriginIsCurrentV1(owner.presentation, current.presentation) && shellEffectSourceIsCurrentV1(owner.source, current.mounted, current.primary, current.spawned);
}

/** 📬️ The owner a late answer or watch update of a guest request is delivered under: the SAME requester (program,
 * instance and mount) presented by the shell as it is NOW, so an answer outlives a re-render and a change of what the
 * primary session shows, and still dies with its requester. A requester that had no document when it asked takes the one
 * it has mounted since. */
export function shellRequesterOwnerV1<Owner extends Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null; inputSeq: number | null }>>(
  requested: Owner,
  now: Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null }>,
): Omit<Owner, "presentation" | "source" | "inputSeq"> & Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null; inputSeq: null }> {
  return { ...requested, presentation: now.presentation, source: adoptFirstMount(requested.source, now.source), inputSeq: null };
}

const adoptFirstMount = (before: ShellDialogOriginV1 | null, after: ShellDialogOriginV1 | null): ShellDialogOriginV1 | null =>
  before !== null && after !== null && before.document === null && shellDialogOriginIsCurrentV1(before, { ...after, document: null }) ? after : before;

/** 🌱️ The owner of a program's own follow-up actions once its FIRST document is mounted: what a program asked for while it
 * had no document (its first check at start) is still its own when the document arrives. A program that had a document
 * keeps that one, so a replaced or detached document still ends the pass. */
export function shellOwnerAfterFirstMountV1<Owner extends Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null }>>(owner: Owner, now: Readonly<{ presentation: ShellDialogOriginV1 | null; source: ShellDialogOriginV1 | null }>): Owner {
  return { ...owner, presentation: adoptFirstMount(owner.presentation, now.presentation), source: adoptFirstMount(owner.source, now.source) };
}

/** 🚪️ Creation is admitted before its await and before publication; an expired result is retired exactly once. */
export async function createAdmittedShellInstanceV1<T>(admit: () => boolean, create: () => Promise<T>, retire: (instance: T) => Promise<void>): Promise<T | null> {
  if (!admit()) return null;
  const instance = await create();
  if (admit()) return instance;
  await retire(instance);
  return null;
}
