/** 🗃️ The band of a shell without a server: how the open document is saved, and the documents this browser keeps for this editor. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { browserDocumentKeyV1, type BrowserDocumentListingV1, type BrowserFolderV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { downloadMediaExportBytes } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DOCUMENT_ARCHIVE_MEDIA_TYPE, documentArchiveFileNameV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { browserBackupIsLiveV1, browserDocumentStateV1, browserWouldLoseV1, BROWSER_DOCUMENT_LABELS_V1, BROWSER_DOCUMENT_STATE_TEXT_V1, type BrowserDocumentStateV1 } from "./🟦️.ts";
import { confirmUnloadV1 } from "../🚪️close-guard/🟦️.tsx";

const PENDING_REMOVAL_KEY = "semio.browser-documents.remove";
const UNOPENED_AFTER_MS = 15_000;

type OpenBrowserDocument = Readonly<{ documentId: string; clientInstanceId: string; status: ArtifactSyncStatus | null }> | null;

/** 🚦️ The state of the document on screen: the acknowledged save, whether this tab writes it, whether the program really holds it and whether the browser stores anything at all. */
export function useBrowserDocumentStateV1(folder: BrowserFolderV1 | null, path: string | null, open: OpenBrowserDocument, programDocumentId: () => Promise<string | null>): BrowserDocumentStateV1 {
  const [writer, setWriter] = React.useState<boolean | null>(null);
  const [unopened, setUnopened] = React.useState(false);
  const [available, setAvailable] = React.useState(true);
  const openId = open?.documentId ?? null;
  const heldDocument = React.useRef(programDocumentId);
  heldDocument.current = programDocumentId;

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
    let since: number | null = null;
    const timer = setInterval(() => {
      void heldDocument.current().then((held) => {
        if (held === openId) since = null;
        else since ??= Date.now();
        setUnopened(since !== null && Date.now() - since >= UNOPENED_AFTER_MS);
      }, () => {});
    }, UNOPENED_AFTER_MS / 5);
    return () => clearInterval(timer);
  }, [openId]);

  return browserDocumentStateV1({ available: folder !== null && available, attached: open !== null, status: open?.status ?? null, writer, unopened });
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
    void folder.remove(pending).then((removed) => (removed ? refresh() : setNotice({ kind: "held", name: "" })), () => setNotice({ kind: "unavailable" }));
  }, [folder, refresh]);

  const askToPersist = React.useCallback(() => {
    void globalThis.navigator?.storage?.persist?.().then(setPersisted, () => setPersisted(false));
  }, []);
  React.useEffect(() => {
    if (state === "saved" && ++saves.current === 1) askToPersist();
  }, [state, askToPersist]);

  const nameOf = (document: BrowserDocumentListingV1) => document.name ?? text(labels.unnamed, { date: new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(document.savedAtMs) });
  const current = documents.find((document) => document.documentId === openId);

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
  const create = () => {
    for (const document of documents) onForget(document.documentId);
    if (openId !== null) onForget(openId);
    reload();
  };
  const remove = async (document: BrowserDocumentListingV1) => {
    setEditing(null);
    onForget(document.documentId);
    if (document.documentId === openId) {
      globalThis.sessionStorage.setItem(PENDING_REMOVAL_KEY, document.key);
      return reload();
    }
    if (folder !== null && !(await folder.remove(document.key))) setNotice({ kind: "held", name: nameOf(document) });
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

  if (openId === null && documents.length === 0 && usable) return null;
  return (
    <SharedBorderRow as="section" orientation="vertical" aria-label={text(labels.region)} data-semio-browser-documents={state} className="pointer-events-auto max-h-[40vh] w-full shrink-0 overflow-y-auto text-sm">
      <div className="flex flex-wrap items-center gap-double px-double">
        <span role="status" aria-live="polite" className="min-w-0 flex-1">{text(BROWSER_DOCUMENT_STATE_TEXT_V1[state])}</span>
        {!usable ? null : <button {...sharedBorderlessBoxProps} type="button" className="px-single py-single hover:text-foreground" data-semio-browser-document-action="list" aria-expanded={expanded} onClick={() => { setExpanded(!expanded); setNotice(null); if (!expanded) askToPersist(); }}>
          {text(labels.list, { count: documents.length })}
        </button>}
        {action(text(labels.create), () => unlessLost(create), "new")}
        {action(text(labels.backup), () => void backup(current), "backup")}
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
                  {action(text(labels.open), () => unlessLost(() => onOpen(document.documentId)), "open", `${text(labels.open)}: ${nameOf(document)}`, document.documentId === openId)}
                  {action(text(labels.rename), () => setEditing({ key: document.key, action: "rename", name: nameOf(document) }), "rename", `${text(labels.rename)}: ${nameOf(document)}`)}
                  {action(text(labels.backup), () => void backup(document), "download", `${text(labels.backup)}: ${nameOf(document)}`)}
                  {action(text(labels.remove), () => setEditing({ key: document.key, action: "remove", name: nameOf(document) }), "delete", `${text(labels.remove)}: ${nameOf(document)}`)}
                </>
              )}
            </li>
          ))}
        </ul>
      )}
      {persisted === false ? <p className="px-double text-muted-foreground">{text(labels.evictable)}</p> : null}
    </SharedBorderRow>
  );
}
