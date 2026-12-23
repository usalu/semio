/** 📋️ Window panes, clipboard activation: the clipboard fragment of an effect, the paste action with its retained fragment and the utility activation. */
import { fragmentPngBytesV1, pastedFilesV1, SYSTEM_MEDIA_ARG, writeClipboardImageV1, type CapturedPasteV1, type MediaClipboardNoticeV1 } from "../../🖼️media-clipboard/🟦️.ts";
//#region ShellHelpers
//#region 🧰️WindowActionPane
/** 📋 Fragment carried by a guest `clipboardWrite` host effect, or undefined when the effect is not that variant. */
export function clipboardWriteFragmentFromEffect(effect: unknown): unknown | undefined {
  if (effect === null || typeof effect !== "object" || !("clipboardWrite" in effect)) return undefined;
  const write = (effect as { clipboardWrite?: { fragment?: unknown } }).clipboardWrite;
  return write?.fragment;
}

export type ClipboardActionDescriptor = { readonly action: string; readonly args?: unknown };

/** ⌨️ Routes clipboard paste through dispatch, where the retained fragment or the system clipboard text is read after pending writes settle. */
export function workspacePasteKeybinding(action: string, windowId: string) {
  return action === "paste" ? { action, args: { windowId } } : undefined;
}

const claimedPasteShortcuts = new WeakSet<Event>();

/** 🏷️ Claims a paste shortcut without preventing the browser's native clipboard event. */
export function claimPasteShortcut(event: Event): void { claimedPasteShortcuts.add(event); }

/** 🔎️ Identifies a shortcut already routed to a workspace paste. */
export function isPasteShortcutClaimed(event: Event): boolean { return claimedPasteShortcuts.has(event); }

/** ⌨️ Defers the command palette shortcut to the app's native clipboard capture. */
export function deferPasteShortcutToApp(commandId: string, appOwnsCommand: boolean, matchesAppBinding: boolean): boolean {
  return commandId === "paste" && appOwnsCommand && matchesAppBinding;
}

/** 🧷️ Identifies the framework workspace clipboard actions. */
export function isWorkspaceClipboardAction(action: ClipboardActionDescriptor & { readonly commandAddress?: unknown }, target?: Readonly<{ pluginId: string; appId: string }>): boolean {
  const address = action.commandAddress as { readonly owner?: { readonly app?: { readonly pluginId?: unknown; readonly appId?: unknown } }; readonly commandId?: unknown } | undefined;
  if (address === undefined) return false;
  const app = address.owner?.app;
  return target !== undefined && app !== undefined && app.pluginId === target.pluginId && app.appId === target.appId && address.commandId === action.action && (address.commandId === "copy" || address.commandId === "cut" || address.commandId === "paste");
}

/** 🔃️ Orders clipboard operations by submission through their settled effects. */
export class ClipboardActionQueue {
  #tail: Promise<unknown> | undefined;

  get pending(): boolean {
    return this.#tail !== undefined;
  }

  run<T>(action: ClipboardActionDescriptor & { readonly commandAddress?: unknown }, dispatch: (clipboard: boolean) => Promise<T>, target?: Readonly<{ pluginId: string; appId: string }>): Promise<T> {
    if (!isWorkspaceClipboardAction(action, target)) return dispatch(false);
    const submit = () => dispatch(true);
    const result = this.#tail === undefined ? submit() : this.#tail.then(submit, submit);
    const tail = result.finally(() => {
      if (this.#tail === tail) this.#tail = undefined;
    });
    this.#tail = tail;
    return tail;
  }
}

/** 📋 Named `fragment` on a paste descriptor, when the args object carries one. */
export function pasteArgsFragment(action: { readonly args?: unknown }): unknown | undefined {
  const args = action.args;
  if (args === undefined || args === null || typeof args !== "object" || Array.isArray(args)) return undefined;
  if (!("fragment" in args)) return undefined;
  return (args as { fragment?: unknown }).fragment;
}

export const SYSTEM_TEXT_ARG = "systemText";
const SYSTEM_PASTE_WAIT_MS = 250;

/** 📝️ Text lane (`dslText`) of a clipboard fragment, the representation every other application reads. */
export function fragmentTextLane(fragment: unknown): string | undefined {
  if (fragment === null || typeof fragment !== "object") return undefined;
  const lane = (fragment as { dslText?: unknown }).dslText;
  return typeof lane === "string" ? lane : undefined;
}

const comparableText = (text: string): string => text.replace(/\r\n?/g, "\n").replace(/\n$/, "");

/** 🌐️ Plain-text document fragment for text that arrived from outside the application; `more` are further documents of the same paste. */
export function externalTextFragment(text: string, more: readonly string[] = []): unknown {
  return { schema: "text.plain", mediaType: { class: "text", form: "document" }, dslText: text, ...(more.length === 0 ? {} : { dslTexts: more }), sourceApp: "system-clipboard", label: "" };
}

/** 🧭️ Retained native fragment when the system clipboard still holds its text lane (formulas survive), otherwise the external plain text. */
export function routePasteFragment(retained: unknown | undefined, systemText: string | undefined): unknown | undefined {
  if (systemText === undefined || systemText === "") return retained;
  const lane = fragmentTextLane(retained);
  if (lane !== undefined && comparableText(lane) === comparableText(systemText)) return retained;
  return externalTextFragment(systemText);
}

function argsRecord(action: ClipboardActionDescriptor): Record<string, unknown> {
  const args = action.args;
  return args !== undefined && typeof args === "object" && args !== null && !Array.isArray(args) ? (args as Record<string, unknown>) : {};
}

/** 📋 Injects the fragment a paste carries: an explicit `args.fragment` wins, otherwise the retained fragment or the system clipboard text routed by `routePasteFragment`. */
export function pasteActionWithRetainedFragment<T extends ClipboardActionDescriptor & { readonly commandAddress?: unknown }>(action: T, fragment: unknown | undefined, systemText?: string): T {
  const address = action.commandAddress as { readonly owner?: { readonly app?: { readonly pluginId?: unknown; readonly appId?: unknown } }; readonly commandId?: unknown } | undefined;
  if (action.action !== "paste" || address?.commandId !== "paste" || typeof address.owner?.app?.pluginId !== "string" || typeof address.owner.app.appId !== "string") return action;
  const { [SYSTEM_TEXT_ARG]: carried, [SYSTEM_MEDIA_ARG]: _media, ...base } = argsRecord(action);
  const hadCarried = SYSTEM_TEXT_ARG in argsRecord(action) || SYSTEM_MEDIA_ARG in argsRecord(action);
  if (pasteArgsFragment(action) !== undefined) return hadCarried ? { ...action, args: base } : action;
  const routed = routePasteFragment(fragment, typeof carried === "string" ? carried : systemText);
  if (routed === undefined) return hadCarried ? { ...action, args: base } : action;
  return { ...action, args: { ...base, fragment: routed } };
}

let pendingSystemWrites: Promise<boolean> = Promise.resolve(true);
let latestSystemWriteSucceeded = true;
let systemWriteGeneration = 0;
let settledSystemWriteGeneration = 0;

/** 🔐️ Plain text of the system clipboard once every pending publication settled, when reading it needs no prompt (permission already granted) and the latest publication reached it, otherwise undefined. */
export async function readSystemClipboardText(): Promise<string | undefined> {
  try {
    await pendingSystemWrites;
    if (!latestSystemWriteSucceeded) return undefined;
    if (typeof navigator === "undefined" || navigator.clipboard?.readText === undefined) return undefined;
    const state = await navigator.permissions?.query({ name: "clipboard-read" as PermissionName });
    return state?.state === "granted" ? await navigator.clipboard.readText() : undefined;
  } catch {
    return undefined;
  }
}

/** 🪪️ Retains a token while a window stays mounted and issues a new one on remount. */
export function reconcileClipboardWindowMounts(previous: ReadonlyMap<string, symbol>, mounted: ReadonlySet<string>): ReadonlyMap<string, symbol> {
  if (previous.size === mounted.size && [...mounted].every(window => previous.has(window))) return previous;
  return new Map([...mounted].map(window => [window, previous.get(window) ?? Symbol(window)]));
}

/** 🪟️ Captures the current mount of the window that submitted a clipboard command. */
export function captureClipboardWindowMount(current: () => ReadonlyMap<string, symbol>, window: string | null): () => boolean {
  if (window === null) return () => true;
  const mount = current().get(window);
  return () => mount !== undefined && current().get(window) === mount;
}

/** 🛂️ Keeps an asynchronously read clipboard value with the shell owner that requested it. */
export async function readOwnedSystemClipboardText(current: () => boolean): Promise<{ kind: "current"; text: string | undefined } | { kind: "stale" }> {
  const text = await readSystemClipboardText();
  return current() ? { kind: "current", text } : { kind: "stale" };
}

async function publishSystemClipboard(lane: string | undefined, png: Uint8Array<ArrayBuffer> | undefined, refused: ((notice: MediaClipboardNoticeV1) => void) | undefined): Promise<boolean> {
  if (png !== undefined) {
    const written = await writeClipboardImageV1(png, lane);
    if (written === "written") return true;
    refused?.(written);
  }
  if (lane === undefined || lane === "") return false;
  try {
    if (typeof navigator === "undefined" || navigator.clipboard?.writeText === undefined) return false;
    await navigator.clipboard.writeText(lane);
    return true;
  } catch {
    return false;
  }
}

/** 📤️ Publishes a copied fragment to the system clipboard, best effort (a refused write keeps the retained copy working): a
 * raster fragment as PNG beside its text lane, every other as its text lane. `refused` hears why an image stayed behind. A
 * paste reads the clipboard only after this settled, so it never sees the previous copy. */
export function writeSystemClipboardText(fragment: unknown, refused?: (notice: MediaClipboardNoticeV1) => void): Promise<boolean> {
  const lane = fragmentTextLane(fragment);
  const png = fragmentPngBytesV1(fragment);
  if (png === undefined && (lane === undefined || lane === "")) return Promise.resolve(false);
  const generation = ++systemWriteGeneration;
  const write = pendingSystemWrites.then(() => publishSystemClipboard(lane, png, refused));
  pendingSystemWrites = write.then(succeeded => {
    latestSystemWriteSucceeded = succeeded;
    settledSystemWriteGeneration = generation;
    return succeeded;
  });
  return pendingSystemWrites;
}

/** ⏳️ Waits for every pending publication; false when the latest one never reached the system clipboard. */
export async function settledSystemClipboardPublication(): Promise<boolean> {
  await pendingSystemWrites;
  return latestSystemWriteSucceeded;
}

type ArmedPaste = { readonly cancel: () => void };
let armedPaste: ArmedPaste | undefined;

/** 📥️ Lets the browser raise its `paste` event for a paste shortcut and runs once with its plain text (no permission prompt), or with undefined when no event arrives in time. */
export function armSystemPaste(target: EventTarget, run: (systemText: string | undefined) => void, waitMs: number = SYSTEM_PASTE_WAIT_MS, media?: (files: readonly File[]) => void): void {
  armedPaste?.cancel();
  let done = false;
  const finish = (text: string | undefined) => {
    if (done) return;
    done = true;
    clearTimeout(timer);
    target.removeEventListener("paste", onPaste);
    if (armedPaste === self) armedPaste = undefined;
    run(text);
  };
  const onPaste = (event: Event) => {
    event.preventDefault();
    const data = (event as ClipboardEvent).clipboardData;
    media?.(pastedFilesV1(data));
    const text = data?.getData("text/plain");
    finish(text === undefined || text === "" ? undefined : text);
  };
  const timer = setTimeout(() => finish(undefined), waitMs);
  const self: ArmedPaste = { cancel: () => finish(undefined) };
  armedPaste = self;
  target.addEventListener("paste", onPaste);
}

/** 🕰️ Captures a native paste immediately, files included, and reads it after preceding shortcuts settle, rejecting what
 * was captured across a workspace clipboard publication. */
export function captureSystemMediaPaste(target: EventTarget): () => Promise<CapturedPasteV1> {
  const generation = systemWriteGeneration;
  const settledAtCapture = settledSystemWriteGeneration === generation;
  let files: readonly File[] = [];
  let captured = false;
  const text = new Promise<string | undefined>(resolve => armSystemPaste(target, resolve, SYSTEM_PASTE_WAIT_MS, (carried) => { files = carried; captured = true; }));
  return async () => {
    const read = await text;
    const current = settledAtCapture && systemWriteGeneration === generation;
    return { text: current ? read : undefined, files: current ? files : [], captured };
  };
}

/** 📝️ The plain text of a native paste, captured like {@link captureSystemMediaPaste}. */
export function captureSystemPaste(target: EventTarget): () => Promise<string | undefined> {
  const read = captureSystemMediaPaste(target);
  return async () => (await read()).text;
}

/** 🧰️ Pure P5 activation decision: an empty request, or re-requesting the already-active utility, deactivates (null); otherwise the requested utility becomes active. */
export function resolveUtilityActivation(current: string | null | undefined, requested: string): string | null {
  return requested === "" || (current ?? null) === requested ? null : requested;
}
//#endregion 🧰️WindowActionPane
//#endregion ShellHelpers
