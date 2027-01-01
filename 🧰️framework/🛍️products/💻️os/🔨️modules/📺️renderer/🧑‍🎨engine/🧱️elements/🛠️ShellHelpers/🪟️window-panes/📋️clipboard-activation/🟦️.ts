/** 📋️ Window panes, clipboard activation: the clipboard fragment of an effect, the paste action with its retained fragment and the utility activation. */
import { keyboardEventMatchesChord, type KeyboardEventLike } from "../⌨️keyboard-chords/🟦️.ts";
import { fragmentPngBytesV1, pastedFilesV1, SYSTEM_MEDIA_ARG, SYSTEM_PASTE_CHOICE_ARG, writeClipboardImageV1, type CapturedPasteV1, type MediaClipboardNoticeV1 } from "../../🖼️media-clipboard/🟦️.ts";
import { htmlClipboardItemTextV1, htmlClipboardTableTextV1 } from "./📊️table-paste/🟦️.ts";
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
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

/** 📋️ Leave a matching, unreserved paste to the owning app so native paste can supply its data. */
export function appOwnsWorkspaceClipboardShortcutV1({ address, target, bindings, event, reserved }: {
  address: { readonly owner: { readonly app?: { readonly pluginId: string; readonly appId: string } }; readonly commandId: string };
  target: { readonly pluginId: string; readonly appId: string };
  bindings: readonly { readonly action: string; readonly chords: readonly string[] }[];
  event: KeyboardEventLike;
  reserved: ReadonlySet<string>;
}): boolean {
  const owner = address.owner.app;
  return address.commandId === "paste" && owner?.pluginId === target.pluginId && owner.appId === target.appId
    && bindings.some(binding => binding.action === address.commandId && binding.chords.some(chord => !reserved.has(chord) && keyboardEventMatchesChord(event, chord)));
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
  const { [SYSTEM_TEXT_ARG]: carried, [SYSTEM_MEDIA_ARG]: _media, [SYSTEM_PASTE_CHOICE_ARG]: _choice, ...base } = argsRecord(action);
  const hadCarried = SYSTEM_TEXT_ARG in argsRecord(action) || SYSTEM_MEDIA_ARG in argsRecord(action) || SYSTEM_PASTE_CHOICE_ARG in argsRecord(action);
  if (pasteArgsFragment(action) !== undefined || carried === null) return hadCarried ? { ...action, args: base } : action;
  const routed = routePasteFragment(fragment, typeof carried === "string" ? carried : systemText);
  if (routed === undefined) return hadCarried ? { ...action, args: base } : action;
  return { ...action, args: { ...base, fragment: routed } };
}

let pendingSystemWrites: Promise<boolean> = Promise.resolve(true);
let latestSystemWriteSucceeded = true;
let systemWriteGeneration = 0;
let settledSystemWriteGeneration = 0;

/** 🔐️ Portable text of the system clipboard once every pending publication settled, when reading it needs no prompt (permission already granted) and the latest publication reached it, otherwise undefined. */
export async function readSystemClipboardText(): Promise<string | undefined> {
  try {
    await pendingSystemWrites;
    if (!latestSystemWriteSucceeded) return undefined;
    const clipboard = typeof navigator === "undefined" ? undefined : navigator.clipboard;
    if (!clipboard) return undefined;
    const state = await navigator.permissions?.query({ name: "clipboard-read" as PermissionName });
    if (state?.state !== "granted") return undefined;
    const text = await clipboard.readText?.().catch(() => undefined);
    if (text || !clipboard.read || typeof document === "undefined") return text;
    const table = await htmlClipboardItemTextV1(clipboard, document);
    return table === undefined ? text : table;
  } catch {
    return undefined;
  }
}

/** 🛂️ Keeps an asynchronously read clipboard value with the shell owner that requested it. */
export async function readOwnedSystemClipboardText(current: () => boolean): Promise<{ kind: "current"; text: string | undefined } | { kind: "stale" }> {
  const text = await readSystemClipboardText();
  return current() ? { kind: "current", text } : { kind: "stale" };
}

async function publishSystemClipboard(lane: string | undefined, png: Uint8Array<ArrayBuffer> | undefined, refused: ((notice: MediaClipboardNoticeV1) => void) | undefined, current: () => boolean): Promise<boolean> {
  if (!current()) return false;
  if (png !== undefined) {
    const written = await writeClipboardImageV1(png, lane);
    if (written === "written") return true;
    if (!current()) return false;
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
export function writeSystemClipboardText(fragment: unknown, refused?: (notice: MediaClipboardNoticeV1) => void, current: () => boolean = () => true): Promise<boolean> {
  if (!current()) return Promise.resolve(false);
  const lane = fragmentTextLane(fragment);
  const png = fragmentPngBytesV1(fragment);
  if (png === undefined && (lane === undefined || lane === "")) return Promise.resolve(false);
  const generation = ++systemWriteGeneration;
  const write = pendingSystemWrites.then(() => publishSystemClipboard(lane, png, refused, current));
  pendingSystemWrites = write.then(succeeded => {
    latestSystemWriteSucceeded = succeeded;
    settledSystemWriteGeneration = generation;
    return succeeded;
  });
  return pendingSystemWrites;
}

/** 📣️ Reports only a settled system publication while its owner remains current. */
export async function publishClipboardOutcomeV1(fragment: unknown, locale: string, current: () => boolean, notify: (message: string, success: boolean) => void): Promise<void> {
  let imageRefused = false;
  const written = await writeSystemClipboardText(fragment, () => { imageRefused = true; }, current);
  if (!current()) return;
  const success = written && !imageRefused;
  const value = fragment !== null && typeof fragment === "object" ? (fragment as { label?: unknown }).label : undefined;
  const label = typeof value === "string" ? value.trim() : "";
  const message = label
    ? success ? { en: `Copied as ${label}.`, de: `Als ${label} kopiert.` } : { en: `Could not copy as ${label} to the system clipboard.`, de: `${label} konnte nicht in die Systemzwischenablage kopiert werden.` }
    : success ? { en: "Copied to the system clipboard.", de: "In die Systemzwischenablage kopiert." } : { en: "Could not copy to the system clipboard.", de: "Konnte nicht in die Systemzwischenablage kopiert werden." };
  notify(localizedLabelTextV1(message, locale), success);
}

/** ⏳️ Waits for every pending publication; false when the latest one never reached the system clipboard. */
export async function settledSystemClipboardPublication(): Promise<boolean> {
  await pendingSystemWrites;
  return latestSystemWriteSucceeded;
}

type ArmedPaste = { readonly cancel: () => void };
let armedPaste: ArmedPaste | undefined;

/** 📥️ Lets the browser raise its `paste` event for a paste shortcut and runs once with its portable text (no permission prompt), or with undefined when no event arrives in time. */
export function armSystemPaste(target: EventTarget, run: (systemText: CapturedPasteV1["text"]) => void, waitMs: number = SYSTEM_PASTE_WAIT_MS, media?: (files: readonly File[]) => void): void {
  armedPaste?.cancel();
  let done = false;
  const finish = (text: CapturedPasteV1["text"]) => {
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
    const files = pastedFilesV1(data);
    media?.(files);
    const text = data?.getData("text/plain");
    if (text) { finish(text); return; }
    const html = files.length === 0 ? data?.getData("text/html") : undefined;
    finish(html && typeof document !== "undefined" ? htmlClipboardTableTextV1(html, document) ?? null : undefined);
  };
  const timer = setTimeout(() => finish(undefined), waitMs);
  const self: ArmedPaste = { cancel: () => finish(undefined) };
  armedPaste = self;
  target.addEventListener("paste", onPaste);
}

/** 🕰️ Captures a native paste immediately, files included, and reads it after preceding shortcuts settle, rejecting what
 * was captured across a workspace clipboard publication. */
export function captureSystemMediaPaste(target: EventTarget, allowSourceChoice = false): () => Promise<CapturedPasteV1> {
  const generation = systemWriteGeneration;
  const settledAtCapture = settledSystemWriteGeneration === generation;
  let files: readonly File[] = [];
  let captured = false;
  const text = new Promise<CapturedPasteV1["text"]>(resolve => armSystemPaste(target, resolve, SYSTEM_PASTE_WAIT_MS, (carried) => { files = carried; captured = true; }));
  return async () => {
    const read = await text;
    await pendingSystemWrites;
    const current = settledAtCapture && systemWriteGeneration === generation;
    if (allowSourceChoice && current && !latestSystemWriteSucceeded && captured && (typeof read === "string" || files.length > 0)) {
      return { text: read, files, captured: true, needsSourceChoice: true };
    }
    const usable = current && latestSystemWriteSucceeded;
    return { text: usable ? read : undefined, files: usable ? files : [], captured: latestSystemWriteSucceeded && captured };
  };
}

/** 🛂️ Keeps a clipboard source choice with the exact app, document, and window that requested it. */
export async function chooseOwnedClipboardSourceV1(
  current: () => boolean,
  choose: (signal: AbortSignal) => Promise<"retained" | "system" | null>,
): Promise<"retained" | "system" | null> {
  if (!current()) return null;
  const controller = new AbortController();
  const interval = setInterval(() => { if (!current()) controller.abort(); }, 100);
  const leaving = () => controller.abort();
  if (typeof window !== "undefined") window.addEventListener("pagehide", leaving, { once: true });
  try {
    const source = await choose(controller.signal);
    return !controller.signal.aborted && current() ? source : null;
  } finally {
    clearInterval(interval);
    if (typeof window !== "undefined") window.removeEventListener("pagehide", leaving);
    controller.abort();
  }
}

/** 📝️ The plain text of a native paste, captured like {@link captureSystemMediaPaste}. */
export function captureSystemPaste(target: EventTarget): () => Promise<string | undefined> {
  const read = captureSystemMediaPaste(target);
  return async () => (await read()).text ?? undefined;
}

/** 🧰️ Pure P5 activation decision: an empty request, or re-requesting the already-active utility, deactivates (null); otherwise the requested utility becomes active. */
export function resolveUtilityActivation(current: string | null | undefined, requested: string): string | null {
  return requested === "" || (current ?? null) === requested ? null : requested;
}
//#endregion 🧰️WindowActionPane
//#endregion ShellHelpers
