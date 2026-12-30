import * as React from "../⚛️react-port/🟦️.ts";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { browserStoreRefusalV1, browserStoreTextV1, type BrowserEntryV1, type BrowserPersistenceV1 } from "../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { documentsHeldElsewhereV1 } from "../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { BROWSER_DOCUMENT_FILE_V1, type BrowserLibraryV1 } from "../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { openBrowserFileV1, saveBrowserFileV1, type FileKindV1 } from "../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { isPortableArchiveV1 } from "../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️magic/🟦️.ts";

export type DocumentLibraryWordV1 = keyof typeof schema.definitions.Words.const;
export function documentLibraryTextV1(locale: string, word: DocumentLibraryWordV1, values: Readonly<Record<string, string>> = {}): string {
  return localizedLabelTextV1(schema.definitions.Words.const[word], locale).replace(/\{(\w+)\}/gu, (found, key: string) => values[key] ?? found);
}

export type DocumentLibraryFilesV1 = Readonly<{
  save(name: string, bytes: Uint8Array, description: string): Promise<boolean>;
  open(description: string): Promise<Readonly<{ name: string; bytes: Uint8Array }> | null>;
}>;
const fileKind = (description: string): FileKindV1 => ({ description, mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
export const documentLibraryFilesV1: DocumentLibraryFilesV1 = {
  save: (name, bytes, description) => saveBrowserFileV1(window, name, bytes, fileKind(description)),
  open: (description) => openBrowserFileV1(window, [fileKind(description)]),
};

export type DocumentLibraryCommandV1 = "create" | "open-file";
export type DocumentLibraryPropsV1 = Readonly<{
  library: BrowserLibraryV1;
  locale: string;
  activeId: string | null;
  /** 🔒️ The documents another tab has open; they are not deleted from here. */
  heldElsewhere?(): Promise<ReadonlySet<string>>;
  open(entry: BrowserEntryV1, signal: AbortSignal): Promise<void>;
  create(signal: AbortSignal): Promise<void>;
  /** 📥️ Opens a picked document archive as a new document, the way the shell imports one. */
  openArchive(file: File): Promise<void>;
  files?: DocumentLibraryFilesV1;
  persistence?: BrowserPersistenceV1;
  command?: Readonly<{ kind: DocumentLibraryCommandV1; serial: number }>;
  renameRequest?: Readonly<{ key: string; serial: number }>;
  onClose?: () => void;
}>;

const ACTIONS = ["open", "rename", "duplicate", "save", "delete"] as const;
type Action = (typeof ACTIONS)[number];
type Failure = Readonly<{ word: DocumentLibraryWordV1; name: string; reason: string; id: string | null }>;

function thumbnailType(bytes: Uint8Array): string {
  return bytes[0] === 0x89 ? "image/png" : bytes[0] === 0xff ? "image/jpeg" : bytes[0] === 0x52 ? "image/webp" : "image/svg+xml";
}

function Thumbnail({ library, id }: Readonly<{ library: BrowserLibraryV1; id: string }>): React.ReactElement {
  const [address, setAddress] = React.useState<string | null>(null);
  React.useEffect(() => {
    let revision = 0, owned: string | null = null;
    const refresh = () => {
      const request = ++revision;
      void library.thumbnail(id).then((bytes) => {
        if (request !== revision) return;
        const next = bytes === null ? null : URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: thumbnailType(bytes) }));
        if (owned !== null) URL.revokeObjectURL(owned);
        owned = next;
        setAddress(next);
      }, () => undefined);
    };
    const stop = library.subscribe(change => { if (change.id === id) refresh(); });
    setAddress(null);
    refresh();
    return () => {
      revision++;
      stop();
      if (owned !== null) URL.revokeObjectURL(owned);
    };
  }, [library, id]);
  return <span data-shared-border-cell="" aria-hidden="true" className="flex min-h-12 w-16 max-w-[25%] shrink-0 items-center justify-center bg-muted/40" data-semio-document-thumbnail={address === null ? "none" : "image"}>
    {address === null ? null : <img src={address} alt="" className="max-h-12 max-w-full" />}
  </span>;
}

/** 📚️ The start view over the documents this browser keeps: a list that follows the library by itself, driven by keyboard or pointer.
 * @see ./🧬️schema/🔣️.json */
export function DocumentLibraryV1(props: DocumentLibraryPropsV1): React.ReactElement {
  const { library, locale, activeId, files = documentLibraryFilesV1, heldElsewhere = documentsHeldElsewhereV1 } = props;
  const [elsewhere, setElsewhere] = React.useState<ReadonlySet<string>>(new Set());
  const held = React.useRef(heldElsewhere);
  held.current = heldElsewhere;
  const askElsewhere = React.useCallback(async () => {
    const ids = await held.current().catch(() => new Set<string>());
    setElsewhere(ids);
    return ids;
  }, []);
  const text = (word: DocumentLibraryWordV1, values?: Readonly<Record<string, string>>) => documentLibraryTextV1(locale, word, values);
  const title = (entry: BrowserEntryV1) => entry.name || text("untitled");
  const [documents, setDocuments] = React.useState<Readonly<{ kept: readonly BrowserEntryV1[]; deleted: readonly BrowserEntryV1[] }> | null>(null);
  const [failure, setFailure] = React.useState<Failure | null>(null);
  const [unreadable, setUnreadable] = React.useState(false);
  const [current, setCurrent] = React.useState<string | null>(activeId);
  const [renaming, setRenaming] = React.useState<Readonly<{ id: string; value: string }> | null>(null);
  const [undo, setUndo] = React.useState<BrowserEntryV1 | null>(null);
  const [trash, setTrash] = React.useState(false);
  const [purging, setPurging] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const id = React.useId();
  const root = React.useRef<HTMLElement | null>(null);
  const request = React.useRef<AbortController | null>(null);
  const focus = React.useRef<string | null>(null);
  const generation = React.useRef(0);
  const reload = React.useCallback(async () => {
    const turn = ++generation.current;
    try {
      const [kept, deleted] = await Promise.all([library.list(), library.list({ deleted: true })]);
      if (turn !== generation.current) return;
      setDocuments({ kept, deleted });
      setUnreadable(false);
      void askElsewhere();
    } catch {
      if (turn === generation.current) setUnreadable(true);
    }
  }, [library]);
  React.useEffect(() => {
    void reload();
    const stop = library.subscribe(() => void reload()), again = () => void askElsewhere();
    window.addEventListener("focus", again);
    return () => { generation.current += 1; stop(); window.removeEventListener("focus", again); request.current?.abort(); };
  }, [library, reload]);
  const target = (key: string) => [...(root.current?.querySelectorAll<HTMLElement>("[data-semio-focus]") ?? [])].find((element) => element.dataset.semioFocus === key);
  const rows = documents?.kept ?? [];
  const renamed = React.useRef<number | null>(null);
  React.useEffect(() => {
    const request = props.renameRequest;
    if (request === undefined || renamed.current === request.serial) return;
    const entry = documents?.kept.find(row => row.id === request.key);
    if (entry === undefined) return;
    renamed.current = request.serial;
    focus.current = "name";
    setCurrent(entry.id);
    setRenaming({ id: entry.id, value: entry.name });
  }, [documents, props.renameRequest]);
  const tabbed = rows.some((entry) => entry.id === current) ? current : rows[0]?.id ?? null;
  React.useLayoutEffect(() => {
    const wanted = focus.current;
    if (wanted === null) return;
    const element = target(wanted);
    if (element === undefined) return;
    focus.current = null;
    element.focus();
    if (element instanceof HTMLInputElement) element.select();
  });
  const loaded = documents !== null;
  React.useLayoutEffect(() => {
    if (loaded && !root.current?.contains(document.activeElement)) (root.current?.querySelector<HTMLElement>('[data-semio-action="open"][tabindex="0"]') ?? root.current?.querySelector<HTMLElement>('[data-semio-action="create"]'))?.focus();
  }, [loaded]);
  const fail = (word: DocumentLibraryWordV1, error: unknown, entry: BrowserEntryV1 | null) => (console.warn(`[os-shell] library.failed: ${word} refused`, error), setFailure({ word, name: entry ? title(entry) : "", reason: browserStoreRefusalV1(error), id: entry?.id ?? null }));
  const run = async (word: DocumentLibraryWordV1, entry: BrowserEntryV1 | null, task: (signal: AbortSignal) => Promise<void>) => {
    if (request.current !== null) return;
    const controller = new AbortController();
    request.current = controller;
    setBusy(true);
    setFailure(null);
    try { await task(controller.signal); }
    catch (error) { if (!controller.signal.aborted) fail(word, error, entry); }
    finally { request.current = null; setBusy(false); }
  };
  const create = () => run("failedCreate", null, (signal) => props.create(signal));
  const openFile = () => run("failedFile", null, async (signal) => {
    const picked = await files.open(text("fileKind"));
    if (picked === null) return;
    if (isPortableArchiveV1(picked.bytes)) return props.openArchive(new File([picked.bytes as BlobPart], picked.name));
    const id = await library.open(picked.bytes);
    const entry = (await library.list()).find((row) => row.id === id);
    if (entry !== undefined && !signal.aborted) await props.open(entry, signal);
  });
  const serial = props.command?.serial;
  React.useEffect(() => {
    const kind = props.command?.kind;
    if (kind === undefined) return;
    const due = setTimeout(() => void (kind === "create" ? create() : openFile()));
    return () => clearTimeout(due);
  }, [serial]);
  const save = (entry: BrowserEntryV1) => run("failedSave", entry, async () => { await files.save(title(entry), await library.file(entry.id), text("fileKind")); });
  const change = (entry: BrowserEntryV1, task: () => Promise<void>) => run("failedChange", entry, async () => { await task(); await reload(); });
  const rename = (entry: BrowserEntryV1, value: string | null) => {
    setRenaming(null);
    focus.current = `rename:${entry.id}`;
    if (value !== null && value.trim() !== entry.name) void change(entry, () => library.rename(entry.id, value));
  };
  const duplicate = (entry: BrowserEntryV1) => change(entry, async () => {
    const copy = await library.duplicate(entry.id, text("copy", { name: title(entry) }).slice(0, 256));
    setCurrent(copy);
    focus.current = `open:${copy}`;
  });
  const remove = (entry: BrowserEntryV1) => entry.id === activeId ? undefined : change(entry, async () => {
    const at = rows.findIndex((row) => row.id === entry.id);
    if ((await askElsewhere()).has(entry.id)) return void setFailure({ word: "failedOpenElsewhere", name: title(entry), reason: "", id: null });
    await library.remove(entry.id);
    setCurrent(rows[at + 1]?.id ?? rows[at - 1]?.id ?? null);
    setUndo(entry);
    focus.current = "undo";
  });
  const restore = (entry: BrowserEntryV1) => change(entry, async () => {
    await library.restore(entry.id);
    setUndo(null);
    setCurrent(entry.id);
    focus.current = `open:${entry.id}`;
  });
  const purge = (entry: BrowserEntryV1) => change(entry, async () => {
    if ((await askElsewhere()).has(entry.id)) return void setFailure({ word: "failedOpenElsewhere", name: title(entry), reason: "", id: null });
    await library.purge(entry.id);
    setPurging(null);
    setUndo((held) => (held?.id === entry.id ? null : held));
    focus.current = "trash";
  });
  const rowKey = (event: React.KeyboardEvent<HTMLElement>, entry: BrowserEntryV1, index: number) => {
    if (event.defaultPrevented || event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const action = (event.target as HTMLElement).dataset.semioAction as Action | undefined;
    if (action === undefined) return;
    const column = ACTIONS.indexOf(action);
    const row = event.key === "ArrowDown" ? index + 1 : event.key === "ArrowUp" ? index - 1 : event.key === "Home" ? 0 : event.key === "End" ? rows.length - 1 : null;
    const across = event.key === "ArrowRight" ? column + 1 : event.key === "ArrowLeft" ? column - 1 : null;
    if (row !== null || across !== null) {
      event.preventDefault();
      const id = row === null ? entry.id : rows[Math.max(0, Math.min(rows.length - 1, row))]!.id;
      const last = ACTIONS.length - (id === activeId ? 2 : 1);
      const next = ACTIONS[Math.max(0, Math.min(last, across ?? column))]!;
      setCurrent(id);
      target(`${next}:${id}`)?.focus();
    } else if (event.key === "F2") {
      event.preventDefault();
      focus.current = "name";
      setRenaming({ id: entry.id, value: entry.name });
    } else if (event.key === "Delete") {
      event.preventDefault();
      void remove(entry);
    }
  };
  const viewKey = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.defaultPrevented) event.stopPropagation();
    if (event.key !== "Escape" || event.defaultPrevented || event.nativeEvent.isComposing) return;
    if (purging === null && !props.onClose) return;
    event.preventDefault();
    event.stopPropagation();
    if (purging !== null) {
      focus.current = `purge:${purging}`;
      setPurging(null);
    } else props.onClose?.();
  };
  const actionClass = "min-h-[24px] min-w-0 grow px-single py-single hover:bg-muted/40 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]";
  const button = (key: string, label: string, onClick: () => void, more: Readonly<Record<string, string | number | boolean | undefined>> = {}) => (
    <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} data-semio-focus={key} onClick={onClick} {...more}>{label}</button>
  );
  const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });
  const reasonText = (reason: string) => reason === "quota" ? text("quota") : reason === "unavailable" || reason === "newer" || reason === "outdated" ? localizedLabelTextV1({ en: browserStoreTextV1("en", reason), de: browserStoreTextV1("de", reason) }, locale) : "";
  const failed = failure === null ? null : rows.find((entry) => entry.id === failure.id) ?? null;
  return <section ref={root} aria-labelledby={id} data-semio-document-library="" onKeyDown={viewKey} className="pointer-events-auto flex h-full min-h-0 min-w-0 w-full flex-col bg-background text-sm text-foreground [overflow-wrap:anywhere]">
    <SharedBorderRow wrap edges={["bottom"]} scrollable={{ frameClassName: "max-h-[40%] shrink-0" }}>
      {button("create", text("create"), () => void create(), { "data-semio-action": "create", disabled: busy })}
      {button("open-file", text("openFile"), () => void openFile(), { disabled: busy })}
      {props.onClose === undefined ? null : button("close", text("close"), props.onClose)}
    </SharedBorderRow>
    <div data-slot="document-library-scroll" className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
    <header className="px-single py-single">
    <h2 id={id} className="text-base font-semibold">{text("title")}</h2>
    <p className="text-muted-foreground">{text("explanation")}</p>
    {props.persistence === "evictable" ? <p role="note">{localizedLabelTextV1({ en: browserStoreTextV1("en", "evictable"), de: browserStoreTextV1("de", "evictable") }, locale)}</p> : null}
    </header>
    {busy ? <div><p role="status" aria-busy="true">{text("working")}</p>{button("cancel", text("cancel"), () => request.current?.abort())}</div> : null}
    {failure === null ? null : <div role="alert" className="text-destructive">
      <p>{[text(failure.word, { name: failure.name }), reasonText(failure.reason)].filter(Boolean).join(" ")}</p>
      {failed === null || failure.word === "failedSave" ? null : button("failure-save", text("saveOf", { name: title(failed) }), () => void save(failed))}
      {button("dismiss", text("dismiss"), () => setFailure(null))}
    </div>}
    {unreadable ? <p role="alert" className="text-destructive">{text("failedList")}</p> : null}
    <div role="status" aria-live="polite">
      {undo === null ? null : <p>{text("deleted", { name: title(undo) })} {button("undo", text("undo"), () => void restore(undo))}</p>}
    </div>
    {documents === null ? unreadable ? null : <p role="status">{text("loading")}</p> : rows.length === 0 ? <p>{text("empty")}</p> : <>
      <p id={`${id}-keys`} className="px-single py-single text-muted-foreground">{text("keys")}</p>
      <SharedBorderRow as="ul" orientation="vertical" edges={["top", "bottom"]} aria-labelledby={id} aria-describedby={`${id}-keys`}>
        {rows.map((entry, index) => {
          const name = title(entry), tabIndex = entry.id === tabbed ? 0 : -1;
          const act = (action: Action, label: string, accessible: string, onClick: () => void) => button(`${action}:${entry.id}`, label, onClick, { "data-semio-action": action, "aria-label": accessible, tabIndex, disabled: busy && action === "open" ? true : undefined });
          return <SharedBorderRow as="li" framed={false} wrap data-shared-border-cell="" key={entry.id} data-semio-document-id={entry.id} onFocus={() => setCurrent(entry.id)} onKeyDown={(event) => rowKey(event, entry, index)}>
            <Thumbnail library={library} id={entry.id} />
            <div data-shared-border-cell="" className="flex min-w-0 flex-[1_1_min(16rem,70%)] flex-col">
              {renaming?.id === entry.id
                ? <SharedBorderRow as="form" framed={false} wrap onSubmit={(event) => { event.preventDefault(); rename(entry, renaming.value); }}>
                  <input type="text" aria-label={text("name")} data-semio-focus="name" maxLength={256} data-shared-border-cell="" className="min-h-[24px] min-w-0 flex-1 basis-32 bg-muted/40 px-single py-single pointer-coarse:min-h-[44px]" value={renaming.value}
                    onChange={(event) => setRenaming({ id: entry.id, value: event.currentTarget.value })}
                    onKeyDown={(event) => { event.stopPropagation(); if (event.key === "Escape") { event.preventDefault(); rename(entry, null); } }} />
                  <button type="submit" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass}>{text("confirm")}</button>
                  {button("rename-cancel", text("cancel"), () => rename(entry, null))}
                </SharedBorderRow>
                : <button type="button" {...sharedBorderlessBoxProps} className={`${actionClass} text-left font-medium`} data-semio-focus={`open:${entry.id}`} data-semio-action="open" tabIndex={tabIndex} disabled={busy} aria-label={text("open", { name })} aria-current={entry.id === activeId ? "true" : undefined} onClick={() => void run("failedOpen", entry, (signal) => props.open(entry, signal))}>{name}</button>}
              <span className="px-single text-muted-foreground"><time dateTime={new Date(entry.changedAt).toISOString()}>{text("changed", { date: date.format(entry.changedAt) })}</time>{entry.id === activeId ? ` · ${text("current")}` : elsewhere.has(entry.id) ? ` · ${text("openElsewhere")}` : ""}</span>
            </div>
            <SharedBorderRow framed={false} wrap data-shared-border-cell="" className="grow">
              {act("rename", text("rename"), text("renameOf", { name }), () => { focus.current = "name"; setRenaming({ id: entry.id, value: entry.name }); })}
              {act("duplicate", text("duplicate"), text("duplicateOf", { name }), () => void duplicate(entry))}
              {act("save", text("save"), text("saveOf", { name }), () => void save(entry))}
              {entry.id === activeId ? null : act("delete", text("delete"), text("deleteOf", { name }), () => void remove(entry))}
            </SharedBorderRow>
          </SharedBorderRow>;
        })}
      </SharedBorderRow>
    </>}
    {documents === null || documents.deleted.length === 0 ? null : <div>
      <SharedBorderRow framed={false}>{button("trash", text("trash", { count: String(documents.deleted.length) }), () => setTrash(!trash), { "aria-expanded": trash, "aria-controls": trash ? `${id}-trash` : undefined })}</SharedBorderRow>
      {trash ? <SharedBorderRow as="ul" id={`${id}-trash`} orientation="vertical" edges={["top", "bottom"]}>{documents.deleted.map((entry) => <SharedBorderRow as="li" framed={false} wrap data-shared-border-cell="" key={entry.id} data-semio-deleted-id={entry.id}>
        {purging === entry.id
          ? <SharedBorderRow as="span" framed={false} wrap data-shared-border-cell="" role="alertdialog" aria-label={text("purgeQuestion", { name: title(entry) })} className="w-full">
            <span data-shared-border-cell="" className="min-w-0 grow px-single py-single">{text("purgeQuestion", { name: title(entry) })}</span>
            {button(`purge-confirm:${entry.id}`, text("purge"), () => void purge(entry))}
            {button("keep", text("keep"), () => { focus.current = `purge:${entry.id}`; setPurging(null); })}
          </SharedBorderRow>
          : <>
            <span data-shared-border-cell="" className="min-w-0 grow px-single py-single">{title(entry)}</span>
            {button(`restore:${entry.id}`, text("restore"), () => void restore(entry), { "aria-label": text("restoreOf", { name: title(entry) }) })}
            {button(`purge:${entry.id}`, text("purge"), () => { focus.current = "keep"; setPurging(entry.id); }, { "aria-label": text("purgeOf", { name: title(entry) }) })}
          </>}
      </SharedBorderRow>)}</SharedBorderRow> : null}
    </div>}
    </div>
  </section>;
}
