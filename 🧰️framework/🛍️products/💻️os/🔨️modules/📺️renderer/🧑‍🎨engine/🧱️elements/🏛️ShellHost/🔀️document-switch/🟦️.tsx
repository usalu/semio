/** 🫥️ The cover over the old document while another one opens: opaque, so nothing of the canvas shows between its words, inert,
 * and with a way to cancel. */
import { useEditorCoverV1 } from "../../🚦️input-order/🪟️cover/🟦️.ts";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { DOCUMENT_SWITCH_CONTRACT_V1, type createOpeningStateV1, documentSwitchTextV1, type DocumentSwitchesV1 } from "./🟦️.ts";

function ShownCover({ locale, name, cancel, keys, late, signal }: Readonly<{ locale: string; name: string; cancel(): void; keys(event: KeyboardEvent): "pass" | "swallow"; late?: React.ReactNode; signal?: AbortSignal }>): React.ReactElement {
  const subscribe = React.useCallback((notify: () => void) => {
    signal?.addEventListener("abort", notify);
    return () => signal?.removeEventListener("abort", notify);
  }, [signal]);
  const cancelled = React.useSyncExternalStore(subscribe, () => signal?.aborted ?? false, () => false);
  const [slow, setSlow] = React.useState(false);
  const [explained, setExplained] = React.useState(false);
  React.useEffect(() => {
    const waiting = setTimeout(() => setExplained(true), DOCUMENT_SWITCH_CONTRACT_V1.explainAfterMs);
    return () => clearTimeout(waiting);
  }, []);
  React.useEffect(() => {
    const waiting = setTimeout(() => setSlow(true), DOCUMENT_SWITCH_CONTRACT_V1.slowLoadOfferMs);
    return () => clearTimeout(waiting);
  }, []);
  const cover = React.useRef<HTMLDivElement | null>(null);
  useEditorCoverV1(cover, true, cancel, keys);
  const text = documentSwitchTextV1(locale, cancelled ? "cancelling" : !explained ? "soon" : name === "" ? "loading" : "opening", name);
  return <div ref={cover} tabIndex={-1} data-editor-cover="" data-semio-document-switch="" className="absolute inset-0 z-40 flex min-h-0 min-w-0 cursor-progress flex-col overflow-y-auto overscroll-contain bg-background text-center">
    <SharedBorderRow orientation="vertical" className="m-auto max-h-full min-h-0 w-full max-w-sm shrink-0">
      <div data-shared-border-cell="" className="flex min-h-0 min-w-0 flex-col items-center overflow-y-auto overscroll-contain px-double py-single">
        <p role="status" aria-live="polite" className="max-w-full [overflow-wrap:anywhere]">{text}</p>
        <progress aria-label={text} className="max-w-full shrink-0" />
      </div>
      <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className="min-h-[24px] shrink-0 cursor-pointer px-single py-single text-sm hover:bg-muted/40 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]" data-semio-document-switch-cancel="" disabled={cancelled} onClick={cancel}>{documentSwitchTextV1(locale, "cancel")}</button>
      {slow && !cancelled && late}
    </SharedBorderRow>
  </div>;
}

/** 🪟️ Shows one cover for as long as a switch runs or an opening is not over; `covered` says another view already lies over the
 * old document. */
export function DocumentSwitchCoverV1({ locale, covered = false, switches, opening, late, giveUp }: Readonly<{ locale: string; covered?: boolean; switches: DocumentSwitchesV1; opening: ReturnType<typeof createOpeningStateV1>; late?: React.ReactNode; giveUp?(): void }>): React.ReactElement | null {
  const running = React.useSyncExternalStore(switches.subscribe, switches.current, switches.current);
  const open = React.useSyncExternalStore(opening.subscribe, opening.active, opening.active);
  const cancel = (): void => {
    if (running !== null) return running.cancel();
    opening.end();
    giveUp?.();
  };
  return (running === null && !open) || covered ? null : <ShownCover locale={locale} name={running?.name ?? ""} cancel={cancel} keys={opening.key} late={late} signal={running?.signal} />;
}
