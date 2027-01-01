/** 📬️ Crosses one bounded original-media frame through the signed action mailbox. */
import type { BrowserActorActionResultV1, SignedOriginalMediaInput, SignedOriginalMediaLoan, SignedOriginalMediaPreview } from "@semio-tech/framework/browser-bundle/action-handoff";
import { awaitAbortableFileWorkV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/📖️bounded-blob.ts";
import { OriginalMediaCompletionRefused } from "./original-media-sender.ts";
import type { OriginalMediaExchange } from "./original-media-wire.ts";

type Driver = Readonly<{
  current(): boolean;
  active(): boolean;
  dispatch(payload: SignedOriginalMediaInput): Promise<BrowserActorActionResultV1>;
  publish(result: BrowserActorActionResultV1): Promise<"applied" | "unavailable">;
  preview?(page: SignedOriginalMediaPreview, signal: AbortSignal): Promise<boolean>;
}>;

export function createSignedOriginalMediaExchange(issued: SignedOriginalMediaLoan, driver: Driver): OriginalMediaExchange {
  let active = false;
  let closed = false;
  let cancelled = false;
  return {
    current: driver.current,
    cancelAccepted: () => cancelled,
    async cross(frame, bytes, owned, signal, previewProgress) {
      const cancel = frame.kind === "cancel";
      if (closed || !driver.active()) {
        if (cancel) return;
        throw new Error("signed-original-media.closed");
      }
      if (active) throw new Error("signed-original-media.concurrent-crossing");
      if (frame.loan.instanceId !== issued.loan.instanceId || frame.loan.documentId !== issued.loan.documentId ||
          frame.loan.operationId !== issued.loan.operationId || frame.loan.generation !== issued.loan.generation ||
          frame.loan.baseRevision !== issued.loan.baseRevision) throw new Error("signed-original-media.changed-loan");
      const preview = driver.preview;
      let payload: SignedOriginalMediaInput = { kind: "original-media", issued, frame: frame.kind === "begin"
        ? { phase: "begin", extent: frame.byteLength, name: frame.name, mediaType: frame.mediaType }
        : frame.kind === "page" ? { phase: "page", index: frame.index, bytes: Array.from(bytes ?? []) }
        : frame.kind === "complete" && preview && signal && !signal.aborted ? { phase: "complete", preview: true }
        : { phase: frame.kind } };
      if (frame.kind === "page" ? bytes?.length !== frame.byteLength : bytes !== undefined) throw new Error("signed-original-media.changed-bytes");
      active = true;
      try {
        const deadline = performance.now() + 300_000;
        let previewDeclined = false;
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
          const pageIndex = frame.kind === "page" ? frame.index : undefined;
          if (receipt.operationId !== issued.loan.operationId || receipt.phase !== frame.kind || receipt.pageIndex !== pageIndex) {
            throw new Error("signed-original-media.foreign-receipt");
          }
          if (receipt.result === "accepted" && (cancel || frame.kind === "complete") || cancel && receipt.result === "stale") closed = true;
          if (cancel && receipt.result === "accepted") cancelled = true;
          if (driver.current() && await driver.publish(result) !== "applied" && !cancel) throw new Error("signed-original-media.application-ambiguous");
          const page = receipt.preview;
          if (page !== undefined && !previewDeclined && preview && signal !== undefined && !signal.aborted && driver.current() && owned()) {
            try { previewDeclined = !await awaitAbortableFileWorkV1(signal, () => preview(page, signal)); }
            catch { previewDeclined = true; }
            if (previewDeclined) payload = { ...payload, frame: { phase: "complete" } };
            if (!signal.aborted && owned()) {
              const end = page.offset + page.bytes.length;
              if (!previewDeclined) previewProgress?.(end, page.extent);
              if (previewDeclined || end === page.extent) previewProgress?.(0, null);
            }
          }
          if (receipt.result === "accepted" || cancel && receipt.result === "stale") return;
          if (frame.kind === "complete" && receipt.result === "refused" && result.commit === null) throw new OriginalMediaCompletionRefused();
          if (receipt.result === "refused" || receipt.result === "stale") throw new Error("original-media." + receipt.result);
          await new Promise<void>(resolve => setTimeout(resolve, 0));
        }
      } finally {
        active = false;
      }
    },
  };
}
