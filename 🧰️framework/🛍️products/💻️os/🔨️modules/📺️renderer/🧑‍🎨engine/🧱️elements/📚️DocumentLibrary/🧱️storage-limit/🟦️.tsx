/** 🚧️ What a person is told once the open document can no longer be stored, and the ways to keep the work. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { storageLimitTextV1, storageLimitV1 } from "./🟦️.ts";

/** 🪧️ The status cell and, once, the panel that explains it; leaving the page asks first from then on. */
export function StorageLimitNoticeV1({ locale, children, onSaveStored }: Readonly<{ locale: string; children: React.ReactElement; onSaveStored?: () => Promise<boolean> }>): React.ReactElement {
  const state = React.useSyncExternalStore(storageLimitV1.subscribe, storageLimitV1.snapshot, storageLimitV1.snapshot);
  const messageId = React.useId();
  const [cleanup, setCleanup] = React.useState<"idle" | "busy" | "failed">("idle");
  const [saving, setSaving] = React.useState(false);
  const [saveNotice, setSaveNotice] = React.useState<"saveStoredPartial" | "saveStoredFailed">();
  const savingRef = React.useRef(false);
  const inFlight = React.useRef(false);
  const leaving = React.useRef((event: BeforeUnloadEvent) => { event.preventDefault(); event.returnValue = ""; });
  React.useEffect(() => {
    if (!state.reached) return;
    const ask = leaving.current;
    window.addEventListener("beforeunload", ask);
    return () => window.removeEventListener("beforeunload", ask);
  }, [state.reached]);
  if (!state.reached && !state.lost) return children;
  const busy = cleanup === "busy" || saving;
  const saveStored = async () => {
    if (!onSaveStored || savingRef.current || inFlight.current) return;
    savingRef.current = true;
    setSaving(true);
    setSaveNotice(undefined);
    try { if (!await onSaveStored()) setSaveNotice("saveStoredPartial"); }
    catch (error) { if ((error as { name?: string } | null)?.name !== "AbortError") setSaveNotice("saveStoredFailed"); }
    finally { savingRef.current = false; setSaving(false); }
  };
  const discard = async () => {
    if (inFlight.current || savingRef.current || (state.reached && !window.confirm(storageLimitTextV1(locale, "revertAsk")))) return;
    inFlight.current = true;
    setCleanup("busy");
    try {
      if (state.reached) {
        await storageLimitV1.forgetUnstored();
        window.removeEventListener("beforeunload", leaving.current);
        window.location.reload();
      } else {
        await storageLimitV1.seen();
      }
      setCleanup("idle");
    } catch {
      setCleanup("failed");
    } finally {
      inFlight.current = false;
    }
  };
  const action = (label: string, run: () => void, name: string) => (
    <button data-shared-border-cell="" type="button" className="min-h-6 min-w-0 max-w-full flex-auto px-single py-1 [overflow-wrap:anywhere] pointer-coarse:min-h-11" disabled={busy} data-semio-storage-limit-action={name} onClick={run}>{label}</button>
  );
  return <>
    {state.reached ? <div role="status" aria-live="polite" data-semio-save-state="beyond-limit" className="min-w-0 overflow-x-auto whitespace-nowrap px-single text-xs text-destructive">{storageLimitTextV1(locale, "status")}</div> : children}
    {state.reached && state.explained ? null : (
      <div role="alertdialog" aria-modal="false" aria-labelledby={messageId} aria-busy={busy}
        data-semio-storage-limit={state.reached ? "" : undefined} data-semio-storage-lost={state.reached ? undefined : ""}
        className="fixed left-1/2 top-1/2 z-50 flex max-h-[90dvh] w-[min(32rem,90vw)] -translate-x-1/2 -translate-y-1/2 flex-col bg-background text-sm">
        <SharedBorderRow data-slot="storage-limit-actions" orientation="vertical" scrollable={{ frameClassName: "max-h-[90dvh]" }}>
          <p data-shared-border-cell="" id={messageId} className="shrink-0 px-single py-1 [overflow-wrap:anywhere]">{storageLimitTextV1(locale, state.reached ? "explanation" : "lost")}</p>
          {cleanup === "failed" && <p data-shared-border-cell="" role="alert" className="shrink-0 px-single py-1 text-destructive">{storageLimitTextV1(locale, "cleanupFailed")}</p>}
          {saveNotice && <p data-shared-border-cell="" role="alert" className="shrink-0 px-single py-1 text-destructive">{storageLimitTextV1(locale, saveNotice)}</p>}
          {state.reached ? <>
            <SharedBorderRow framed={false} wrap className="shrink-0">
              {action(storageLimitTextV1(locale, "exportSvg"), () => storageLimitV1.export("svg"), "svg")}
              {action(storageLimitTextV1(locale, "exportJson"), () => storageLimitV1.export("json"), "json")}
              {onSaveStored && action(storageLimitTextV1(locale, "saveStored"), () => void saveStored(), "save-stored")}
            </SharedBorderRow>
            <SharedBorderRow framed={false} wrap className="shrink-0">
              {action(storageLimitTextV1(locale, "carryOn"), storageLimitV1.explained, "carry-on")}
              {action(storageLimitTextV1(locale, "revert"), discard, "revert")}
            </SharedBorderRow>
          </> : action(storageLimitTextV1(locale, "understood"), discard, "seen")}
        </SharedBorderRow>
      </div>
    )}
  </>;
}
