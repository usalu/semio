import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withPromotionLockV1 } from "../../📤️promotion/🟦️.ts";
import {
  readSealedLoaderV1, readSealedPointerV1, readSealedReceiptV1, sealedEntryKeyV1, sealedEntryOfV1,
  sealedStoreDirectoryV1, sealedTreeDriftV1, verifySealedSnapshotV1, type SealedPolicyV1,
} from "../../🟦️.ts";

type AdmissionV1 = Readonly<{
  policy: SealedPolicyV1;
  signal: AbortSignal;
  since: number;
  demanding: boolean;
  waiting: (pid: number | undefined, seconds: number) => void;
}>;

/** 🎫️ Elects one capacity requester for an exact foreground batch. The separate admission transaction is reclaimed when its owner exits, including while queued for a grant. */
export async function withForegroundPromotionAdmissionV1<T>(
  root: string, paths: readonly string[], options: AdmissionV1,
  reuse: () => T | undefined, reserve: () => Promise<T>,
): Promise<T | undefined> {
  const scope = JSON.stringify([...new Set(paths)].sort());
  const directory = join(sealedStoreDirectoryV1(root, options.policy), "admission", sealedEntryKeyV1(scope));
  const lock = { directory, lock: join(directory, "lock.sqlite") };
  let followed = false;
  return withPromotionLockV1(lock, {
    ...options, now: Date.now, step: () => {}, served: () => false,
    sleep: (milliseconds, signal) => delay(milliseconds, undefined, { signal }),
    waiting: (pid, seconds) => { followed = true; options.waiting(pid, seconds); },
  }, async () => {
    options.signal.throwIfAborted();
    const available = followed ? reuse() : undefined;
    return available ?? await reserve();
  });
}

/** 🔏️ Reuses a whole foreground batch only when each current pointer still names a verified snapshot and loader with a fresh source receipt. */
export function freshForegroundPointersV1(root: string, paths: readonly string[], policy: SealedPolicyV1) {
  const pointers = [];
  for (const path of paths) {
    const store = sealedEntryOfV1(root, path, policy), pointer = readSealedPointerV1(store);
    if (!pointer) return undefined;
    const receipt = readSealedReceiptV1(store, pointer.digest);
    if (!receipt?.tree || receipt.loader !== pointer.loader ||
        !sealedTreeDriftV1(root, receipt.tree, policy).fresh ||
        readSealedLoaderV1(store, pointer) === undefined || !verifySealedSnapshotV1(store, pointer)) return undefined;
    pointers.push({ store, pointer });
  }
  for (const { store, pointer } of pointers) {
    const current = readSealedPointerV1(store);
    if (current?.digest !== pointer.digest || current.loader !== pointer.loader ||
        current.bytes !== pointer.bytes || current.promotedAtMs !== pointer.promotedAtMs) return undefined;
  }
  return pointers.map(({ pointer }) => pointer);
}
