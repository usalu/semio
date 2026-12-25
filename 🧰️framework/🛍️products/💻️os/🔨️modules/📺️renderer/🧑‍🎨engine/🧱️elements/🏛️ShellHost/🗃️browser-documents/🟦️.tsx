/** 🗃️ The band of a shell without a server: how the open document is saved, and the documents this browser keeps for this editor. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { browserDocumentKeyV1, type BrowserDocumentListingV1, type BrowserFolderV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { downloadMediaExportBytes } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DOCUMENT_ARCHIVE_MEDIA_TYPE, documentArchiveFileNameV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { browserBackupIsLiveV1, browserDocumentStateV1, browserShownStateV1, browserWouldLoseV1, BROWSER_DOCUMENT_LABELS_V1, BROWSER_DOCUMENT_STATE_TEXT_V1, type BrowserDocumentStateV1 } from "./🟦️.ts";
import { confirmUnloadV1 } from "../🚪️close-guard/🟦️.tsx";

const PENDING_REMOVAL_KEY = "semio.browser-documents.remove";
/** ⏱️ How long the program may stand still, without a load step, before the saved document counts as not opened. */
const UNOPENED_AFTER_MS = 120_000;
const HELD_POLL_MS = { opening: 500, open: 3_000 } as const;
const CALM_STATES: ReadonlySet<BrowserDocumentStateV1> = new Set(["fresh", "starting", "saving", "saved", "follower"]);

type OpenBrowserDocument = Readonly<{ documentId: string; clientInstanceId: string; status: ArtifactSyncStatus | null }> | null;

/** 🚦️ The state of the document on screen: the acknowledged save, whether this tab writes it, whether the program really holds it and whether the browser stores anything at all. */
export function useBrowserDocumentStateV1(folder: BrowserFolderV1 | null, path: string | null, open: OpenBrowserDocument, programDocumentId: () => Promise<string | null>, startedOn: string | null, loadStep: () => number | null): BrowserDocumentStateV1 {
  const [writer, setWriter] = React.useState<boolean | null>(null);
  const [unopened, setUnopened] = React.useState(false);
  const [available, setAvailable] = React.useState(true);
  const [heldId, setHeldId] = React.useState<string | null>(null);
  const openId = open?.documentId ?? null;
  const heldDocument = React.useRef(programDocumentId);
  heldDocument.current = programDocumentId;
  const stepRead = React.useRef(loadStep);
  stepRead.current = loadStep;

  React.useEffect(() => {
    if (folder === null || path === null) return;
    void folder.list(path).then(() => setAvailable(true), () => setAvailable(false));
  }, [folder, path]);

  React.useEffect(() => {
    setWriter(null);
    if (folder === null || path === null || openId === null) return;
    const key = browserDocumentKeyV1(path, openId);
    return folder.observe((message) => {
      if (message.kind === "writer" && message.key === key && message.client === open?.clientInstanceId) setWriter(message.writer);
    });
  }, [folder, path, openId, open?.clientInstanceId]);

  React.useEffect(() => {
    setUnopened(false);
    if (openId === null) return;
    let since: number | null = Date.now(), step = stepRead.current(), reached = false, timer: ReturnType<typeof setTimeout> | undefined, live = true;
    const read = (): void => {
      timer = setTimeout(read, reached ? HELD_POLL_MS.open : HELD_POLL_MS.opening);
      const next = stepRead.current();
      if (next !== step && since !== null) since = Date.now();
      step = next;
      setUnopened(since !== null && Date.now() - since >= UNOPENED_AFTER_MS);
      void heldDocument.current().then((held) => {
        if (!live) return;
        if (held === openId) {
          since = null;
          reached = true;
          setHeldId(openId);
          setUnopened(false);
        } else since ??= Date.now();
      }, () => {});
    };
    read();
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [openId]);

  const followed = React.useRef(false);
  if (open !== null && writer !== null) followed.current = !writer;
  const opening = openId !== null && heldId !== openId && startedOn !== null && startedOn !== openId;
  return browserShownStateV1(browserDocumentStateV1({ available: folder !== null && available, attached: open !== null, status: open?.status ?? null, writer, unopened, opening }), false, open === null && followed.current);
}

export type BrowserDocumentsProps = Readonly<{
  folder: BrowserFolderV1 | null;
  path: string | null;
  appId: string;
  locale: string;
  state: BrowserDocumentStateV1;
  edited: boolean;
  openId: string | null;
  onOpen: (documentId: string) => void;
  onForget: (documentId: string) => void;
  onExport: () => void;
}>;

export function BrowserDocumentsV1({ folder, path, appId, locale, state, edited, openId, onOpen, onForget, onExport }: BrowserDocumentsProps): React.ReactElement | null {
  const [documents, setDocuments] = React.useState<readonly BrowserDocumentListingV1[]>([]);
  const [expanded, setExpanded] = React.useState(false);
  const [editing, setEditing] = React.useState<Readonly<{ key: string; action: "rename" | "remove"; name: string }> | null>(null);
  const [leaving, setLeaving] = React.useState<Readonly<{ proceed: () => void }> | null>(null);
  const [notice, setNotice] = React.useState<Readonly<{ kind: "held"; name: string } | { kind: "unavailable" }> | null>(null);
  const [persisted, setPersisted] = React.useState<boolean | null>(null);
  const saves = React.useRef(0);
  const text = (label: Readonly<Record<string, string>>, values: Readonly<Record<string, string | number>> = {}) => Object.entries(values).reduce((line, [key, value]) => line.replace(`{${key}}`, String(value)), localizedLabelTextV1(label, locale));
  const labels = BROWSER_DOCUMENT_LABELS_V1;
  const usable = state !== "unavailable";

  const refresh = React.useCallback(() => {
    if (folder === null || path === null) return;
    void folder.list(path).then(setDocuments, () => setNotice({ kind: "unavailable" }));
  }, [folder, path]);

  React.useEffect(() => folder?.observe((message) => {
    if (message.kind === "changed") refresh();
  }), [folder, refresh]);

  React.useEffect(() => {
    refresh();
  }, [refresh, openId, state]);

  React.useEffect(() => {
    const pending = globalThis.sessionStorage?.getItem(PENDING_REMOVAL_KEY);
    if (!pending || folder === null) return;
    globalThis.sessionStorage.removeItem(PENDING_REMOVAL_KEY);
    const { key, name } = JSON.parse(pending) as Readonly<{ key: string; name: string }>;
    void folder.remove(key).then((removed) => (removed ? refresh() : setNotice({ kind: "held", name })), () => setNotice({ kind: "unavailable" }));
  }, [folder, refresh]);

  const askToPersist = React.useCallback(() => {
    void globalThis.navigator?.storage?.persist?.().then(setPersisted, () => setPersisted(false));
  }, []);
  React.useEffect(() => {
    if (state === "saved" && ++saves.current === 1) askToPersist();
  }, [state, askToPersist]);

  const nameOf = (document: BrowserDocumentListingV1) => document.name ?? text(labels.unnamed, { date: new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(document.savedAtMs) });
  const current = documents.find((document) => document.documentId === openId);
  const last = documents.find((document) => document.documentId !== openId);
  const stored = current ?? (state === "unopened" || state === "diverged" ? last : undefined);

  const backup = async (document: BrowserDocumentListingV1 | undefined) => {
    if (document === undefined || folder === null || (document.documentId === openId && browserBackupIsLiveV1(state))) return onExport();
    const bytes = await folder.read(document.key);
    if (bytes) downloadMediaExportBytes(documentArchiveFileNameV1(appId, new Date(document.savedAtMs)), DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes);
  };
  const unlessLost = (proceed: () => void) => (browserWouldLoseV1(state, edited) ? setLeaving({ proceed }) : proceed());
  const reload = () => {
    confirmUnloadV1();
    globalThis.location.reload();
  };
  const open = (documentId: string) => {
    onOpen(documentId);
    reload();
  };
  const create = () => {
    for (const document of documents) onForget(document.documentId);
    if (openId !== null) onForget(openId);
    reload();
  };
  const remove = async (document: BrowserDocumentListingV1) => {
    setEditing(null);
    if (document.documentId === openId) {
      if (state === "follower" || state === "elsewhere") return setNotice({ kind: "held", name: nameOf(document) });
      onForget(document.documentId);
      globalThis.sessionStorage.setItem(PENDING_REMOVAL_KEY, JSON.stringify({ key: document.key, name: nameOf(document) }));
      return reload();
    }
    if (folder === null) return;
    if (await folder.remove(document.key)) onForget(document.documentId);
    else setNotice({ kind: "held", name: nameOf(document) });
    refresh();
  };
  const rename = async (key: string, name: string) => {
    setEditing(null);
    if (name.trim() === "" || folder === null) return;
    await folder.rename(key, name.trim());
    refresh();
  };

  const action = (label: string, onClick: () => void, data: string, ariaLabel?: string, disabled = false) => (
    <button {...sharedBorderlessBoxProps} type="button" className="px-single py-single hover:text-foreground disabled:opacity-50" data-semio-browser-document-action={data} aria-label={ariaLabel} disabled={disabled} onClick={onClick}>
      {label}
    </button>
  );

  if (openId === null && documents.length === 0 && usable && !edited) return null;
  return (
    <SharedBorderRow as="section" orientation="vertical" aria-label={text(labels.region)} data-semio-browser-documents={state} className="pointer-events-auto max-h-[40vh] w-full shrink-0 overflow-y-auto pe-[2rem] text-sm">
      <div className="flex flex-wrap items-center gap-double px-double">
        <span role="status" aria-live="polite" title={[text(BROWSER_DOCUMENT_STATE_TEXT_V1[state]), ...(persisted === false ? [text(labels.evictable)] : [])].join("\n")} className={`min-w-[8rem] flex-1 basis-0 ${CALM_STATES.has(state) ? "truncate" : ""}`}>{text(BROWSER_DOCUMENT_STATE_TEXT_V1[state])}</span>
        {!usable ? null : <button {...sharedBorderlessBoxProps} type="button" className="px-single py-single hover:text-foreground" data-semio-browser-document-action="list" aria-expanded={expanded} onClick={() => { setExpanded(!expanded); setNotice(null); if (!expanded) askToPersist(); }}>
          {text(labels.list, { count: documents.length })}
        </button>}
        {state !== "unopened" ? null : action(text(labels.retry), () => unlessLost(reload), "retry")}
        {action(text(labels.create), () => unlessLost(create), "new")}
        {last === undefined || current !== undefined ? null : action(text(labels.reopen), () => unlessLost(() => open(last.documentId)), "reopen", `${text(labels.reopen)}: ${nameOf(last)}`)}
        {stored === undefined ? null : action(text(labels.forget), () => { setExpanded(true); setEditing({ key: stored.key, action: "remove", name: nameOf(stored) }); }, "forget")}
        {action(text(labels.backup), () => void backup(stored), "backup")}
      </div>
      {leaving === null ? null : (
        <div role="alertdialog" aria-label={text(labels.discard)} className="flex flex-wrap items-center gap-single px-double">
          <span className="flex-1">{text(labels.discard)}</span>
          {action(text(labels.proceed), () => { setLeaving(null); leaving.proceed(); }, "discard")}
          {action(text(labels.cancel), () => setLeaving(null), "cancel")}
        </div>
      )}
      {notice === null ? null : <p role="alert" className="px-double">{notice.kind === "held" ? text(labels.held, { name: notice.name }) : text(labels.unavailable)}</p>}
      {!expanded ? null : (
        <ul className="px-double">
          {documents.map((document) => (
            <li key={document.key} data-semio-browser-document={document.documentId} aria-current={document.documentId === openId ? "true" : undefined} className="flex flex-wrap items-center gap-single">
              {editing?.key === document.key && editing.action === "rename" ? (
                <form className="flex flex-1 items-center gap-single" onSubmit={(event) => { event.preventDefault(); void rename(document.key, editing.name); }}>
                  <input autoFocus aria-label={text(labels.name)} className="min-w-0 flex-1 bg-transparent" maxLength={120} value={editing.name} onChange={(event) => setEditing({ ...editing, name: event.target.value })} onKeyDown={(event) => { if (event.key === "Escape") setEditing(null); }} />
                  <button {...sharedBorderlessBoxProps} type="submit" className="px-single py-single" data-semio-browser-document-action="keep-name">{text(labels.keep)}</button>
                  {action(text(labels.cancel), () => setEditing(null), "cancel")}
                </form>
              ) : editing?.key === document.key ? (
                <div role="alertdialog" aria-label={text(labels.remove)} className="flex flex-1 flex-wrap items-center gap-single">
                  <span className="flex-1">{text(labels.confirm, { name: nameOf(document) })}</span>
                  {action(text(labels.remove), () => void remove(document), "confirm-delete")}
                  {action(text(labels.cancel), () => setEditing(null), "cancel")}
                </div>
              ) : (
                <>
                  <span className="min-w-0 flex-1 truncate">{nameOf(document)}{document.documentId === openId ? ` (${text(labels.current)})` : ""}</span>
                  {action(text(labels.open), () => unlessLost(() => open(document.documentId)), "open", `${text(labels.open)}: ${nameOf(document)}`, document.documentId === openId)}
                  {action(text(labels.rename), () => setEditing({ key: document.key, action: "rename", name: nameOf(document) }), "rename", `${text(labels.rename)}: ${nameOf(document)}`)}
                  {action(text(labels.backup), () => void backup(document), "download", `${text(labels.backup)}: ${nameOf(document)}`)}
                  {action(text(labels.remove), () => setEditing({ key: document.key, action: "remove", name: nameOf(document) }), "delete", `${text(labels.remove)}: ${nameOf(document)}`)}
                </>
              )}
            </li>
          ))}
        </ul>
      )}
    </SharedBorderRow>
  );
}

/** ⏳️ Covers the editor while the saved document is being opened: what it shows then is not that document. */
export function BrowserDocumentOpeningV1({ locale, progress, onCancel }: Readonly<{ locale: string; progress: Readonly<{ done: number; total: number }> | null; onCancel: () => void }>): React.ReactElement {
  const title = localizedLabelTextV1(BROWSER_DOCUMENT_STATE_TEXT_V1.opening, locale);
  return (
    <div role="alertdialog" aria-modal="true" aria-label={title} data-semio-browser-document-opening="" className="pointer-events-auto absolute inset-0 z-50 flex flex-col items-center justify-center gap-double bg-background p-double text-center text-sm">
      <p role="status" aria-live="polite">{title}</p>
      <progress aria-label={title} {...(progress === null || progress.total <= 0 ? {} : { value: progress.done, max: progress.total })} />
      <button {...sharedBorderlessBoxProps} autoFocus type="button" className="px-single py-single hover:text-foreground" data-semio-browser-document-action="cancel-opening" onClick={onCancel}>
        {localizedLabelTextV1(BROWSER_DOCUMENT_LABELS_V1.cancel, locale)}
      </button>
    </div>
  );
}
