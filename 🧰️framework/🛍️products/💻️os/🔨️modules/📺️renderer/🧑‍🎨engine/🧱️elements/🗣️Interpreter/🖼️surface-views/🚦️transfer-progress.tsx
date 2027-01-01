import { resolveTranslationLabel, SharedBorderRow, useTranslation } from "@semio-tech/ui-react";

type TransferProgress = Readonly<{ received: number; total: number }>;

/** 🚦️ Reports a scene transfer, retaining byte progress while an overdue request can be retried. */
export function SceneTransferProgress({ progress, contentProgress, failed, stalled, incompleteMarkers, cancelled, shown, canRetry, canCancel, canRestart, retry, cancel, restart }: {
  readonly progress?: TransferProgress;
  readonly contentProgress?: TransferProgress;
  readonly failed: boolean;
  readonly stalled: boolean;
  readonly incompleteMarkers: boolean;
  readonly cancelled: boolean;
  readonly shown: boolean;
  readonly canRetry: boolean;
  readonly canCancel: boolean;
  readonly canRestart: boolean;
  readonly retry: () => void;
  readonly cancel: () => void;
  readonly restart: () => void;
}) {
  const { t } = useTranslation();
  const label = resolveTranslationLabel(t("ui.common.loadingSurface")) ?? "";
  const cancelLabel = resolveTranslationLabel(t("ui.common.cancel")) ?? "";
  const cancelledLabel = resolveTranslationLabel(t("ui.common.loadingSurfaceCancelled")) ?? "";
  const restartLabel = resolveTranslationLabel(t("ui.common.restartSurfaceLoading")) ?? "";
  const retryLabel = resolveTranslationLabel(t("ui.common.retry")) ?? "";
  const failureLabel = resolveTranslationLabel(t("ui.common.loadingSurfaceFailed")) ?? "";
  const waitingLabel = resolveTranslationLabel(t("ui.common.loadingSurfaceStalled")) ?? "";
  const overdue = stalled && !failed && !cancelled && progress !== undefined;
  const waiting = !failed && (cancelled || progress !== undefined || contentProgress !== undefined || incompleteMarkers);
  const status = cancelled ? cancelledLabel : overdue ? waitingLabel : label;
  const controls = failed || cancelled || overdue || (progress !== undefined && canCancel);
  const bytes = progress ?? contentProgress;
  const actionClass = "min-h-6 shrink-0 px-double py-single hover:bg-hover-interactive-fill focus-visible:outline focus-visible:outline-2 sm:grow-0!";
  if (!controls && !waiting) return null;
  const bar = shown || controls ? "pointer-events-none block h-1 w-full" : "block w-full";
  return (
    <div className="pointer-events-none absolute inset-x-0 bottom-0 z-10">
      {controls ? <SharedBorderRow edges={["top"]} wrap className="pointer-events-auto bg-background text-sm text-foreground" data-scene-transfer-cancelled={cancelled ? "" : undefined}>
        <span data-shared-border-cell="" role={failed ? "alert" : "status"} className="min-w-0 flex-1 basis-full self-stretch px-double py-single sm:basis-0">{failed ? failureLabel : status}</span>
        {(failed || overdue) && canRetry ? <button data-shared-border-cell="" data-scene-transfer-retry="" type="button" className={actionClass} onClick={retry}>{retryLabel}</button> : null}
        {cancelled && canRestart ? <button data-shared-border-cell="" data-scene-transfer-restart="" type="button" className={actionClass} onClick={restart}>{restartLabel}</button> : null}
        {!failed && !cancelled && progress && canCancel ? <button data-shared-border-cell="" data-scene-transfer-cancel="" type="button" className={actionClass} onClick={cancel}>{cancelLabel}</button> : null}
      </SharedBorderRow> : waiting ? <span role="status" className="sr-only">{status}</span> : null}
      {!failed && bytes ? <progress className={bar} aria-label={label} value={bytes.received} max={bytes.total} /> : !failed && incompleteMarkers && !cancelled ? <progress className={bar} aria-label={label} /> : null}
    </div>
  );
}
