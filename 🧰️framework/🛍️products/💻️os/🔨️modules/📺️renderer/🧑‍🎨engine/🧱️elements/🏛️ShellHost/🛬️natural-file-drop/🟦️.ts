/** 🛬️ OS file drop onto the browser shell: files dragged from the desktop take the same picked-file opening path as Open File, so routing, content check, refusal notices and cancellation are the ones the picker already has. */
/** 🎯️ The part of an event target the drop listeners need. */
export type NaturalFileDropTargetV1 = Readonly<{ addEventListener: (type: string, listener: (event: Event) => void) => void; removeEventListener: (type: string, listener: (event: Event) => void) => void; document?: Document }>;

type DroppedEntryV1 = Readonly<{ name: string; isFile: boolean; isDirectory: boolean; file?: (done: (file: File) => void, failed: (error: unknown) => void) => void; createReader?: () => Readonly<{ readEntries: (done: (entries: readonly DroppedEntryV1[]) => void, failed: (error: unknown) => void) => void }> }>;
type DropTransferV1 = { readonly types?: ArrayLike<string>; readonly files?: ArrayLike<File>; readonly items?: ArrayLike<Readonly<{ webkitGetAsEntry?: () => DroppedEntryV1 | null }>>; dropEffect?: string };
type DropEventV1 = Event & { readonly dataTransfer?: DropTransferV1 | null; readonly clientX?: number; readonly clientY?: number };

/** 🔎️ Whether a drag carries OS files; drags of text, links and `application/x-semio-` payloads stay with their own handlers. */
export function carriesOsFilesV1(transfer: DropTransferV1 | null | undefined): transfer is DropTransferV1 {
  return transfer !== null && transfer !== undefined && Array.from(transfer.types ?? []).includes("Files");
}

/** 🌳️ The most files a dropped folder may hold. */
export const DROPPED_TREE_MAXIMUM_FILES_V1 = 4096;

type DroppedTreeOptionsV1 = Readonly<{ signal?: AbortSignal; progress?: (files: number) => void }>;
export type NaturalFileTreeV1 = (options?: DroppedTreeOptionsV1) => Promise<readonly File[]>;

async function readEntryV1<T>(read: (done: (value: T) => void, failed: (error: unknown) => void) => void, signal?: AbortSignal): Promise<T> {
  if (!signal) return new Promise(read);
  signal.throwIfAborted();
  let abort = () => {};
  try {
    return await new Promise((done, failed) => {
      abort = () => failed(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      read(done, failed);
    });
  } finally { signal.removeEventListener("abort", abort); }
}

/** 🌲️ Reads a drop that holds folders: every file below them, named by its path from the drop, hidden entries left out. */
export async function readDroppedTreeV1(entries: readonly DroppedEntryV1[], { signal, progress }: DroppedTreeOptionsV1 = {}): Promise<readonly File[]> {
  const files: File[] = [];
  signal?.throwIfAborted();
  const visit = async (entry: DroppedEntryV1, folder: string): Promise<void> => {
    signal?.throwIfAborted();
    if (folder !== "" && entry.name.startsWith(".")) return;
    const path = folder + entry.name;
    if (entry.isFile) {
      if (files.length >= DROPPED_TREE_MAXIMUM_FILES_V1) throw new Error("file-drop.too-many-files");
      const file = await readEntryV1<File>((done, failed) => entry.file!(done, failed), signal);
      signal?.throwIfAborted();
      files.push(folder === "" ? file : new File([file], path, { type: file.type, lastModified: file.lastModified }));
      progress?.(files.length);
      return;
    }
    const reader = entry.createReader!();
    for (;;) {
      const batch = await readEntryV1<readonly DroppedEntryV1[]>((done, failed) => reader.readEntries(done, failed), signal);
      signal?.throwIfAborted();
      if (batch.length === 0) return;
      for (const child of [...batch].sort((left, right) => left.name < right.name ? -1 : Number(left.name > right.name))) await visit(child, `${path}/`);
    }
  };
  for (const entry of entries) await visit(entry, "");
  signal?.throwIfAborted();
  return files;
}

/** 🎨️ Takes files dropped onto something that places them inside the open document; undefined leaves them to Open File. `tree` is present when the drop holds folders and reads the files inside them, as often as it is asked. */
export type NaturalFilePlacementV1 = (files: readonly File[], target: EventTarget | null, client: Readonly<{ x: number; y: number }>, tree?: NaturalFileTreeV1) => Promise<void> | undefined;

/** ⌛️ Keeps a drop with its current owner and optionally waits for a new landing point. */
export type NaturalFileHoldV1 = (files: readonly File[], client: Readonly<{ x: number; y: number }>, signal: AbortSignal) =>
  Readonly<{ current: () => boolean; wait?: Promise<EventTarget | null> }> | undefined;

/** 📌️ Keeps a whole drop until the document on its way in is there, and says whether it did; the last kept drop counts. */
export type NaturalFileKeepV1 = (deliver: () => void) => boolean;

/** 🪟️ The window a drop is for: the one it was made on (`under`), else the active one, else the first; null without a window. */
export function droppedWindowV1(root: Document | HTMLElement | null, target: EventTarget | null, activeWindowId: string | null | undefined): Readonly<{ element: Element; under: boolean }> | null {
  const under = (target as Partial<Element> | null)?.closest?.('[data-slot="window"]');
  if (!root) return null;
  if (under) return root.contains(under) ? { element: under, under: true } : null;
  const windows = root.querySelectorAll('[data-slot="window"]');
  const element = (activeWindowId && Array.from(windows).find(view => view.id === activeWindowId)) || windows[0];
  return element ? { element, under: false } : null;
}

/** 🖍️ Marks the window (or the canvas of a painted shell) that would receive the files; the style sheet draws the highlight. */
export const FILE_DROP_TARGET_ATTRIBUTE = "data-file-drop-target";

const dropHighlights = new WeakMap<Document, { remove: () => void; mounts: number }>();

/** 🖍️ Shares the drop highlight across shell mounts in one browser document. */
function retainDropHighlightV1(page: Document): () => void {
  let highlight = dropHighlights.get(page);
  if (!highlight) {
    const css = `[data-file-drop-target] {
  outline: var(--stroke-default, 2px) solid var(--focus-stroke, Highlight);
  outline-offset: calc(-1 * var(--stroke-default, 2px));
}

@media (forced-colors: active) {
  [data-file-drop-target] {
    outline-color: Highlight;
  }
}`;
    const Sheet = page.defaultView?.CSSStyleSheet;
    let remove: () => void;
    if (Sheet && typeof Sheet.prototype.replaceSync === "function" && Array.isArray(page.adoptedStyleSheets)) {
      const sheet = new Sheet();
      sheet.replaceSync(css);
      page.adoptedStyleSheets = [...page.adoptedStyleSheets, sheet];
      remove = () => { page.adoptedStyleSheets = page.adoptedStyleSheets.filter(item => item !== sheet); };
    } else {
      const style = page.createElement("style");
      style.textContent = css;
      (page.head ?? page.documentElement).append(style);
      remove = () => style.remove();
    }
    highlight = { remove, mounts: 0 };
    dropHighlights.set(page, highlight);
  }
  highlight.mounts++;
  let released = false;
  return () => {
    if (released) return;
    released = true;
    if (--highlight.mounts !== 0) return;
    highlight.remove();
    dropHighlights.delete(page);
  };
}

type MarkableV1 = Readonly<{ setAttribute: (name: string, value: string) => void; removeAttribute: (name: string) => void }>;
type DropTargetV1 = Readonly<{ closest?: (selector: string) => MarkableV1 | null }>;

/** 🛬️ Accepts dropped OS files: a placement may put them into the open document, otherwise they open one after the other (the single-flight slot of Open File answers a busy shell); returns the uninstall function. */
export function installNaturalFileDropV1(target: NaturalFileDropTargetV1, open: (file: File) => Promise<void>, place?: NaturalFilePlacementV1, hold?: NaturalFileHoldV1, keep?: NaturalFileKeepV1, owns: (at: EventTarget | null) => boolean = () => true): () => void {
  let mounted = true;
  const lifetime = new AbortController();
  const releaseHighlight = target.document && retainDropHighlightV1(target.document);
  let marked: MarkableV1 | null = null;
  const mark = (next: MarkableV1 | null): void => {
    if (next === marked) return;
    marked?.removeAttribute(FILE_DROP_TARGET_ATTRIBUTE);
    next?.setAttribute(FILE_DROP_TARGET_ATTRIBUTE, "");
    marked = next;
  };
  const clear = (): void => mark(null);
  const leave = (event: Event): void => {
    if ((event as DragEvent).relatedTarget == null) clear();
  };
  const over = (event: Event): void => {
    const transfer = (event as DropEventV1).dataTransfer;
    if (event.defaultPrevented || !carriesOsFilesV1(transfer) || !owns(event.target)) return clear();
    event.preventDefault();
    transfer.dropEffect = "copy";
    const under = event.target as DropTargetV1 | null;
    mark(under?.closest?.('[data-slot="window"]') ?? under?.closest?.("canvas") ?? null);
  };
  const drop = (event: Event): void => {
    clear();
    const transfer = (event as DropEventV1).dataTransfer;
    if (event.defaultPrevented || !carriesOsFilesV1(transfer) || !owns(event.target)) return;
    event.preventDefault();
    const files = Array.from(transfer.files ?? []);
    const client = { x: (event as DropEventV1).clientX ?? 0, y: (event as DropEventV1).clientY ?? 0 };
    const entries = Array.from(transfer.items ?? []).flatMap((item) => item.webkitGetAsEntry?.() ?? []);
    const tree: NaturalFileTreeV1 | undefined = entries.some((entry) => entry.isDirectory) ? (options = {}) => readDroppedTreeV1(entries, {
      ...options, signal: options.signal ? AbortSignal.any([options.signal, lifetime.signal]) : lifetime.signal,
    }) : undefined;
    const take = (at: EventTarget | null): Promise<void> => place?.(files, at, client, tree) ?? (async () => {
      for (const file of files) {
        if (!mounted) return;
        await open(file);
      }
    })();
    const failed = (error: unknown): void => console.warn("[os-shell] dropped file opening failed", error);
    const held = hold?.(files, client, lifetime.signal);
    const land = (at: EventTarget | null): void => {
      if (!mounted || !owns(at)) return;
      const deliver = (): void => {
        if (mounted && owns(at) && held?.current() !== false) void take(at).catch(failed);
      };
      if (!keep?.(deliver)) deliver();
    };
    if (!held?.wait) land(event.target);
    else void held.wait.then((at) => (at === null ? undefined : land(at))).catch(failed);
  };
  target.addEventListener("dragover", over);
  target.addEventListener("dragleave", leave);
  target.addEventListener("drop", drop);
  return () => {
    mounted = false;
    lifetime.abort();
    target.removeEventListener("dragover", over);
    target.removeEventListener("dragleave", leave);
    target.removeEventListener("drop", drop);
    clear();
    releaseHighlight?.();
  };
}
