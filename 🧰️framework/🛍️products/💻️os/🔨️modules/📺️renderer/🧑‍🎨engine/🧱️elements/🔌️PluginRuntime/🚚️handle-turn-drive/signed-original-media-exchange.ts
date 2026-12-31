/** 📬️ Crosses one bounded original-media frame through the signed action mailbox. */
import type { BrowserActorActionResultV1, SignedOriginalMediaInput, SignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
import { OriginalMediaCompletionRefused } from "./original-media-sender.ts";
import type { OriginalMediaExchange } from "./original-media-wire.ts";

type Driver = Readonly<{
  current(): boolean;
  active(): boolean;
  dispatch(payload: SignedOriginalMediaInput): Promise<BrowserActorActionResultV1>;
  publish(result: BrowserActorActionResultV1): Promise<"applied" | "unavailable">;
}>;

export function createSignedOriginalMediaExchange(issued: SignedOriginalMediaLoan, driver: Driver): OriginalMediaExchange {
  let active = false;
  let closed = false;
  let cancelled = false;
  return {
    current: driver.current,
    cancelAccepted: () => cancelled,
    async cross(frame, bytes, owned) {
      const cancel = frame.kind === "cancel";
      if (closed || !driver.active()) {
        if (cancel) return;
        throw new Error("signed-original-media.closed");
      }
      if (active) throw new Error("signed-original-media.concurrent-crossing");
      if (frame.loan.instanceId !== issued.loan.instanceId || frame.loan.documentId !== issued.loan.documentId ||
          frame.loan.operationId !== issued.loan.operationId || frame.loan.generation !== issued.loan.generation ||
          frame.loan.baseRevision !== issued.loan.baseRevision) throw new Error("signed-original-media.changed-loan");
      const payload: SignedOriginalMediaInput = { kind: "original-media", issued, frame: frame.kind === "begin"
        ? { phase: "begin", extent: frame.byteLength, name: frame.name, mediaType: frame.mediaType }
        : frame.kind === "page" ? { phase: "page", index: frame.index, bytes: Array.from(bytes ?? []) }
        : { phase: frame.kind } };
      if (frame.kind === "page" ? bytes?.length !== frame.byteLength : bytes !== undefined) throw new Error("signed-original-media.changed-bytes");
      active = true;
      try {
        const deadline = performance.now() + 300_000;
        for (;;) {
          if (!driver.active()) {
            if (cancel) return;
            throw new Error("signed-original-media.retired");
          }
          if (!cancel && (!driver.current() || !owned())) throw new Error("signed-original-media.stale-owner");
          if (performance.now() >= deadline) throw new Error("signed-original-media.receipt-timeout");
          const result = await driver.dispatch(payload);
          const receipt = result.originalMediaReceipt;
          if (!receipt) throw new Error("signed-original-media.missing-receipt");
          if (receipt.result === "accepted" && (cancel || frame.kind === "complete") || cancel && receipt.result === "stale") closed = true;
          if (cancel && receipt.result === "accepted") cancelled = true;
          if (driver.current() && await driver.publish(result) !== "applied" && !cancel) throw new Error("signed-original-media.application-ambiguous");
          if (receipt.result === "accepted" || cancel && receipt.result === "stale") return;
          if (frame.kind === "complete" && receipt.phase === "complete" && receipt.result === "refused" && result.commit === null) throw new OriginalMediaCompletionRefused();
          if (receipt.result === "refused" || receipt.result === "stale") throw new Error("original-media." + receipt.result);
          await new Promise<void>(resolve => setTimeout(resolve, 0));
        }
      } finally {
        active = false;
      }
    },
  };
}
