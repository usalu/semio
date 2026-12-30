/** 🚪 Controls exact-handle sink admission across surface quiescence. */
export function createSinkAdmission() {
  const blocked = new WeakMap<object, Map<number, number>>();
  return {
    current(handle: object, receiver: number) { return !blocked.get(handle)?.has(receiver); },
    close(handle: object, receiver: number) { const set = blocked.get(handle) ?? new Map<number, number>(); set.set(receiver, (set.get(receiver) ?? 0) + 1); blocked.set(handle, set); },
    open(handle: object, receiver: number) { const set = blocked.get(handle), count = set?.get(receiver) ?? 0; if (count > 1) set!.set(receiver, count - 1); else set?.delete(receiver); if (!set?.size) blocked.delete(handle); },
  };
}

/** 🧾 Admits the actual payload once, retaining session work until its publication callback. */
export function acceptDocumentEffects<Token>(ports: {
  admitted: () => boolean;
  tokens: readonly Token[];
  effect: (token: Token) => (success: boolean) => void;
  begin: () => () => void;
  apply: (observe: (applied: boolean) => void) => Promise<void>;
  fault: (error: unknown) => void;
}): boolean {
  if (!ports.admitted()) return false;
  const finishes: ((success: boolean) => void)[] = [];
  let release: (() => void) | undefined, applied = false;
  try {
    for (const token of ports.tokens) finishes.push(ports.effect(token));
    release = ports.begin();
    void ports.apply(value => { applied = value; }).catch(error => { applied = false; ports.fault(error); }).finally(() => {
      for (const finish of finishes) finish(applied);
      release?.();
    });
    return true;
  } catch (error) {
    for (const finish of finishes) finish(false);
    release?.();
    ports.fault(error);
    return true;
  }
}
