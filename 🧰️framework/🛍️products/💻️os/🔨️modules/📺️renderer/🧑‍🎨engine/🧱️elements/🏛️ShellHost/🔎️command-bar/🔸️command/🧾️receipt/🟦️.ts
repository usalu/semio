import type { BrowserActorActionCommitReceiptV1 } from "@semio-tech/framework/browser-bundle/action-handoff";

type DirectCommandOutcome = "guest-applied" | "rejected" | "failed";
type DirectCommandReceipt = Readonly<{
  sequence: number;
  address: string;
  instanceId: number;
  state: "pending" | DirectCommandOutcome;
  commit?: BrowserActorActionCommitReceiptV1;
}>;

const sequences = new WeakMap<HTMLElement, number>();

/** 🧾️ Holds only the latest direct command of a shell, without retaining its arguments. */
export function beginDirectCommandReceiptV1(
  root: HTMLElement,
  address: string,
  instanceId: number,
): Readonly<{ settle(state: DirectCommandOutcome, current: () => boolean, commit?: BrowserActorActionCommitReceiptV1 | null): void }> {
  const sequence = (sequences.get(root) ?? 0) + 1;
  sequences.set(root, sequence);
  const write = (state: DirectCommandReceipt["state"], commit?: BrowserActorActionCommitReceiptV1 | null) => {
    root.dataset.semioCommandReceipt = JSON.stringify({ sequence, address, instanceId, state, ...(state === "guest-applied" && commit ? { commit } : {}) } satisfies DirectCommandReceipt);
  };
  write("pending");
  return Object.freeze({
    settle(state: DirectCommandOutcome, current: () => boolean, commit?: BrowserActorActionCommitReceiptV1 | null) {
      if (sequences.get(root) !== sequence) return;
      if (current()) write(state, commit);
      else delete root.dataset.semioCommandReceipt;
    },
  });
}
