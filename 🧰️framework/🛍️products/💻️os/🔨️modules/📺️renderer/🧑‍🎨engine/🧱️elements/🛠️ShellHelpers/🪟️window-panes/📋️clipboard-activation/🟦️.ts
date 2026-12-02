/** 📋️ Window panes, clipboard activation: the clipboard fragment of an effect, the paste action with its retained fragment and the utility activation. */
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

/** 🧷️ Identifies the framework workspace clipboard actions. */
export function isWorkspaceClipboardAction(action: ClipboardActionDescriptor & { readonly commandAddress?: unknown }): boolean {
  return action.commandAddress === undefined && (action.action === "copy" || action.action === "cut" || action.action === "paste");
}

/** 🔃️ Orders clipboard operations by submission through their settled effects. */
export class ClipboardActionQueue {
  #tail: Promise<unknown> | undefined;

  get pending(): boolean {
    return this.#tail !== undefined;
  }

  run<T>(action: ClipboardActionDescriptor & { readonly commandAddress?: unknown }, dispatch: (clipboard: boolean) => Promise<T>): Promise<T> {
    if (!isWorkspaceClipboardAction(action)) return dispatch(false);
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

/** 🌐️ Plain-text document fragment for text that arrived from outside the application. */
export function externalTextFragment(text: string): unknown {
  return { schema: "text.plain", mediaType: { class: "text", form: "document" }, dslText: text, sourceApp: "system-clipboard", label: "" };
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
export function pasteActionWithRetainedFragment<T extends ClipboardActionDescriptor>(action: T, fragment: unknown | undefined, systemText?: string): T {
  if (action.action !== "paste") return action;
  const { [SYSTEM_TEXT_ARG]: carried, ...base } = argsRecord(action);
  const hadCarried = SYSTEM_TEXT_ARG in argsRecord(action);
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

async function publishSystemClipboardText(lane: string): Promise<boolean> {
  try {
    if (typeof navigator === "undefined" || navigator.clipboard?.writeText === undefined) return false;
    await navigator.clipboard.writeText(lane);
    return true;
  } catch {
    return false;
  }
}

/** 📤️ Publishes the text lane of a copied fragment to the system clipboard, best effort (a refused write keeps the retained copy working); a paste reads the clipboard only after this settled, so it never sees the previous copy. */
export function writeSystemClipboardText(fragment: unknown): Promise<boolean> {
  const lane = fragmentTextLane(fragment);
  if (lane === undefined || lane === "") return Promise.resolve(false);
  const generation = ++systemWriteGeneration;
  const write = pendingSystemWrites.then(() => publishSystemClipboardText(lane));
  pendingSystemWrites = write.then(succeeded => {
    latestSystemWriteSucceeded = succeeded;
    settledSystemWriteGeneration = generation;
    return succeeded;
  });
  return pendingSystemWrites;
}

type ArmedPaste = { readonly cancel: () => void };
let armedPaste: ArmedPaste | undefined;

/** 📥️ Lets the browser raise its `paste` event for a paste shortcut and runs once with its plain text (no permission prompt), or with undefined when no event arrives in time. */
export function armSystemPaste(target: EventTarget, run: (systemText: string | undefined) => void, waitMs: number = SYSTEM_PASTE_WAIT_MS): void {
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
    const text = (event as ClipboardEvent).clipboardData?.getData("text/plain");
    finish(text === undefined || text === "" ? undefined : text);
  };
  const timer = setTimeout(() => finish(undefined), waitMs);
  const self: ArmedPaste = { cancel: () => finish(undefined) };
  armedPaste = self;
  target.addEventListener("paste", onPaste);
}

/** 🕰️ Captures native paste immediately and reads it after preceding shortcuts settle, rejecting text captured across a workspace clipboard publication. */
export function captureSystemPaste(target: EventTarget): () => Promise<string | undefined> {
  const generation = systemWriteGeneration;
  const settledAtCapture = settledSystemWriteGeneration === generation;
  const captured = new Promise<string | undefined>(resolve => armSystemPaste(target, resolve));
  return async () => {
    const text = await captured;
    return settledAtCapture && systemWriteGeneration === generation ? text : undefined;
  };
}

/** 🧰️ Pure P5 activation decision: an empty request, or re-requesting the already-active utility, deactivates (null); otherwise the requested utility becomes active. */
export function resolveUtilityActivation(current: string | null | undefined, requested: string): string | null {
  return requested === "" || (current ?? null) === requested ? null : requested;
}
//#endregion 🧰️WindowActionPane
//#endregion ShellHelpers
