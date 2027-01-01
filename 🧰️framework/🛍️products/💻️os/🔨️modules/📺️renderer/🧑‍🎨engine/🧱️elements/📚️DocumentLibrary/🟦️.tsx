import * as React from "../⚛️react-port/🟦️.ts";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { browserStoreRefusalV1, browserStoreTextV1, type BrowserEntryV1, type BrowserPersistenceV1 } from "../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { documentsHeldElsewhereV1, type BrowserTabV1 } from "../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { type BrowserLibraryV1 } from "../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { waitForBrowserFileV1 } from "../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { THUMBNAIL_POLICY_V1 } from "./🖼️thumbnail/🟦️.ts";
import { isPortableArchiveV1 } from "../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️magic/🟦️.ts";

export type DocumentLibraryWordV1 = keyof typeof schema.definitions.Words.const;
export function documentLibraryTextV1(locale: string, word: DocumentLibraryWordV1, values: Readonly<Record<string, string>> = {}): string {
  return localizedLabelTextV1(schema.definitions.Words.const[word], locale).replace(/\{(\w+)\}/gu, (found, key: string) => values[key] ?? found);
}

export { documentLibraryFilesV1 } from "./📄️files/🟦️.ts";
export type { DocumentLibraryFilesV1 } from "./📄️files/🟦️.ts";
import { documentLibraryFilesV1, type DocumentLibraryFilesV1 } from "./📄️files/🟦️.ts";

export type DocumentLibraryCommandV1 = "create" | "open-file";
export type DocumentLibraryPropsV1 = Readonly<{
  library: BrowserLibraryV1;
  locale: string;
  activeId: string | null;
  /** 🔒️ The documents another tab has open; they are not deleted from here. */
  heldElsewhere?(): Promise<ReadonlySet<string>>;
  subscribePresence?(listener: () => void): () => void;
  protect: BrowserTabV1["protect"];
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

function thumbnailVisibility() {
  const listeners = new Map<Element, (visible: boolean) => void>();
  let observer: IntersectionObserver | null = null;
  return (element: Element, notify: (visible: boolean) => void) => {
    if (typeof IntersectionObserver === "undefined") { notify(true); return () => {}; }
    observer ??= new IntersectionObserver(entries => {
      for (const entry of entries) listeners.get(entry.target)?.(entry.isIntersecting);
    });
    listeners.set(element, notify);
    observer.observe(element);
    return () => {
      listeners.delete(element);
      observer?.unobserve(element);
      if (listeners.size === 0) { observer?.disconnect(); observer = null; }
    };
  };
}

function Thumbnail({ library, id, observe }: Readonly<{ library: BrowserLibraryV1; id: string; observe: ReturnType<typeof thumbnailVisibility> }>): React.ReactElement {
  const [display, setDisplay] = React.useState<{ library: BrowserLibraryV1; id: string; address: string } | null>(null);
  const address = display?.library === library && display.id === id ? display.address : null;
  const element = React.useRef<HTMLSpanElement | null>(null);
  React.useEffect(() => {
    const row = element.current?.closest("[data-semio-document-id]") ?? element.current;
    if (!row) return;
    let visible = false, live = true, revision = 0, issued = 0, attempts = 0, active = 0;
    let owned: string | null = null, displayed: number | null = null, displayedBytes: Uint8Array | null = null;
    let retry: ReturnType<typeof setTimeout> | undefined;
    let stop: (() => void) | undefined;
    const clearRetry = () => { clearTimeout(retry); retry = undefined; };
    const releasePicture = () => {
      if (owned !== null) URL.revokeObjectURL(owned);
      owned = null;
      displayed = null;
      displayedBytes = null;
    };
    const read = async () => {
      if (!live || !visible || retry !== undefined || active >= 2 || issued === revision) return;
      const reading = issued = revision;
      attempts++;
      active++;
      try {
        const picture = await library.thumbnail(id);
        if (!live || !visible || reading !== revision) return;
        if (picture !== null && owned !== null && displayed === picture.revision && displayedBytes !== null && displayedBytes.length === picture.bytes.length && displayedBytes.every((byte, index) => byte === picture.bytes[index])) return;
        const next = picture === null ? null : URL.createObjectURL(new Blob([picture.bytes as Uint8Array<ArrayBuffer>], { type: thumbnailType(picture.bytes) }));
        releasePicture();
        owned = next;
        displayed = picture?.revision ?? null;
        displayedBytes = picture !== null && picture.bytes.length <= THUMBNAIL_POLICY_V1.maximumBytes ? picture.bytes : null;
        setDisplay(next === null ? null : { library, id, address: next });
      } catch {
        if (live && visible && reading === revision && attempts < THUMBNAIL_POLICY_V1.readAttempts) {
          retry = setTimeout(() => { retry = undefined; issued = 0; void read(); }, THUMBNAIL_POLICY_V1.readRetryMilliseconds * attempts);
        }
      } finally {
        active--;
        void read();
      }
    };
    const refresh = () => { clearRetry(); revision++; attempts = 0; void read(); };
    const unobserve = observe(row, next => {
      if (!live || visible === next) return;
      visible = next;
      if (visible) {
        stop = library.subscribe(change => {
          if (!live || !visible || change.id !== id) return;
          if (change.revision !== null && displayed !== null && change.revision > displayed) {
            releasePicture();
            setDisplay(null);
          }
          refresh();
        });
        refresh();
      } else {
        stop?.();
        stop = undefined;
        revision++;
        clearRetry();
        releasePicture();
        setDisplay(null);
      }
    });
    return () => {
      live = false;
      unobserve();
      clearRetry();
      stop?.();
      releasePicture();
    };
  }, [library, id, observe]);
  return <span ref={element} data-shared-border-cell="" aria-hidden="true" className="flex min-h-12 w-16 max-w-[25%] shrink-0 items-center justify-center bg-muted/40" data-semio-document-thumbnail={address === null ? "none" : "image"}>
    {address === null ? null : <img src={address} alt="" className="max-h-12 max-w-full" />}
  </span>;
}

/** 📚️ The start view over the documents this browser keeps: a list that follows the library by itself, driven by keyboard or pointer.
 * @see ./🧬️schema/🔣️.json */
export function DocumentLibraryV1(props: DocumentLibraryPropsV1): React.ReactElement {
  const { library, locale, activeId, subscribePresence, files = documentLibraryFilesV1, heldElsewhere = documentsHeldElsewhereV1 } = props;
  const observeThumbnail = React.useMemo(thumbnailVisibility, []);
  const [elsewhere, setElsewhere] = React.useState<ReadonlySet<string>>(new Set());
  const held = React.useRef(heldElsewhere);
  held.current = heldElsewhere;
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
  const [cancellable, setCancellable] = React.useState(false);
  const id = React.useId();
  const root = React.useRef<HTMLElement | null>(null);
  const initialFocus = React.useRef(typeof document === "undefined" ? null : document.activeElement);
  const request = React.useRef<AbortController | null>(null);
  const focus = React.useRef<string | null>(null);
  const purgeFocusOrigin = React.useRef<Element | null>(null);
  const removeFocusOrigin = React.useRef<Element | null>(null);
  const renameFocusOrigin = React.useRef<Element | null>(null);
  const generation = React.useRef(0);
  const reload = React.useCallback(async () => {
    const turn = ++generation.current;
    try {
      const [keptRead, deletedRead] = await Promise.allSettled([library.list(), library.list({ deleted: true })]);
      if (turn !== generation.current) return;
      if (keptRead.status === "rejected" || deletedRead.status === "rejected") { setUnreadable(true); return; }
      const kept = keptRead.value, deleted = deletedRead.value;
      setDocuments({ kept, deleted });
      setUndo((held) => held && !deleted.some((entry) => entry.id === held.id) ? null : held);
      setUnreadable(false);
    } catch {
      if (turn === generation.current) setUnreadable(true);
    }
  }, [library]);
  React.useEffect(() => {
    let active = true, running = false, refresh = false, listing = false, listChanged = false;
    const refreshCatalogue = async () => {
      if (!active) return;
      listChanged = true;
      if (listing) return;
      listing = true;
      while (active && listChanged) {
        listChanged = false;
        await reload();
      }
      listing = false;
    };
    const readPresence = async () => {
      running = true;
      while (active && refresh) {
        refresh = false;
        const ids = await held.current().catch(() => new Set<string>());
        if (active && !refresh) setElsewhere(ids);
      }
      running = false;
    };
    const again = () => {
      refresh = true;
      if (!running) void readPresence();
    };
    const stop = library.subscribe(() => { void refreshCatalogue(); again(); });
    void refreshCatalogue();
    again();
    const stopPresence = subscribePresence?.(again);
    window.addEventListener("focus", again);
    return () => {
      active = false;
      generation.current += 1;
      stop();
      stopPresence?.();
      window.removeEventListener("focus", again);
      request.current?.abort();
    };
  }, [library, reload, subscribePresence]);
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
    if (wanted === null || busy) return;
    const origin = wanted === "trash" ? purgeFocusOrigin.current : wanted === "undo" ? removeFocusOrigin.current : wanted.startsWith("rename:") ? renameFocusOrigin.current : null;
    if (origin && document.activeElement !== origin && document.activeElement !== document.body) { focus.current = null; purgeFocusOrigin.current = null; removeFocusOrigin.current = null; renameFocusOrigin.current = null; return; }
    const element = target(wanted) ?? (wanted === "trash" && documents !== null && documents.deleted.length === 0 ? target("create") : undefined);
    if (element === undefined) return;
    focus.current = null;
    purgeFocusOrigin.current = null;
    removeFocusOrigin.current = null;
    renameFocusOrigin.current = null;
    element.focus();
    if (element instanceof HTMLInputElement) element.select();
  });
  const loaded = documents !== null;
  React.useLayoutEffect(() => {
    const active = document.activeElement;
    if (loaded && !root.current?.contains(active) && (active === null || active === document.body || active === initialFocus.current)) (root.current?.querySelector<HTMLElement>('[data-semio-action="open"][tabindex="0"]') ?? root.current?.querySelector<HTMLElement>('[data-semio-action="create"]'))?.focus();
  }, [loaded]);
  const returnFocus = React.useRef<Readonly<{ origin: HTMLElement; cancel: HTMLElement }> | null>(null);
  React.useLayoutEffect(() => {
    if (busy || returnFocus.current === null) return;
    const { origin, cancel } = returnFocus.current;
    returnFocus.current = null;
    if (root.current?.contains(origin) && (document.activeElement === cancel || document.activeElement === document.body)) origin.focus();
  }, [busy]);
  const fail = (word: DocumentLibraryWordV1, error: unknown, entry: BrowserEntryV1 | null) => (console.warn(`[os-shell] library.failed: ${word} refused`, error), setFailure({ word, name: entry ? title(entry) : "", reason: browserStoreRefusalV1(error), id: entry?.id ?? null }));
  const run = async (word: DocumentLibraryWordV1, entry: BrowserEntryV1 | null, task: (signal: AbortSignal, finishCancellation: () => void) => Promise<void>, canCancel = true, reportAfterAbort = false) => {
    if (request.current !== null) return;
    const origin = document.activeElement instanceof HTMLElement && root.current?.contains(document.activeElement) ? document.activeElement : null;
    const controller = new AbortController();
    request.current = controller;
    setCancellable(canCancel);
    setBusy(true);
    setFailure(null);
    try { await task(controller.signal, () => {
      const cancel = target("cancel"), working = target("working");
      if (origin && cancel && working && document.activeElement === cancel) { returnFocus.current = { origin, cancel: working }; working.focus(); }
      setCancellable(false);
    }); }
    catch (error) { if (!controller.signal.aborted || (reportAfterAbort && error !== controller.signal.reason && !(error instanceof DOMException && error.name === "AbortError"))) fail(word, error, entry); }
    finally {
      const cancel = target("cancel");
      if (origin && cancel && document.activeElement === cancel) returnFocus.current = { origin, cancel };
      request.current = null;
      setBusy(false);
    }
  };
  const create = () => run("failedCreate", null, (signal) => props.create(signal));
  const openFile = () => run("failedFile", null, async (signal, finishCancellation) => {
    const picked = await waitForBrowserFileV1(files.open(text("fileKind"), signal), signal);
    if (picked == null || signal.aborted) return;
    if (isPortableArchiveV1(picked.bytes)) { finishCancellation(); return props.openArchive(new File([picked.bytes as BlobPart], picked.name)); }
    const id = await library.open(picked.bytes, signal);
    if (signal.aborted) return;
    const entries = await waitForBrowserFileV1(library.list(), signal);
    if (signal.aborted) return;
    const entry = entries?.find((row) => row.id === id);
    if (entry === undefined) throw new Error("browser-document.imported-entry-unavailable");
    await props.open(entry, signal);
  });
  const serial = props.command?.serial;
  React.useEffect(() => {
    const kind = props.command?.kind;
    if (kind === undefined) return;
    const due = setTimeout(() => void (kind === "create" ? create() : openFile()));
    return () => clearTimeout(due);
  }, [serial]);
  const save = (entry: BrowserEntryV1) => run("failedSave", entry, async (signal, finishCancellation) => { await files.save(title(entry), () => library.file(entry.id, undefined, signal), text("fileKind"), signal, finishCancellation); });
  const change = (entry: BrowserEntryV1, task: (signal: AbortSignal) => Promise<void>, canCancel = false) => run("failedChange", entry, async (signal) => { await task(signal); await reload(); }, canCancel, canCancel);
  const rename = (entry: BrowserEntryV1, value: string | null) => {
    renameFocusOrigin.current = document.activeElement;
    setRenaming(null);
    focus.current = `rename:${entry.id}`;
    if (value !== null && value.trim() !== entry.name) void change(entry, () => library.rename(entry.id, value));
  };
  const duplicate = (entry: BrowserEntryV1) => change(entry, async (signal) => {
    const name = Array.from(title(entry));
    let low = 0, high = name.length;
    while (low < high) {
      const middle = Math.ceil((low + high) / 2);
      if (text("copy", { name: name.slice(0, middle).join("") }).length <= 256) low = middle;
      else high = middle - 1;
    }
    const copy = await library.duplicate(entry.id, text("copy", { name: name.slice(0, low).join("") }), signal);
    setCurrent(copy);
    focus.current = `open:${copy}`;
  }, true);
  const remove = (entry: BrowserEntryV1) => {
    if (entry.id === activeId) return;
    const origin = document.activeElement;
    return change(entry, async () => {
      const at = rows.findIndex((row) => row.id === entry.id);
      const protectedResult = await props.protect(entry.id, () => library.remove(entry.id));
      if (protectedResult !== "done") return void setFailure({ word: protectedResult === "busy" ? "failedOpenElsewhere" : "failedLockUnavailable", name: title(entry), reason: "", id: null });
      setCurrent(rows[at + 1]?.id ?? rows[at - 1]?.id ?? null);
      setUndo(entry);
      removeFocusOrigin.current = origin;
      focus.current = "undo";
    });
  };
  const restore = (entry: BrowserEntryV1) => change(entry, async () => {
    await library.restore(entry.id);
    setUndo((held) => (held?.id === entry.id ? null : held));
    setCurrent(entry.id);
    focus.current = `open:${entry.id}`;
  });
  const purge = (entry: BrowserEntryV1) => change(entry, async () => {
    const origin = document.activeElement;
    const protectedResult = await props.protect(entry.id, () => library.purge(entry.id));
    if (protectedResult !== "done") return void setFailure({ word: protectedResult === "busy" ? "failedOpenElsewhere" : "failedLockUnavailable", name: title(entry), reason: "", id: null });
    setPurging(null);
    setUndo((held) => (held?.id === entry.id ? null : held));
    purgeFocusOrigin.current = origin;
    focus.current = "trash";
  });
  const rowKey = (event: React.KeyboardEvent<HTMLElement>, entry: BrowserEntryV1, index: number) => {
    if (busy || event.defaultPrevented || event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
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
      const control = target(next === "open" && renaming?.id === id ? "name" : `${next}:${id}`);
      control?.focus({ preventScroll: true });
      control?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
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
      if (busy) return;
      focus.current = `purge:${purging}`;
      setPurging(null);
    } else props.onClose?.();
  };
  const actionClass = "min-h-[24px] min-w-0 grow px-single py-single hover:bg-muted/40 pointer-coarse:min-h-[44px] [overflow-wrap:anywhere]";
  const button = (key: string, label: string, onClick: () => void, more: Readonly<Record<string, string | number | boolean | undefined>> = {}) => (
    <button type="button" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} data-semio-focus={key} onClick={onClick} {...more}>{label}</button>
  );
  const date = new Intl.DateTimeFormat(locale.replaceAll("_", "-"), { dateStyle: "medium", timeStyle: "short" });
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
    {busy ? <div><p role="status" aria-busy="true" tabIndex={-1} data-semio-focus="working">{text("working")}</p>{cancellable ? button("cancel", text("cancel"), () => request.current?.abort()) : null}</div> : null}
    {failure === null ? null : <div role="alert" className="text-destructive">
      <p>{[text(failure.word, { name: failure.name }), reasonText(failure.reason)].filter(Boolean).join(" ")}</p>
      {failed === null || failure.word === "failedSave" ? null : button("failure-save", text("saveOf", { name: title(failed) }), () => void save(failed))}
      {button("dismiss", text("dismiss"), () => setFailure(null))}
    </div>}
    {unreadable ? <div className="text-destructive"><p role="alert">{text("failedList")}</p>{button("retry-list", text("tryAgain"), () => void reload())}</div> : null}
    <div role="status" aria-live="polite">
      {undo === null ? null : <p>{text("deleted", { name: title(undo) })} {button("undo", text("undo"), () => void restore(undo), { disabled: busy })}</p>}
    </div>
    {documents === null ? unreadable ? null : <p role="status">{text("loading")}</p> : rows.length === 0 ? <p>{text("empty")}</p> : <>
      <p id={`${id}-keys`} className="px-single py-single text-muted-foreground">{text("keys")}</p>
      <SharedBorderRow as="ul" orientation="vertical" edges={["top", "bottom"]} aria-labelledby={id} aria-describedby={`${id}-keys`}>
        {rows.map((entry, index) => {
          const name = title(entry), tabIndex = entry.id === tabbed ? 0 : -1;
          const act = (action: Action, label: string, accessible: string, onClick: () => void) => button(`${action}:${entry.id}`, label, onClick, { "data-semio-action": action, "aria-label": accessible, tabIndex, disabled: busy });
          return <SharedBorderRow as="li" framed={false} wrap data-shared-border-cell="" key={entry.id} data-semio-document-id={entry.id} onFocus={() => setCurrent(entry.id)} onKeyDown={(event) => rowKey(event, entry, index)}>
            <Thumbnail library={library} id={entry.id} observe={observeThumbnail} />
            <div data-shared-border-cell="" className="flex min-w-0 flex-[1_1_min(16rem,70%)] flex-col">
              {renaming?.id === entry.id
                ? <SharedBorderRow as="form" framed={false} wrap onSubmit={(event) => { event.preventDefault(); if (request.current === null) rename(entry, renaming.value); }}>
                  <input type="text" aria-label={text("name")} data-semio-focus="name" maxLength={256} data-shared-border-cell="" className="min-h-[24px] min-w-0 flex-1 basis-32 bg-muted/40 px-single py-single pointer-coarse:min-h-[44px]" value={renaming.value}
                    onChange={(event) => setRenaming({ id: entry.id, value: event.currentTarget.value })}
                    onKeyDown={(event) => { event.stopPropagation(); if (event.key === "Escape" && !event.nativeEvent.isComposing) { event.preventDefault(); rename(entry, null); } }} />
                  <button type="submit" {...sharedBorderlessBoxProps} data-shared-border-cell="" className={actionClass} disabled={busy}>{text("confirm")}</button>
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
      <SharedBorderRow framed={false}>{button("trash", text("trash", { count: String(documents.deleted.length) }), () => { if (trash) { setPurging(null); if (focus.current === "keep" || focus.current?.startsWith("purge:")) focus.current = null; } setTrash(!trash); }, { "aria-expanded": trash, "aria-controls": trash ? `${id}-trash` : undefined, disabled: busy })}</SharedBorderRow>
      {trash ? <SharedBorderRow as="ul" id={`${id}-trash`} orientation="vertical" edges={["top", "bottom"]}>{documents.deleted.map((entry) => <SharedBorderRow as="li" framed={false} wrap data-shared-border-cell="" key={entry.id} data-semio-deleted-id={entry.id}>
        {purging === entry.id
          ? <SharedBorderRow as="span" framed={false} wrap data-shared-border-cell="" role="alertdialog" aria-label={text("purgeQuestion", { name: title(entry) })} className="w-full">
            <span data-shared-border-cell="" className="min-w-0 grow px-single py-single">{text("purgeQuestion", { name: title(entry) })}</span>
            {button(`purge-confirm:${entry.id}`, text("purge"), () => void purge(entry), { disabled: busy })}
            {button("keep", text("keep"), () => { focus.current = `purge:${entry.id}`; setPurging(null); }, { disabled: busy })}
          </SharedBorderRow>
          : <>
            <span data-shared-border-cell="" className="min-w-0 grow px-single py-single">{title(entry)}</span>
            {button(`restore:${entry.id}`, text("restore"), () => void restore(entry), { "aria-label": text("restoreOf", { name: title(entry) }), disabled: busy })}
            {button(`purge:${entry.id}`, text("purge"), () => { focus.current = "keep"; setPurging(entry.id); }, { "aria-label": text("purgeOf", { name: title(entry) }), disabled: busy })}
          </>}
      </SharedBorderRow>)}</SharedBorderRow> : null}
    </div>}
    </div>
  </section>;
}
