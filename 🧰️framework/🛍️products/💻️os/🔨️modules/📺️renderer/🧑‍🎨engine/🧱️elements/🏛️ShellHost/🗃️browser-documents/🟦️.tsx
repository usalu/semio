/** 🗃️ The band of a shell without a server: how the open document is saved, and the documents this browser keeps for this editor. It is there from the first paint on, so nothing moves when saving starts; a narrow shell folds its actions into one menu, keeping it to one row. The open document is deleted after a reload, once nothing holds it. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { Button, Popover, PopoverContent, PopoverTrigger, SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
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
const CALM_STATES: ReadonlySet<BrowserDocumentStateV1> = new Set(["fresh", "starting", "saving", "saved"]);

type OpenBrowserDocument = Readonly<{ documentId: string; clientInstanceId: string; status: ArtifactSyncStatus | null }> | null;

/** 🚦️ The state of the document on screen: the acknowledged save, whether this tab writes it, whether the program really holds it and whether the browser stores anything at all. */
export function useBrowserDocumentStateV1(folder: BrowserFolderV1 | null, path: string | null, open: OpenBrowserDocument, programDocumentId: () => Promise<string | null>, startedOn: string | null, loadStep: () => number | null, program: string): BrowserDocumentStateV1 {
  const [authority, setAuthority] = React.useState<{ owner: string; writer: boolean } | null>(null);
  const followed = React.useRef(new Set<string>());
  const owner = JSON.stringify([program, path, open?.documentId, open?.clientInstanceId]);
  const writer = authority?.owner === owner ? authority.writer : null;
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
    let current = true;
    const finish = (available: boolean) => { if (current) setAvailable(available); };
    void folder.list(path).then(() => finish(true), () => finish(false));
    return () => { current = false; };
  }, [folder, path]);

  React.useEffect(() => {
    setAuthority(null);
    if (folder === null || path === null || openId === null) return;
    const key = browserDocumentKeyV1(path, openId);
    return folder.observe((message) => {
      if (message.kind !== "writer" || message.key !== key || message.client !== open?.clientInstanceId) return;
      if (message.writer) followed.current.delete(program);
      else followed.current.add(program);
      setAuthority({ owner, writer: message.writer });
    });
  }, [folder, path, openId, open?.clientInstanceId, owner, program]);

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
          setHeldId(owner);
          setUnopened(false);
        } else since ??= Date.now();
      }, () => {});
    };
    read();
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [openId, owner]);

  const opening = openId !== null && heldId !== owner && startedOn !== null && startedOn !== openId;
  return browserShownStateV1(browserDocumentStateV1({ available: folder !== null && available, attached: open !== null, status: open?.status ?? null, writer, unopened, opening }), null, open === null && followed.current.has(program));
}

export type BrowserDocumentsProps = Readonly<{
  folder: BrowserFolderV1 | null;
  path: string | null;
  appId: string;
  locale: string;
  state: BrowserDocumentStateV1;
  edited: boolean;
  compact?: boolean;
  openId: string | null;
  catalog?: Readonly<{ count: number; show: () => void }>;
  onOpen: (documentId: string) => boolean | void;
  onNew: () => void;
  onForget: (documentId: string) => void;
  onExport: () => void;
}>;

export function BrowserDocumentsV1(props: BrowserDocumentsProps): React.ReactElement {
  return <BrowserDocumentListV1 key={JSON.stringify([props.appId, props.path, props.openId])} {...props} />;
}

function BrowserDocumentListV1({ folder, path, appId, locale, state, edited, compact = false, openId, catalog, onOpen, onNew, onForget, onExport }: BrowserDocumentsProps): React.ReactElement {
  const [documents, setDocuments] = React.useState<readonly BrowserDocumentListingV1[]>([]);
  const [expanded, setExpanded] = React.useState(false);
  const [menu, setMenu] = React.useState(false);
  const bar = React.useRef<HTMLDivElement | null>(null);
  const [editing, setEditing] = React.useState<Readonly<{ key: string; action: "rename" | "remove"; name: string }> | null>(null);
  const [leaving, setLeaving] = React.useState<Readonly<{ proceed: () => void }> | null>(null);
  type Failure = "renameFailed" | "removeFailed" | "downloadFailed";
  const [notice, setNotice] = React.useState<Readonly<{ kind: "held"; name: string } | { kind: "unavailable" | Failure }> | null>(null);
  const pendingRemoval = JSON.stringify([PENDING_REMOVAL_KEY, appId, path]);
  const attempt = (kind: Failure, perform: () => Promise<void>) => {
    setNotice(null);
    void perform().catch(() => setNotice({ kind }));
  };
  const [persisted, setPersisted] = React.useState<boolean | null>(null);
  const saves = React.useRef(0);
  const text = (label: Readonly<Record<string, string>>, values: Readonly<Record<string, string | number>> = {}) => Object.entries(values).reduce((line, [key, value]) => line.replace(`{${key}}`, String(value)), localizedLabelTextV1(label, locale));
  const labels = BROWSER_DOCUMENT_LABELS_V1;
  const usable = state !== "unavailable";

  const revision = React.useRef(0);
  React.useLayoutEffect(() => () => { revision.current++; }, [folder, path]);

  const refresh = React.useCallback(() => {
    if (folder === null || path === null) return;
    const requested = ++revision.current;
    void folder.list(path).then(
      (rows) => { if (revision.current === requested) setDocuments(rows); },
      () => { if (revision.current === requested) setNotice({ kind: "unavailable" }); },
    );
  }, [folder, path]);

  React.useEffect(() => folder?.observe((message) => {
    if (message.kind === "changed") refresh();
  }), [folder, refresh]);

  React.useEffect(() => {
    refresh();
  }, [refresh, openId, state]);

  React.useEffect(() => {
    if (!folder || !path) return;
    try {
      const storage = globalThis.sessionStorage;
      const pending = storage?.getItem(pendingRemoval);
      if (!pending) return;
      storage.removeItem(pendingRemoval);
      const { key, name, documentId } = JSON.parse(pending);
      if (typeof documentId !== "string" || typeof name !== "string" || key !== browserDocumentKeyV1(path, documentId)) return;
      void folder.remove(key).then((removed) => (removed ? refresh() : setNotice({ kind: "held", name })), () => setNotice({ kind: "removeFailed" }));
    } catch {
      setNotice({ kind: "removeFailed" });
    }
  }, [folder, path, pendingRemoval, refresh]);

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
    if (!bytes) return setNotice({ kind: "downloadFailed" });
    downloadMediaExportBytes(documentArchiveFileNameV1(appId, new Date(document.savedAtMs)), DOCUMENT_ARCHIVE_MEDIA_TYPE, bytes);
  };
  const unlessLost = (proceed: () => void) => (browserWouldLoseV1(state, edited) ? setLeaving({ proceed }) : proceed());
  const reload = () => {
    confirmUnloadV1();
    globalThis.location.reload();
  };
  const open = (documentId: string) => {
    if (onOpen(documentId) !== true) reload();
  };
  const remove = async (document: BrowserDocumentListingV1) => {
    setEditing(null);
    if (document.documentId === openId) {
      if (state === "follower" || state === "elsewhere") return setNotice({ kind: "held", name: nameOf(document) });
      globalThis.sessionStorage.setItem(pendingRemoval, JSON.stringify({ key: document.key, name: nameOf(document), documentId: document.documentId }));
      onForget(document.documentId);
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

  const opener = React.useRef<{ parent: HTMLElement; action: string } | null>(null);
  const prompt = editing ?? leaving;
  React.useLayoutEffect(() => {
    if (prompt || !opener.current) return;
    const { parent, action } = opener.current;
    opener.current = null;
    parent.querySelector<HTMLButtonElement>(`[data-semio-browser-document-action="${action}"]`)?.focus();
  }, [prompt]);
  const dismiss = (event: React.KeyboardEvent) => {
    if (event.key !== "Escape" || event.defaultPrevented || event.nativeEvent.isComposing) return;
    event.preventDefault();
    event.stopPropagation();
    if (leaving) setLeaving(null);
    else setEditing(null);
  };
  const buttonClass = "min-h-[24px] min-w-0 max-w-full grow px-single py-single [overflow-wrap:anywhere] hover:text-foreground disabled:opacity-50 pointer-coarse:min-h-[44px]";
  const action = (label: string, onClick: () => void, data: string, ariaLabel?: string, disabled = false) => (
    <button data-shared-border-cell="" type="button" className={buttonClass} data-semio-browser-document-action={data} aria-label={ariaLabel} disabled={disabled} autoFocus={data === "cancel" && editing?.action !== "rename"} onClick={(event) => {
      const inMenu = event.currentTarget.closest("[data-semio-browser-document-menu]") !== null;
      const parent = inMenu ? bar.current : event.currentTarget.parentElement;
      if (parent && (data === "rename" || data === "delete" || data === "forget")) opener.current = { parent, action: inMenu ? "menu" : data };
      onClick();
    }}>
      {label}
    </button>
  );

  const barActions = (
    <>
      {!usable ? null : <button data-shared-border-cell="" type="button" className={buttonClass} data-semio-browser-document-action="list" aria-expanded={catalog === undefined ? expanded : undefined} aria-haspopup={catalog === undefined ? undefined : "dialog"} onClick={() => {
        setNotice(null);
        if (catalog === undefined) setExpanded(!expanded);
        else catalog.show();
        if (catalog !== undefined || !expanded) askToPersist();
      }}>
        {text(labels.list, { count: catalog?.count ?? documents.length })}
      </button>}
      {state !== "unopened" ? null : action(text(labels.retry), () => unlessLost(reload), "retry")}
      {action(text(labels.create), () => unlessLost(onNew), "new")}
      {last === undefined || current !== undefined ? null : action(text(labels.reopen), () => unlessLost(() => open(last.documentId)), "reopen", `${text(labels.reopen)}: ${nameOf(last)}`)}
      {stored === undefined ? null : action(text(labels.forget), () => { setExpanded(true); setEditing({ key: stored.key, action: "remove", name: nameOf(stored) }); }, "forget")}
      {action(text(labels.backup), () => attempt("downloadFailed", () => backup(stored)), "backup")}
    </>
  );
  return (
    <SharedBorderRow as="section" orientation="vertical" aria-label={text(labels.region)} data-semio-browser-documents={state} style={{ maxHeight: "40dvh" }} className="pointer-events-auto min-h-0 w-full shrink-0 overflow-y-auto overscroll-contain [overflow-wrap:anywhere] text-sm">
      <SharedBorderRow ref={bar} wrap={!compact} className="w-full shrink-0">
        <span data-shared-border-cell="" role="status" aria-live="polite" title={[text(BROWSER_DOCUMENT_STATE_TEXT_V1[state]), ...(persisted === false ? [text(labels.evictable)] : [])].join("\n")} className={`${compact ? "min-w-0" : "min-w-[min(100%,8rem)]"} flex-1 self-center px-single ${CALM_STATES.has(state) ? "truncate" : ""}`}>{text(BROWSER_DOCUMENT_STATE_TEXT_V1[state])}</span>
        {!compact ? barActions : (
          <Popover open={menu} onOpenChange={setMenu}>
            <PopoverTrigger asChild>
              <Button data-shared-border-cell="" type="button" variant="ghost" icon="more-horizontal" className="min-h-[44px] min-w-[44px] shrink-0" data-semio-browser-document-action="menu" aria-label={text(labels.menu)} title={text(labels.menu)} />
            </PopoverTrigger>
            <PopoverContent side="top" align="end" aria-label={text(labels.menu)} className="w-auto max-w-[90vw] p-0">
              <div data-semio-browser-document-menu="" className="flex flex-col items-stretch [&>button]:min-h-[44px] [&>button]:text-start" onClick={() => setMenu(false)}>{barActions}</div>
            </PopoverContent>
          </Popover>
        )}
      </SharedBorderRow>
      {leaving === null ? null : (
        <SharedBorderRow wrap onKeyDown={dismiss} role="alertdialog" aria-label={text(labels.discard)} className="w-full shrink-0">
          <span data-shared-border-cell="" className="min-w-0 basis-full px-single py-single">{text(labels.discard)}</span>
          {action(text(labels.proceed), () => { setLeaving(null); leaving.proceed(); }, "discard")}
          {action(text(labels.cancel), () => setLeaving(null), "cancel")}
        </SharedBorderRow>
      )}
      {notice === null ? null : <p data-shared-border-cell="" role="alert" className="px-double">{notice.kind === "held" ? text(labels.held, { name: notice.name }) : text(labels[notice.kind])}</p>}
      {!expanded ? null : (
        <SharedBorderRow as="ul" orientation="vertical" className="w-full shrink-0">
          {documents.map((document) => (
            <SharedBorderRow as="li" wrap key={document.key} data-semio-browser-document={document.documentId} aria-current={document.documentId === openId ? "true" : undefined} className="w-full shrink-0">
              {editing !== null && editing.key === document.key && editing.action === "rename" ? (
                <SharedBorderRow as="form" wrap onKeyDown={dismiss} className="w-full" onSubmit={(event) => { event.preventDefault(); attempt("renameFailed", () => rename(document.key, editing.name)); }}>
                  <input autoFocus aria-label={text(labels.name)} data-shared-border-cell="" className="min-h-[24px] min-w-[min(100%,9rem)] flex-1 bg-transparent px-single pointer-coarse:min-h-[44px]" maxLength={120} value={editing.name} onChange={(event) => setEditing({ ...editing, name: event.target.value })} />
                  <button data-shared-border-cell="" type="submit" className={buttonClass} data-semio-browser-document-action="keep-name">{text(labels.keep)}</button>
                  {action(text(labels.cancel), () => setEditing(null), "cancel")}
                </SharedBorderRow>
              ) : editing !== null && editing.key === document.key ? (
                <SharedBorderRow wrap onKeyDown={dismiss} role="alertdialog" aria-label={text(labels.remove)} className="w-full shrink-0">
                  <span data-shared-border-cell="" className="min-w-0 basis-full px-single py-single">{text(labels.confirm, { name: nameOf(document) })}</span>
                  {action(text(labels.remove), () => attempt("removeFailed", () => remove(document)), "confirm-delete")}
                  {action(text(labels.cancel), () => setEditing(null), "cancel")}
                </SharedBorderRow>
              ) : (
                <>
                  <span data-shared-border-cell="" title={nameOf(document)} className="min-w-[min(100%,10rem)] flex-1 self-center truncate px-single">{nameOf(document)}{document.documentId === openId ? ` (${text(labels.current)})` : ""}</span>
                  {action(text(labels.open), () => unlessLost(() => open(document.documentId)), "open", `${text(labels.open)}: ${nameOf(document)}`, document.documentId === openId)}
                  {action(text(labels.rename), () => setEditing({ key: document.key, action: "rename", name: nameOf(document) }), "rename", `${text(labels.rename)}: ${nameOf(document)}`)}
                  {action(text(labels.backup), () => attempt("downloadFailed", () => backup(document)), "download", `${text(labels.backup)}: ${nameOf(document)}`)}
                  {action(text(labels.remove), () => setEditing({ key: document.key, action: "remove", name: nameOf(document) }), "delete", `${text(labels.remove)}: ${nameOf(document)}`)}
                </>
              )}
            </SharedBorderRow>
          ))}
        </SharedBorderRow>
      )}
    </SharedBorderRow>
  );
}

/** ⏳️ Covers the editor while the saved document is being opened: what it shows then is not that document. */
export function BrowserDocumentOpeningV1({ locale, progress, onCancel }: Readonly<{ locale: string; progress: Readonly<{ done: number; total: number }> | null; onCancel: () => void }>): React.ReactElement {
  const title = localizedLabelTextV1(BROWSER_DOCUMENT_STATE_TEXT_V1.opening, locale);
  return (
    <div role="alertdialog" aria-modal="true" aria-label={title} data-semio-browser-document-opening="" className="pointer-events-auto absolute inset-0 z-50 flex flex-col items-center justify-center-safe overflow-y-auto overscroll-contain bg-background p-double text-center text-sm">
      <p role="status" aria-live="polite">{title}</p>
      <progress className="max-w-full" aria-label={title} {...(progress === null || progress.total <= 0 ? {} : { value: progress.done, max: progress.total })} />
      <button {...sharedBorderlessBoxProps} autoFocus type="button" className="min-h-[24px] max-w-full px-single py-single [overflow-wrap:anywhere] pointer-coarse:min-h-[44px] hover:text-foreground" data-semio-browser-document-action="cancel-opening" onClick={onCancel}>
        {localizedLabelTextV1(BROWSER_DOCUMENT_LABELS_V1.cancel, locale)}
      </button>
    </div>
  );
}
