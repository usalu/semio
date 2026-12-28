import { SharedBorderRow } from "@semio-tech/ui-react";

interface HostActivityProps {
  readonly message: string;
  readonly error?: boolean;
  readonly detail?: string;
  readonly progress?: { readonly label: string; readonly value?: number; readonly max?: number };
  readonly action?: { readonly label: string; readonly run: () => void };
}

/** ⏳️ Keeps editor feedback scrollable while the recovery or cancellation control stays reachable. */
export function HostActivity({ message, error, detail, progress, action }: HostActivityProps) {
  return (
    <SharedBorderRow orientation="vertical" data-host-activity="" className="pointer-events-auto min-h-0 max-h-full w-full text-sm">
      <div data-shared-border-cell="" role={error ? "alert" : "status"} className="min-h-0 overflow-auto overscroll-contain px-single py-1 [overflow-wrap:anywhere]">
        <span className={error ? "text-destructive" : undefined}>{message}</span>
        {detail ? <span className="block">{detail}</span> : null}
        {progress ? <progress className="block w-full" aria-label={progress.label} value={progress.value} max={progress.max} /> : null}
      </div>
      {action ? <button data-shared-border-cell="" type="button" className="min-h-6 shrink-0 px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]" onClick={action.run}>{action.label}</button> : null}
    </SharedBorderRow>
  );
}
