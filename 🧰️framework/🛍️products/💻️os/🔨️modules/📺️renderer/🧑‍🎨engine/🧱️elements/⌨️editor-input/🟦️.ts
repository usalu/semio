/** ⌨️ True when a keydown's target is a text-editing surface (input/textarea/select/contenteditable) — hotkeys never fire while the user is typing. */
export function isEditableEventTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (target instanceof HTMLElement && target.isContentEditable) return true;
  return target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"]),[role="textbox"],[role="searchbox"]') !== null;
}

/** ⎋️ The widgets that consume Escape themselves: the ones that open and close (combobox, listbox, menu, dialog, an expanded trigger). A plain button, toggle, radio, checkbox, switch, tab or link does nothing with Escape, so it reaches the app's Escape ladder (end the armed utility, then clear the selection). */
export const ESCAPE_OWNER_SELECTOR = '[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="dialog"],[role="alertdialog"],[aria-modal="true"],[aria-expanded="true"],audio[controls],video[controls]';

const CONTROL_SELECTOR = 'button,a[href],summary,input,select,textarea,[contenteditable]:not([contenteditable="false"]),[role="textbox"],[role="searchbox"],[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="switch"],[role="slider"],[role="spinbutton"],[role="combobox"],[role="listbox"],[role="option"],[role="menu"],[role="menubar"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="tree"],[role="treeitem"],[role="treegrid"],[role="grid"],[role="gridcell"],[role="tab"],[role="tablist"],[role="radiogroup"],[role="dialog"],[role="alertdialog"],audio[controls],video[controls]';

/** 🎛️ Interactive controls retain their own ordinary keys, including keys originating in a child. */
export function isEditorControlTarget(target: EventTarget | null, boundary?: Element | null): boolean {
  if (!(target instanceof Element)) return false;
  if (!boundary && isEditableEventTarget(target)) return true;
  const control = target.closest(CONTROL_SELECTOR);
  return !!control && (!boundary || (control !== boundary && boundary.contains(control)));
}

/** 🧭️ Held input stays with its nearest window, panel or dialog even if the target is moved. */
export function editorInputOwner(target: EventTarget | null): Element | null {
  return target instanceof Element ? target.closest('[data-slot="window"],[data-window-focus-boundary],[data-slot="panel"],[data-slot="mobile-panel-content"],[role="dialog"],[role="alertdialog"],[data-shell-id]') : null;
}

function windowOf(element: Element): Element | null {
  return element.closest('[data-slot="window"]') ?? element.closest("[data-window-focus-boundary]");
}

/** 🧭️ Resolve keys from a window's chrome or its content even before focus catches up. */
export function editorTargetWindowId(target: EventTarget | null): string | null {
  if (!(target instanceof Element)) return null;
  const owner = windowOf(target);
  return target.closest("[data-surface-window-id]")?.getAttribute("data-surface-window-id") || owner?.id || owner?.getAttribute("data-id") || null;
}

const surfaceIdentity = ["data-surface-app-id", "data-surface-session-instance-id", "data-surface-space-id", "data-surface-document-id", "data-surface-window-kind-id"] as const;

/** 🧷 Snapshot stable identifiers before the shell can reassign a mounted element. */
export function captureInputIdentity(element: Element, attributes: readonly string[]): () => boolean {
  const values = attributes.map(field => element.getAttribute(field));
  return () => attributes.every((field, index) => element.getAttribute(field) === values[index]);
}

/** 🪪️ Capture the input destination before a command can move focus or reuse a pane. */
export function captureEditorInputOwner(target: Element): (candidate: Element) => boolean {
  const pane = windowOf(target);
  const id = editorTargetWindowId(target);
  const surface = target.closest("[data-surface-window-id]");
  const boundary = editorInputOwner(target);
  const current = surface && captureInputIdentity(surface, surfaceIdentity);
  return (candidate) => editorInputOwner(candidate) === boundary && windowOf(candidate) === pane && editorTargetWindowId(candidate) === id &&
    candidate.closest("[data-surface-window-id]") === surface && (!current || current());
}

/** 🖼️ A held gesture belongs to the mounted editor and its original input target. */
export function captureEditorSurfaceOwner(host: Element, target: Element): (candidate?: Element) => boolean {
  const owns = captureEditorInputOwner(target);
  const current = captureInputIdentity(host, ["data-surface-id", "data-controller-id", "data-window-instance-id", "data-view-mode"]);
  return (candidate = target) => host.isConnected && host.contains(target) && current() && owns(target) &&
    (candidate === target || (host.contains(candidate) && owns(candidate)));
}

function inputTarget(host: Element, event: Event): Element | null {
  const doc = host.ownerDocument;
  const target = event.target instanceof Element && event.target !== doc.body && event.target !== doc.documentElement ? event.target : doc.activeElement;
  return target === doc.body || target === doc.documentElement ? null : target;
}

/** 🪟️ An explicit window target wins over the active pane. An unframed editor accepts its own events and browser-wide keys. */
export function editorWindowOwnsEvent(host: Element | null, event: Event): boolean {
  if (!host || event.defaultPrevented) return false;
  const owner = windowOf(host);
  const target = inputTarget(host, event);
  if (target) {
    const origin = windowOf(target);
    return origin ? origin === owner : !owner && host.contains(target);
  }
  return !owner || owner.getAttribute("data-active") === "true";
}

/** 🎛️ Gestures yield Escape to text entry, dialogs and other controls with their own dismissal. */
export function editorOwnsEscape(host: Element | null, event: KeyboardEvent): boolean {
  if (!host || event.key !== "Escape" || event.isComposing || !editorWindowOwnsEvent(host, event)) return false;
  const target = inputTarget(host, event);
  return !isEditableEventTarget(target) && !(target instanceof Element && target.closest(ESCAPE_OWNER_SELECTOR));
}

/** 🖼️ Canvas shortcuts follow focus and leave keys to embedded controls. */
export function editorCanvasOwnsKey(host: HTMLElement | null, event: KeyboardEvent): host is HTMLElement {
  if (!host || event.isComposing || !editorWindowOwnsEvent(host, event)) return false;
  const target = inputTarget(host, event);
  return !target || (host.contains(target) && !isEditorControlTarget(target));
}

/** 🪝️ Captures the pointer while it is still down; a press delivered after its command settled may already be up. */
export function capturePointerIfDownV1(element: Element | null | undefined, pointerId: number): void {
  try {
    element?.setPointerCapture?.(pointerId);
  } catch (error) {
    if (!(error instanceof DOMException && error.name === "NotFoundError")) throw error;
  }
}
