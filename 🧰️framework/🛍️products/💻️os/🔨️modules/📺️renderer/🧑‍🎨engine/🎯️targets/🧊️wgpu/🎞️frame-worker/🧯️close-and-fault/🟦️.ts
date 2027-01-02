import { assetAbort, bootAbort, closed, closeOwner, closing, frameTurns, frameTurnTasks, interactiveJobs, jobsCloseComplete, lifecycle, mediaRetirement, originalFrameSource, pendingFault, runtime, runtimeCloseComplete, scope, setAssetAbort, setClosed, setCloseOwner, setClosing, setFailed, setFrameTurnTasks, setJobsCloseComplete, setMediaRetirement, setPendingFault, setRuntimeCloseComplete } from "../🧵️state/🟦️.ts";
import { mediaRegistry } from "../🎬️keep-artifact/🏃️runtime/🟦️.ts";
import { ownedStep, post } from "../⏱️steps-and-reporting/🟦️.ts";
import { cancelPageImageDecode } from "../🖼️page-image-decode/🟦️.ts";
import { retireWgpuLinkedArtifacts } from "../🔗️linked-artifacts/🟦️.ts";
import { settleWgpuDownloadDelivery } from "../📤️segmented-download/🟦️.ts";
import { pendingHostIo } from "../🧵️state/🟦️.ts";

function reportFault(failure: NonNullable<typeof pendingFault>, closeFailed?: true): void {
  const { code, detail, originalFailure } = failure;
  post({ kind: "fault", lifecycle, code, detail, originalFailure, closeFailed }, originalFailure ? [originalFailure.bytes.buffer as ArrayBuffer] : []);
}

async function closeRuntime(): Promise<void> {
  await Promise.all([mediaRetirement, settleWgpuDownloadDelivery()]);
  await originalFrameSource?.close();
  for (;;) {
    ownedStep("close-step", () => {
      if (closeOwner === "runtime" && !runtimeCloseComplete) {
        setRuntimeCloseComplete(runtime ? runtime.closeStep() : true);
        setCloseOwner("jobs");
      } else if (!jobsCloseComplete) {
        setJobsCloseComplete(interactiveJobs ? interactiveJobs.closeStep() : true);
        setCloseOwner("runtime");
      } else if (!runtimeCloseComplete) {
        setCloseOwner("runtime");
      }
    });
    if (runtimeCloseComplete && jobsCloseComplete && (frameTurns?.terminalIsEmpty() ?? true)) break;
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
  }
  if (pendingFault) reportFault(pendingFault);
  post({ kind: "closed", lifecycle });
  frameTurnTasks?.close();
  setFrameTurnTasks(undefined);
  setClosed(true);
  scope.close();
}

export function beginClose(): void {
  if (closed || closing) return;
  setClosing(true);
  retireWgpuLinkedArtifacts();
  bootAbort.abort();
  for (const [requestId, pending] of pendingHostIo) {
    pendingHostIo.delete(requestId);
    try { scope.postMessage({ kind: "host-io-cancel", lifecycle, requestId }); } catch {}
    pending.reject(new Error("wgpu-host-io: the frame Worker is closing"));
  }
  setMediaRetirement(mediaRegistry.close());
  setFailed(pendingFault !== undefined);
  setRuntimeCloseComplete(runtime === undefined);
  setJobsCloseComplete(interactiveJobs === undefined);
  frameTurns?.beginClose();
  assetAbort?.abort();
  setAssetAbort(undefined);
  cancelPageImageDecode();
  if (runtime) {
    try {
      ownedStep("asset-abort", () => runtime!.abortAssetResponse());
    } catch (error) {
      (pendingFault ?? setPendingFault({ code: "asset-abort-fault", detail: error instanceof Error ? error.message : String(error) }));
    }
  }
  interactiveJobs?.close();
  void closeRuntime().catch(error => {
    reportFault(pendingFault ?? { code: "worker-close-failed", detail: error instanceof Error ? error.message : String(error) }, true);
  });
}

export function fault(code: string, detail: string): void {
  requestFault(code, detail);
}

export function requestFault(code: string, detail: string): void {
  if (closed || pendingFault) return;
  setPendingFault({ code, detail });
  setFailed(true);
  beginClose();
}
