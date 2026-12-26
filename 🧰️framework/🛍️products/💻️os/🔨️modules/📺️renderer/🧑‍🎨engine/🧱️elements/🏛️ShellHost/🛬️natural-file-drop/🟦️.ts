/** 🛬️ OS file drop onto the browser shell: files dragged from the desktop take the same picked-file opening path as Open File, so routing, content check, refusal notices and cancellation are the ones the picker already has. */
import "./🎨️.css";

/** 🎯️ The part of an event target the drop listeners need. */
export type NaturalFileDropTargetV1 = Readonly<{ addEventListener: (type: string, listener: (event: Event) => void) => void; removeEventListener: (type: string, listener: (event: Event) => void) => void }>;

type DropTransferV1 = { readonly types?: ArrayLike<string>; readonly files?: ArrayLike<File>; dropEffect?: string };
type DropEventV1 = Event & { readonly dataTransfer?: DropTransferV1 | null; readonly clientX?: number; readonly clientY?: number };

/** 🔎️ Whether a drag carries OS files; drags of text, links and `application/x-semio-` payloads stay with their own handlers. */
export function carriesOsFilesV1(transfer: DropTransferV1 | null | undefined): transfer is DropTransferV1 {
  return transfer !== null && transfer !== undefined && Array.from(transfer.types ?? []).includes("Files");
}

/** 🎨️ Takes files dropped onto something that places them inside the open document; undefined leaves them to Open File. */
export type NaturalFilePlacementV1 = (files: readonly File[], target: EventTarget | null, client: Readonly<{ x: number; y: number }>) => Promise<void> | undefined;

/** ⌛️ Holds a drop the shell cannot take yet: resolves to the element it then lands on, or to null when the files are not taken;
 * undefined takes them at once. */
export type NaturalFileHoldV1 = (files: readonly File[], client: Readonly<{ x: number; y: number }>) => Promise<EventTarget | null> | undefined;

/** 🪟️ The window a drop is for: the one it was made on (`under`), else the active one, else the first; null without a window. */
export function droppedWindowV1(page: Document, target: EventTarget | null, activeWindowId: string | null | undefined): Readonly<{ element: Element; under: boolean }> | null {
  const under = (target as Partial<Element> | null)?.closest?.('[data-slot="window"]');
  if (under) return { element: under, under: true };
  const element = (activeWindowId ? page.getElementById(activeWindowId) : null) ?? page.querySelector('[data-slot="window"]');
  return element === null ? null : { element, under: false };
}

/** 🖍️ Marks the window (or the canvas of a painted shell) that would receive the files; the style sheet draws the highlight. */
export const FILE_DROP_TARGET_ATTRIBUTE = "data-file-drop-target";

type MarkableV1 = Readonly<{ setAttribute: (name: string, value: string) => void; removeAttribute: (name: string) => void }>;
type DropTargetV1 = Readonly<{ closest?: (selector: string) => MarkableV1 | null }>;

/** 🛬️ Accepts dropped OS files: a placement may put them into the open document, otherwise they open one after the other (the single-flight slot of Open File answers a busy shell); returns the uninstall function. */
export function installNaturalFileDropV1(target: NaturalFileDropTargetV1, open: (file: File) => Promise<void>, place?: NaturalFilePlacementV1, hold?: NaturalFileHoldV1): () => void {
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
    if (event.defaultPrevented || !carriesOsFilesV1(transfer)) return clear();
    event.preventDefault();
    transfer.dropEffect = "copy";
    const under = event.target as DropTargetV1 | null;
    mark(under?.closest?.('[data-slot="window"]') ?? under?.closest?.("canvas") ?? null);
  };
  const drop = (event: Event): void => {
    clear();
    const transfer = (event as DropEventV1).dataTransfer;
    if (event.defaultPrevented || !carriesOsFilesV1(transfer)) return;
    event.preventDefault();
    const files = Array.from(transfer.files ?? []);
    const client = { x: (event as DropEventV1).clientX ?? 0, y: (event as DropEventV1).clientY ?? 0 };
    const take = (at: EventTarget | null): Promise<void> => place?.(files, at, client) ?? (async () => {
      for (const file of files) await open(file);
    })();
    const held = hold?.(files, client);
    void (held === undefined ? take(event.target) : held.then((at) => (at === null ? undefined : take(at)))).catch((error: unknown) => console.warn("[os-shell] dropped file opening failed", error));
  };
  target.addEventListener("dragover", over);
  target.addEventListener("dragleave", leave);
  target.addEventListener("drop", drop);
  return () => {
    target.removeEventListener("dragover", over);
    target.removeEventListener("dragleave", leave);
    target.removeEventListener("drop", drop);
    clear();
  };
}
