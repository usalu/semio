import { Dialog, DialogContent, DialogOverlay, DialogPortal, SharedBorderRow, useShellScopeOptional } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { isUnsavedV1, saveFailureTextV1, type SavedStateV1 } from "../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";

export const CLOSE_GUARD_LABELS_V1 = {
  title: { en: "Unsaved changes", de: "Nicht gespeicherte Änderungen" },
  body: { en: "It is not confirmed that “{name}” is stored.", de: "Es ist nicht bestätigt, dass „{name}“ gespeichert ist." },
  keep: { en: "Stay here", de: "Hier bleiben" },
  tryAgain: { en: "Try again", de: "Erneut versuchen" },
  saveFile: { en: "Save as file", de: "Als Datei speichern" },
  discard: { en: "Discard and continue", de: "Verwerfen und fortfahren" },
  unsaved: { en: "Unsaved changes", de: "Nicht gespeicherte Änderungen" },
  retry: { en: "Retry saving", de: "Speichern wiederholen" },
  saving: { en: "Saving “{name}” before closing…", de: "„{name}“ wird vor dem Schließen gespeichert…" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;

/** 🗣️ One guard label in `locale`, with `{name}` filled; an unknown locale renders every language. */
export function closeGuardTextV1(key: keyof typeof CLOSE_GUARD_LABELS_V1, locale: string, name = ""): string {
  return localizedLabelTextV1(CLOSE_GUARD_LABELS_V1[key], locale).replaceAll("{name}", name);
}

/** 🚪️ Shown when the store has not confirmed a document that is about to be left: stay (the default, and what Escape does), try writing again, or save it as a file. Discarding is offered only once that file exists. */
export function DocumentCloseDialog(props: Readonly<{ name: string; locale: string; failure: Readonly<{ code: string }> | null; failureMessage?: string | null; saving?: boolean; onKeep(): void; onRetry(): void; onSaveFile(signal: AbortSignal): Promise<boolean>; onDiscard(): void }>): React.ReactElement | null {
  const scope = useShellScopeOptional();
  const [exportState, setExportState] = React.useState<{ owner: typeof props.onSaveFile; status: "pending" | "saved" | "failed" } | null>(null);
  const status = exportState?.owner === props.onSaveFile ? exportState.status : undefined;
  const flight = React.useRef<{ owner: typeof props.onSaveFile; abort: AbortController } | null>(null);
  const cancelExport = (): void => {
    const running = flight.current;
    flight.current = null;
    running?.abort.abort();
    setExportState(null);
  };
  React.useEffect(() => {
    const owner = props.onSaveFile;
    return () => { if (flight.current?.owner === owner) { flight.current.abort.abort(); flight.current = null; } };
  }, [props.onSaveFile]);
  const saveFile = async () => {
    if (flight.current !== null) return;
    const running = { owner: props.onSaveFile, abort: new AbortController() };
    flight.current = running;
    const attempt = { owner: props.onSaveFile, status: "pending" } as const;
    setExportState(attempt);
    let saved = false;
    try {
      saved = await attempt.owner(running.abort.signal);
    } catch {
      saved = false;
    }
    if (flight.current !== running) return;
    flight.current = null;
    setExportState(current => current === attempt ? { owner: attempt.owner, status: saved ? "saved" : "failed" } : current);
  };
  const keepRef = React.useRef<HTMLButtonElement>(null);
  const uid = React.useId();
  const titleId = `${uid}-title`;
  const bodyId = `${uid}-body`;
  React.useEffect(() => keepRef.current?.focus(), [props.onSaveFile, props.saving]);
  const portal = scope?.portalLayerRef.current;
  if (scope && !portal) return null;
  return (
    <Dialog open isolationRoot={scope?.rootRef.current ?? null} onOpenChange={open => { if (!open) { cancelExport(); props.onKeep(); } }}>
      <DialogPortal container={portal}>
        <DialogOverlay />
        <DialogContent
          data-glass-chip=""
          role="alertdialog"
          aria-labelledby={titleId}
          aria-describedby={bodyId}
          data-semio-close-guard=""
          data-shared-border-frame=""
          data-shared-border-edges="top right bottom left"
          showCloseButton={false}
          onOpenAutoFocus={event => { if (keepRef.current) { event.preventDefault(); keepRef.current.focus(); } }}
          onPointerDownOutside={event => event.preventDefault()}
          className="pointer-events-auto absolute left-1/2 top-1/2 z-50 flex max-h-full w-full max-w-md -translate-x-1/2 -translate-y-1/2 flex-col text-sm [overflow-wrap:anywhere]"
        >
          <div className="min-h-0 overflow-y-auto overscroll-contain">
            <div className="p-double">
              <p id={titleId} className="font-semibold">{closeGuardTextV1("title", props.locale)}</p>
              <p id={bodyId} aria-busy={props.saving === true}>
                {props.saving === true ? closeGuardTextV1("saving", props.locale, props.name) : closeGuardTextV1("body", props.locale, props.name)}
                {props.failure === null || props.saving === true ? null : ` ${saveFailureTextV1(props.failure, props.locale)}`}
              </p>
              {props.failureMessage == null || props.saving === true ? null : <p role="alert">{props.failureMessage}</p>}
            </div>
            <SharedBorderRow wrap edges={["top"]} className="shrink-0 [&>button]:basis-32 [&>button]:min-w-0 [&>button]:whitespace-normal">
              <button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="button" ref={keepRef} onClick={() => { cancelExport(); props.onKeep(); }}>{closeGuardTextV1(props.saving === true ? "cancel" : "keep", props.locale)}</button>
              {props.saving === true ? null : <button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="button" onClick={() => { cancelExport(); props.onRetry(); }}>{closeGuardTextV1("tryAgain", props.locale)}</button>}
              {props.saving === true ? null : <button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="button" disabled={status === "pending"} aria-busy={status === "pending"} onClick={saveFile}>{closeGuardTextV1("saveFile", props.locale)}</button>}
              {props.saving === true || status !== "saved" ? null : <button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="button" onClick={props.onDiscard}>{closeGuardTextV1("discard", props.locale)}</button>}
            </SharedBorderRow>
          </div>
        </DialogContent>
      </DialogPortal>
    </Dialog>
  );
}

/** 🔴️ The per-window unsaved marker, tied to the acknowledged save state and never to a text draft; a typed write failure is worded beside a retry. */
export function UnsavedMarker(props: Readonly<{ saved: SavedStateV1; locale: string; onRetry?: () => void }>): React.ReactElement | null {
  if (!isUnsavedV1(props.saved) || props.saved.kind !== "unsaved") return null;
  const failure = props.saved.failure;
  return (
    <>
      <span data-semio-unsaved-marker="" data-shared-border-cell="" role="status" aria-live="polite" className="inline-flex items-center whitespace-nowrap px-single text-xs">
        <span aria-hidden="true">●</span>
        <span className="sr-only">{closeGuardTextV1("unsaved", props.locale)}</span>
        {failure === null ? null : <span className="ps-single">{saveFailureTextV1(failure, props.locale)}</span>}
      </span>
      {failure !== null && props.onRetry ? (
        <button data-shared-border-cell="" type="button" className="min-h-medium whitespace-nowrap px-single text-xs underline" onClick={props.onRetry}>
          {closeGuardTextV1("retry", props.locale)}
        </button>
      ) : null}
    </>
  );
}

let unloadConfirmed = false;

/** ✅️ The person already agreed to leave in the shell's own dialog; the browser does not ask a second time. */
export function confirmUnloadV1(): void {
  unloadConfirmed = true;
}

/** 🔒️ Asks the browser to confirm leaving the page while any document holds edits the store never acknowledged. */
export function useBeforeUnloadGuardV1(unsaved: boolean): void {
  React.useEffect(() => {
    if (!unsaved) return undefined;
    const handler = (event: BeforeUnloadEvent): void => {
      if (unloadConfirmed) return;
      event.preventDefault();
      event.returnValue = "";
    };
    window.addEventListener("beforeunload", handler);
    return () => window.removeEventListener("beforeunload", handler);
  }, [unsaved]);
}

/** ⏱️ How long a person's close waits for the store to acknowledge before asking. */
export const DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1 = 10_000;

/** 🚪️ The close prompt the shell is showing: waiting for the save, or asking before a discard. */
export type ClosePromptV1 = Readonly<{ runtimeKey: string; name: string; phase: "saving" | "confirm"; failure: Readonly<{ code: string }> | null; onKeep(): void; onRetry(): void; onSaveFile(signal: AbortSignal): Promise<boolean>; onDiscard(): void }>;

export type UnsavedMarkerContextValueV1 = Readonly<{ saved: SavedStateV1; locale: string; onRetry?: () => void }>;

/** 🔴️ Carries the focused document's acknowledged saved state to every window header without threading it through each window builder. */
export const UnsavedMarkerContext = React.createContext<UnsavedMarkerContextValueV1>({ saved: { kind: "unknown" }, locale: "" });

/** 🔴️ The window-chrome unsaved marker of the focused document. */
export function CurrentDocumentUnsavedMarker(): React.ReactElement | null {
  const value = React.useContext(UnsavedMarkerContext);
  return <UnsavedMarker saved={value.saved} locale={value.locale} {...(value.onRetry === undefined ? {} : { onRetry: value.onRetry })} />;
}
