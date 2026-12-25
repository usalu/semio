/** 🪪️ The shell session id, the suffix of the shell actor id. Shells open at the same time never have the same one; a reload or a later visit claims one that is free, so the edits it kept stay its own. Where the browser cannot hold an id exclusively, every document gets a new one.
 * @see ./🧪️tests/🟦️.test.ts */

export const SHELL_SESSION_TAB_KEY = "semio.shell.session";
export const SHELL_SESSION_POOL_KEY = "semio.shell.sessions";
const RELOAD_HANDOVER_MS = 1000;
const CLAIM_DEADLINE_MS = 5000;

export interface ShellSessionStorePortV1 {
  readonly get: (key: string) => string | null;
  readonly set: (key: string, value: string) => void;
}

/** 🔌️ What a claim needs: the store shared by every visit, the store of this tab across its reloads, and the exclusive hold of an id for as long as this document lives (`waitMs` lets a reloaded tab take over from its predecessor); `claim` is `null` where the browser offers no such hold, and one that does not answer within `deadlineMs` counts as refused. */
export interface ShellSessionPortsV1 {
  readonly device: ShellSessionStorePortV1;
  readonly tab: ShellSessionStorePortV1;
  readonly claim: ((sessionId: string, waitMs: number) => Promise<boolean>) | null;
  readonly mint: () => string;
  readonly deadlineMs?: number;
}

function pooledSessionIdsV1(device: ShellSessionStorePortV1): readonly string[] {
  try {
    const stored: unknown = JSON.parse(device.get(SHELL_SESSION_POOL_KEY) ?? "[]");
    return Array.isArray(stored) ? stored.filter((id): id is string => typeof id === "string" && id !== "") : [];
  } catch {
    return [];
  }
}

/** 🎫️ `sessionId` is this document's own new id until the claim settles, `claimed` the id it holds from then on. */
export function openShellSessionV1(ports: ShellSessionPortsV1): { readonly sessionId: string; readonly claimed: Promise<string> } {
  const own = ports.tab.get(SHELL_SESSION_TAB_KEY), fresh = ports.mint();
  const hold = async (): Promise<string> => {
    const { claim } = ports;
    if (claim === null) return fresh;
    if (own !== null && (await claim(own, RELOAD_HANDOVER_MS))) return own;
    for (const candidate of pooledSessionIdsV1(ports.device)) if (candidate !== own && (await claim(candidate, 0))) return candidate;
    await claim(fresh, 0);
    return fresh;
  };
  let timer: ReturnType<typeof setTimeout> | undefined;
  const deadline = new Promise<never>((_, reject) => (timer = setTimeout(reject, ports.deadlineMs ?? CLAIM_DEADLINE_MS)));
  const claimed = Promise.race([hold(), deadline]).finally(() => clearTimeout(timer)).then(
    (sessionId) => {
      if (ports.claim === null) return sessionId;
      ports.tab.set(SHELL_SESSION_TAB_KEY, sessionId);
      const pool = pooledSessionIdsV1(ports.device);
      if (!pool.includes(sessionId)) ports.device.set(SHELL_SESSION_POOL_KEY, JSON.stringify([...pool, sessionId]));
      return sessionId;
    },
    () => fresh,
  );
  return { sessionId: fresh, claimed };
}

function browserTabStoreV1(shellId: string): ShellSessionStorePortV1 {
  return {
    get: (key) => {
      try {
        return globalThis.sessionStorage?.getItem(`${key}.${shellId}`) ?? null;
      } catch {
        return null;
      }
    },
    set: (key, value) => {
      try {
        globalThis.sessionStorage?.setItem(`${key}.${shellId}`, value);
      } catch {}
    },
  };
}

function browserSessionClaimV1(locks: LockManager): NonNullable<ShellSessionPortsV1["claim"]> {
  return (sessionId, waitMs) =>
    new Promise<boolean>((resolve, reject) => {
      const options: LockOptions = waitMs > 0 ? { signal: AbortSignal.timeout(waitMs) } : { ifAvailable: true };
      locks
        .request(`${SHELL_SESSION_TAB_KEY}.${sessionId}`, options, (lock) => {
          resolve(lock !== null);
          return lock === null ? undefined : new Promise<never>(() => {});
        })
        .catch((error: unknown) => (error instanceof DOMException && (error.name === "TimeoutError" || error.name === "AbortError") ? resolve(false) : reject(error)));
    });
}

/** 🌐️ The browser's ports over the shell's scoped storage; an ephemeral shell remembers nothing beyond it, and each shell of one page keeps its own id across the tab's reloads. */
export function browserShellSessionPortsV1(device: ShellSessionStorePortV1, ephemeral: boolean, shellId: string): ShellSessionPortsV1 {
  const locks = ephemeral ? undefined : globalThis.navigator?.locks;
  return { device, tab: ephemeral ? device : browserTabStoreV1(shellId), claim: locks ? browserSessionClaimV1(locks) : null, mint: () => Math.random().toString(36).slice(2) };
}
