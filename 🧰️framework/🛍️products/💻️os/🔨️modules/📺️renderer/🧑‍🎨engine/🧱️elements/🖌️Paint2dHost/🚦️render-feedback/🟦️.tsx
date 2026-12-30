import { localeLanguageV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { surfaceControlProps } from "../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";

export type PaintProgress = Readonly<{ pending: boolean; completed: number; total: number; error: string | null }>;

/** 🚦️ Reports paint progress, tool switching, and canvas failure at the attached surface. */
export function PaintFeedback({ language, switching, failure, progress, onCancel }: { readonly language?: string; readonly switching: boolean; readonly failure?: string; readonly progress: PaintProgress; readonly onCancel: () => void }) {
  const spoken = language === undefined ? undefined : localeLanguageV1(language);
  const text = spoken === "en" ? { switching: "Switching tools…", rendering: "Rendering image", cancel: "Cancel rendering", failed: "Image rendering failed" } : spoken === "de" ? { switching: "Werkzeug wird gewechselt …", rendering: "Bild wird gerendert", cancel: "Rendern abbrechen", failed: "Bild konnte nicht gerendert werden" } : null;
  const renderError = text && progress.error ? `${text.failed}: ${progress.error}` : null;
  const message = [failure, renderError].filter(Boolean).join("\n");
  const rendering = progress.pending && !progress.error && text;
  if (!message && !rendering && !(switching && text)) return null;
  return (
    <SharedBorderRow orientation="vertical" data-slot="paint-feedback" {...surfaceControlProps}
      className="absolute bottom-0 left-0 z-50 min-h-0 max-h-[60%] w-72 max-w-full bg-background text-xs text-foreground [overflow-wrap:anywhere]">
      {message && <SharedBorderRowCell role="alert" tabIndex={0} className="min-h-0 overflow-y-auto overscroll-contain whitespace-pre-wrap" onKeyDown={event => event.stopPropagation()}>
        <span className="my-auto min-w-0">{message}</span>
      </SharedBorderRowCell>}
      {rendering && (
        <SharedBorderRow framed={false} data-shared-border-cell="" role="status" className="shrink-0">
          <div data-shared-border-cell="" className="flex min-w-0 flex-1 flex-col justify-center px-single py-1">
            {rendering.rendering}
            <progress className="w-full min-w-0" aria-label={rendering.rendering} max={Math.max(1, progress.total)} value={progress.completed} />
          </div>
          <button data-shared-border-cell="" type="button" className="min-h-6 min-w-6 max-w-[48%] px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-11 pointer-coarse:min-w-11" onClick={onCancel}>{rendering.cancel}</button>
        </SharedBorderRow>
      )}
      {switching && text && <SharedBorderRowCell role="status" className="shrink-0">{text.switching}</SharedBorderRowCell>}
    </SharedBorderRow>
  );
}
