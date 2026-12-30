/** 🧭️ The chrome a pinned shell adds: the New, Open and Save bar with its shortcuts, and the invitation shown while the
 * document is still the blank one. @see ./🟦️.ts */
import { Button, type IconName, SharedBorderRow, Surface, UiKeybindingsProvider } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { useEffect, useRef, useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { keyboardEventMatchesChord } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { effectiveChordsV1 } from "../⌨️window-scope/🟦️.ts";
import { openedDocumentNameV1, subscribePageTitleV1 } from "../🏷️page-title/🟦️.ts";
import { DOCUMENT_ACTIONS_V1, documentSavesV1, documentShownV1, documentUseKeyV1, emptyDocumentTextV1, middleSplitNameV1, pendingDocumentReplacementV1, pinnedChromeLabelV1, answerDocumentReplacementV1, documentReplacementTextV1, subscribeDocumentSessionV1, unsavedEditsV1, untouchedDocumentV1, type DocumentActionV1 } from "./🟦️.ts";

export type DocumentVerbsV1 = Readonly<Record<DocumentActionV1["verb"], () => void>>;

/** ⌨️ Runs the document verbs on their chords, ahead of the browser's own Open and Save. */
export function useDocumentShortcutsV1(enabled: boolean, verbs: DocumentVerbsV1, overrides: Readonly<Record<string, string>>): void {
  const latest = useRef({ verbs, overrides });
  latest.current = { verbs, overrides };
  useEffect(() => {
    if (!enabled) return;
    const down = (event: KeyboardEvent): void => {
      const action = DOCUMENT_ACTIONS_V1.find((entry) => effectiveChordsV1(entry.keys, entry.id, latest.current.overrides).some((chord) => keyboardEventMatchesChord(event, chord)));
      if (action === undefined) return;
      event.preventDefault();
      if (!event.repeat) latest.current.verbs[action.verb]();
    };
    window.addEventListener("keydown", down, true);
    return () => window.removeEventListener("keydown", down, true);
  }, [enabled]);
}

/** 📛️ The document name in the header: shortened in the middle when narrow, shown in full on tap, and read out in full. */
export function DocumentName({ name }: Readonly<{ name: string }>): React.ReactElement {
  const [full, setFull] = useState(false);
  const { head, tail } = middleSplitNameV1(name);
  return (
    <button type="button" data-semio-document-name="" title={name} aria-label={name} aria-expanded={full} onClick={() => setFull((shown) => !shown)} onBlur={() => setFull(false)} onKeyDown={(event) => { if (event.key === "Escape") setFull(false); }} className="relative flex min-w-0 max-w-full border-0 bg-transparent p-0 text-sm font-medium text-element">
      <span aria-hidden="true" className="flex min-w-0">
        <span className="truncate">{head}</span>
        <span className="shrink-0 whitespace-pre">{tail}</span>
      </span>
      {full ? <span aria-hidden="true" className="ui-glass fixed left-0 right-0 top-[var(--navbar-band-height)] z-50 break-all border p-single text-left">{name}</span> : null}
    </button>
  );
}

/** 🗃️ On a small screen the list of stored documents folds into one line that opens it. */
export function FoldedDocuments({ folded, locale, children }: Readonly<{ folded: boolean; locale: string; children: React.ReactNode }>): React.ReactElement {
  if (!folded) return <>{children}</>;
  return (
    <details data-semio-folded-documents="" className="w-full text-sm">
      <summary className="cursor-pointer truncate px-double py-single">{pinnedChromeLabelV1("storedDocuments", locale)}</summary>
      <div className="max-h-[40vh] overflow-y-auto [&_[data-semio-recent-documents]]:flex-wrap [&_label]:flex-wrap [&_select]:max-w-full">{children}</div>
    </details>
  );
}

/** 🗂️ New, Open and Save, labelled, with their chords. */
export function DocumentActionBar({ verbs, locale, bindings, keyboard = true }: Readonly<{ verbs: DocumentVerbsV1; locale: string; bindings: ReadonlyMap<string, string>; keyboard?: boolean }>): React.ReactElement {
  const withDefaults = new Map(bindings);
  for (const action of DOCUMENT_ACTIONS_V1) if (keyboard && action.keys !== "" && !withDefaults.has(action.id)) withDefaults.set(action.id, action.keys);
  return (
    <UiKeybindingsProvider bindings={withDefaults}>
      <SharedBorderRow role="toolbar" aria-label={pinnedChromeLabelV1("toolbar", locale)} data-semio-document-actions="" framed={false} className="h-full max-w-full overflow-x-auto">
        {DOCUMENT_ACTIONS_V1.map((action) => (
          <Button key={action.id} id={action.id} type="button" variant="ghost" icon={action.icon as IconName} text={pinnedChromeLabelV1(action.verb, locale)} onClick={verbs[action.verb]} />
        ))}
      </SharedBorderRow>
    </UiKeybindingsProvider>
  );
}

const storedUse = (key: string): boolean => {
  try { return localStorage.getItem(key) !== null; } catch { return false; }
};

type DocumentSightProps = Readonly<{ app: Readonly<{ pluginId: string; appId: string }>; uncommittedEdits: number; canUndo: boolean }>;

/** 🫙️ The invitation over the blank document; it goes with the first edit, the first opened file or its own dismissal. */
export function EmptyDocumentState({ ready, app, uncommittedEdits, canUndo, extension, locale, documentKey, open, startBlank, starting }: DocumentSightProps & Readonly<{ ready: boolean; extension: string | null; locale: string; documentKey: string; open: () => void; startBlank: () => void; starting: boolean }>): React.ReactElement | null {
  const openedName = useSyncExternalStore(subscribePageTitleV1, () => openedDocumentNameV1(document), () => "");
  const key = documentUseKeyV1(app.pluginId, app.appId);
  const shown = useSyncExternalStore(subscribeDocumentSessionV1, () => documentShownV1(documentKey), () => false);
  const used = openedName !== "" || uncommittedEdits > 0 || canUndo;
  useEffect(() => {
    if (!used) return;
    try { localStorage.setItem(key, "1"); } catch {}
  }, [used, key]);
  if (starting) return <div className="pointer-events-none absolute inset-0 z-40 flex items-center justify-center" role="status" aria-live="polite" data-semio-blank-starting=""><Surface overlay level="dialog" fill="glass" className="border p-double text-sm">{pinnedChromeLabelV1("blankStarting", locale)}</Surface></div>;
  if (!ready || !untouchedDocumentV1({ shown, openedName, used: storedUse(key), uncommittedEdits, canUndo })) return null;
  return (
    <div className="pointer-events-none absolute inset-0 z-40 flex items-center justify-center p-double">
      <Surface overlay level="dialog" fill="glass" data-semio-empty-document="" role="region" aria-label={emptyDocumentTextV1(extension, locale)} className="pointer-events-auto flex max-w-full flex-col items-center gap-single border p-double text-center">
        <p className="text-sm font-medium">{emptyDocumentTextV1(extension, locale)}</p>
        <Button id="framework.document.empty.open" type="button" variant="outline" icon="folder-open" text={pinnedChromeLabelV1("emptyButton", locale)} onClick={open} />
        <Button id="framework.document.empty.dismiss" type="button" variant="ghost" icon="x" text={pinnedChromeLabelV1("emptyDismiss", locale)} onClick={startBlank} />
      </Surface>
    </div>
  );
}

/** 🔁️ Answers a requested document replacement, asking first when the open one has edits no file holds. */
export function DocumentReplacementQuestion({ entries, documentKey, locale, save, held = false }: Readonly<{ entries: Parameters<typeof unsavedEditsV1>[0]; documentKey: string; locale: string; save: () => void; held?: boolean }>): React.ReactElement | null {
  const replacement = useSyncExternalStore(subscribeDocumentSessionV1, pendingDocumentReplacementV1, () => null);
  const saves = useSyncExternalStore(subscribeDocumentSessionV1, documentSavesV1, () => 0);
  const saved = useRef({ documentKey, saves, seq: 0 });
  if (saved.current.documentKey !== documentKey) saved.current = { documentKey, saves, seq: 0 };
  if (saved.current.saves !== saves) saved.current = { documentKey, saves, seq: Math.max(0, ...Object.values(entries).map((entry) => entry.seq)) };
  const unsaved = held || unsavedEditsV1(entries, saved.current.seq) > 0;
  const keep = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (replacement === null) return;
    if (unsaved) return keep.current?.focus();
    answerDocumentReplacementV1(true);
  }, [replacement, unsaved]);
  if (replacement === null || !unsaved) return null;
  const text = documentReplacementTextV1(replacement, locale);
  return (
    <Surface overlay level="dialog" fill="glass" role="alertdialog" aria-modal="true" aria-label={pinnedChromeLabelV1("newTitle", locale)} data-semio-new-question="" onKeyDown={(event) => { if (event.key === "Escape") answerDocumentReplacementV1(false); }} className="pointer-events-auto fixed left-1/2 top-1/3 z-50 flex w-[28rem] max-w-[90vw] -translate-x-1/2 flex-col gap-double border p-double text-sm">
      <p className="font-semibold">{pinnedChromeLabelV1("newTitle", locale)}</p>
      <p>{text.body}</p>
      <SharedBorderRow className="w-fit max-w-full flex-wrap">
        <Button ref={keep} id="framework.document.new.keep" type="button" variant="outline" icon="x" text={pinnedChromeLabelV1("newKeep", locale)} onClick={() => answerDocumentReplacementV1(false)} />
        <Button id="framework.document.new.save" type="button" variant="outline" icon="save" text={pinnedChromeLabelV1("newSave", locale)} onClick={() => { answerDocumentReplacementV1(false); save(); }} />
        <Button id="framework.document.new.proceed" type="button" variant="outline" icon="plus" text={text.proceed} onClick={() => answerDocumentReplacementV1(true)} />
      </SharedBorderRow>
    </Surface>
  );
}
