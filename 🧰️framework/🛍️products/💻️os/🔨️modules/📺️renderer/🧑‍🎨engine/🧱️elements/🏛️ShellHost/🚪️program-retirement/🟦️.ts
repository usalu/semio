/** 🚪️ Approves every captured program before any attachment or instance retires. */
import type { AppDefinition } from "@semio-tech/framework";
import { parsePanelState } from "../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🟦️.tsx";
import type { ActiveSession } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";

export type ProgramRetirementOwnerV1 = Readonly<{ handle: PluginWasmHandle; session: ActiveSession; name: string }>;
export type AttachmentPersistenceProofV1 = Readonly<{ runtimeKey: string; clientInstanceId: string; current: () => boolean }>;
export type ProgramRetirementAdmissionV1 = Readonly<{ current: () => boolean; release: () => void }>;
/** 🔏️ Commits a synchronous replacement under the retirement admission before detaching its previous owners. */
export type ProgramRetirementLeaseV1 = ProgramRetirementAdmissionV1 & Readonly<{ retire: (commit?: () => void) => Promise<boolean> }>;
export type ProgramRetirementWorkV1 = Readonly<{
  signal: AbortSignal;
  persist: (owner: ProgramRetirementOwnerV1, signal: AbortSignal) => Promise<void>;
}>;
export type ProgramRetirementRequestV1 = (owners: readonly ProgramRetirementOwnerV1[], current: () => boolean, work?: ProgramRetirementWorkV1) => Promise<ProgramRetirementLeaseV1 | null>;

export async function admitProgramRetirementV1<T>(ports: Readonly<{
  owners: readonly T[];
  signal: AbortSignal;
  current: () => boolean;
  quiesce: (owner: T) => Promise<boolean>;
  seal: (owner: T) => () => void;
  persist: (owner: T) => Promise<void>;
  confirmDiscard: (owner: T, failure: unknown) => Promise<boolean>;
}>): Promise<ProgramRetirementAdmissionV1 | null> {
  const wait = <R>(operation: Promise<R>): Promise<R> => new Promise((resolve, reject) => {
    const abort = (): void => reject(new Error("program-retirement.cancelled"));
    operation.then(resolve, reject).finally(() => ports.signal.removeEventListener("abort", abort));
    if (ports.signal.aborted) return abort();
    ports.signal.addEventListener("abort", abort, { once: true });
  });
  const releases: (() => void)[] = [];
  let released = false, approved = false;
  const current = (): boolean => !released && !ports.signal.aborted && ports.current();
  const release = (): void => {
    if (released) return;
    released = true;
    for (const unseal of releases.reverse()) unseal();
  };
  try {
    for (const owner of ports.owners) {
      if (!current() || !await wait(ports.quiesce(owner)) || !current()) return null;
      releases.push(ports.seal(owner));
    }
    for (const owner of ports.owners) {
      if (!current()) return null;
      try {
        await wait(ports.persist(owner));
      } catch (failure) {
        if (!current() || !await wait(ports.confirmDiscard(owner, failure))) return null;
      }
      if (!current()) return null;
    }
    approved = current();
    return approved ? { current, release } : null;
  } catch (failure) {
    if (ports.signal.aborted) return null;
    throw failure;
  } finally {
    if (!approved) release();
  }
}

/** 🪪️ Captures the exact main and spawned owners a host or plugin retirement removes. */
export function captureProgramRetirementOwnersV1(loaded: readonly Readonly<{ handle: PluginWasmHandle; manifest: Readonly<{ apps: readonly AppDefinition[] }> }>[], host: ActiveSession | null, pluginIds?: ReadonlySet<string>): readonly ProgramRetirementOwnerV1[] {
  if (host === null) return [];
  const owners: ProgramRetirementOwnerV1[] = [];
  const add = (session: ActiveSession, name: string): void => {
    if (pluginIds !== undefined && !pluginIds.has(session.pluginId)) return;
    const handle = loaded.find(entry => entry.handle.pluginId === session.pluginId)?.handle;
    if (!handle) throw new Error("program-retirement.owner-unavailable");
    if (!owners.some(owner => owner.handle === handle && owner.session.instanceId === session.instanceId)) owners.push({ handle, session, name });
  };
  add(host, host.app.id);
  for (const spawned of parsePanelState(host.viewState)?.spawnedApps ?? []) {
    if (pluginIds !== undefined && !pluginIds.has(spawned.pluginId)) continue;
    const app = loaded.find(entry => entry.handle.pluginId === spawned.pluginId)?.manifest.apps.find(app => app.id === spawned.appId);
    if (!app) throw new Error("program-retirement.app-unavailable");
    add({ pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: host.viewState }, spawned.label);
  }
  return owners;
}

export function sameProgramRetirementOwnersV1(captured: readonly ProgramRetirementOwnerV1[], live: readonly ProgramRetirementOwnerV1[]): boolean {
  return captured.length === live.length && captured.every(owner => live.some(candidate => candidate.handle === owner.handle && candidate.session.pluginId === owner.session.pluginId && candidate.session.app.id === owner.session.app.id && candidate.session.instanceId === owner.session.instanceId));
}

/** 💾️ Whether retiring a program must first keep its document: only a document with an identity can be kept, and only a shell with a data folder can keep anything, so a folderless shell retires the program without a save it could never acknowledge; an example nobody changed (`touched` is false) holds nothing of the person's and is not kept, or every start would leave a copy of it behind ({@link admitProgramRetirementV1}). */
export function programRetirementKeepsDocumentV1(localDataDir: string | undefined, parentDocumentId: string | null, touched: boolean): boolean {
  return touched && Boolean(localDataDir) && parentDocumentId !== null;
}

/** 💾️ An unavailable writer can be skipped only when it holds no reported pending changes. */
export function retirementSkipPersistenceV1<T>(entries:readonly Readonly<{persistence:Readonly<{awaiting:boolean}>;persistenceBindings:readonly T[];status?:Readonly<{pendingMutations:number}>|null}>[],gone:(binding:T)=>boolean):boolean {
  if(!entries.every(entry=>entry.persistence.awaiting||entry.persistenceBindings.every(gone)))return false;
  if(entries.some(entry=>(entry.status?.pendingMutations??0)>0))throw new Error("document-switch.unsaved");
  return true;
}

const abandonedContentV1 = new WeakMap<object, Set<number>>();

/** 🍂️ Marks a program whose content the shell gave up because the stored drawing takes its place again: retiring it keeps nothing, or the given-up content would be kept under that drawing's identity and take its place a second time. */
export function abandonProgramContentV1(program: object, instanceId: number): void {
  abandonedContentV1.set(program, (abandonedContentV1.get(program) ?? new Set()).add(instanceId));
}

/** 🌿️ Takes the mark of {@link abandonProgramContentV1} back once the program is attached to its document again. */
export function reclaimProgramContentV1(program: object, instanceId: number): void {
  abandonedContentV1.get(program)?.delete(instanceId);
}

/** 🍂️ Whether {@link abandonProgramContentV1} marked the instance. */
export function programContentAbandonedV1(program: object, instanceId: number): boolean {
  return abandonedContentV1.get(program)?.has(instanceId) === true;
}

/** 🪦️ Resolves once no program retirement is running: a document open must not start while the previous program of the same document is still retiring, or it re-focuses or races the retiring instance. Bounded so a stuck retirement cannot hold an open forever. */
export async function settleProgramRetirementsV1(inFlight: ReadonlySet<Promise<unknown>>, options: Readonly<{ signal?: AbortSignal; timeoutMs?: number }> = {}): Promise<void> {
  if (options.signal?.aborted) throw new Error("program-retirement.cancelled");
  if (inFlight.size === 0) return;
  let rejectWait: (error: Error) => void = () => undefined;
  const interrupted = new Promise<never>((_, reject) => { rejectWait = reject; });
  const cancel = (): void => rejectWait(new Error("program-retirement.cancelled"));
  const timer = setTimeout(() => rejectWait(new Error("program-retirement.timeout")), options.timeoutMs ?? 30_000);
  options.signal?.addEventListener("abort", cancel, { once: true });
  try {
    while (inFlight.size > 0) await Promise.race([Promise.allSettled([...inFlight]), interrupted]);
  } finally {
    clearTimeout(timer);
    options.signal?.removeEventListener("abort", cancel);
  }
}
