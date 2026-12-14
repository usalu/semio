type ImageChildV1 = Readonly<{ id: string; leaseResource: string }>;

type NestedImageCyclePortsV1<Child extends ImageChildV1> = Readonly<{
  check(): void;
  acquire(child: Child): Promise<() => void>;
  validate(children: readonly Child[]): Promise<void>;
  detach(child: Child): Promise<void>;
  restore(child: Child): Promise<void>;
}>;

/** 🧩 Holds every child lease across the parent cycle and reconciles each attempted detach before releasing them. */
export async function withTemporarilyDetachedNativeImageChildrenV1<Child extends ImageChildV1, Result>(
  children: readonly Child[], ports: NestedImageCyclePortsV1<Child>, reclaimParent: () => Promise<Result>,
): Promise<Result> {
  const ordered = [...children].sort((a, b) => a.leaseResource < b.leaseResource ? -1 : a.leaseResource > b.leaseResource ? 1 : 0);
  const releases: (() => void)[] = [], attempted: Child[] = [], failures: unknown[] = [];
  let result: { value: Result } | undefined;
  try {
    for (const child of ordered) {
      ports.check();
      releases.push(await ports.acquire(child));
    }
    await ports.validate(ordered);
    for (const child of ordered) {
      ports.check();
      attempted.push(child);
      await ports.detach(child);
    }
    ports.check();
    result = { value: await reclaimParent() };
  } catch (error) {
    failures.push(error);
  }
  for (const child of attempted.reverse()) {
    try { await ports.restore(child); } catch (error) { failures.push(error); }
  }
  for (const release of releases.reverse()) {
    try { release(); } catch (error) { failures.push(error); }
  }
  if (failures.length > 1) throw new AggregateError(failures, "Nested image reclaim and recovery failed", { cause: failures[0] });
  if (failures.length === 1) throw failures[0];
  return result!.value;
}
