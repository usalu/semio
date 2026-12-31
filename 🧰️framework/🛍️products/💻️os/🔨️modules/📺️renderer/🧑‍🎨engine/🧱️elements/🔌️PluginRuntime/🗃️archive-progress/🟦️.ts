/** 🗃️ Witnesses actual progress of an admitted archive operation for its actor activation. */
export type ArchiveProgressActivationV1 = Readonly<{ actorId: string; activationGeneration: bigint; assertActive(): void }>;
export type ArchiveProgressStatusV1 = Readonly<{ operation: number | bigint; completed: number }>;

/** 🧭️ A per-handle witness ignores stale operations, retired activations and unchanged counts. */
export function createArchiveProgressWitnessV1(current: (instanceId: number, activation: ArchiveProgressActivationV1) => boolean) {
  type Owner = { actorId: string; generation: bigint; revision: bigint };
  const owners = new Map<number, Owner>();
  const active = (instanceId: number, activation: ArchiveProgressActivationV1): boolean => {
    try { activation.assertActive(); return current(instanceId, activation); } catch { return false; }
  };
  const matches = (owner: Owner | undefined, activation: ArchiveProgressActivationV1): owner is Owner => owner !== undefined && owner.actorId === activation.actorId && owner.generation === activation.activationGeneration;
  return {
    begin(instanceId: number, activation: ArchiveProgressActivationV1) {
      if (!active(instanceId, activation)) return { observe: (_status: ArchiveProgressStatusV1): void => {}, end: (): void => {} };
      let owner = owners.get(instanceId);
      if (!matches(owner, activation)) { owner = { actorId: activation.actorId, generation: activation.activationGeneration, revision: 0n }; owners.set(instanceId, owner); }
      const captured = owner;
      let operation: number | bigint | undefined;
      let completed = 0;
      let closed = false;
      return {
        observe(status: ArchiveProgressStatusV1): void {
          if (closed || owners.get(instanceId) !== captured || !active(instanceId, activation) || !Number.isSafeInteger(status.completed) || status.completed < 0) return;
          if (operation === undefined) operation = status.operation;
          if (operation !== status.operation || status.completed <= completed) return;
          completed = status.completed;
          captured.revision += 1n;
        },
        end(): void { closed = true; },
      };
    },
    read(instanceId: number, activation: ArchiveProgressActivationV1): bigint {
      const owner = owners.get(instanceId);
      return matches(owner, activation) && active(instanceId, activation) ? owner.revision : 0n;
    },
    retire(instanceId: number): void { owners.delete(instanceId); },
  };
}
