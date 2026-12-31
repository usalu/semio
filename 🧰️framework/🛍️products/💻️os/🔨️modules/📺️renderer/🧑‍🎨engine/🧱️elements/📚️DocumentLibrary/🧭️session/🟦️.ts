import { BROWSER_STORE_POLICY_V1, type BrowserEntryV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";

export const BROWSER_LAST_DOCUMENT_KEY_V1 = `${BROWSER_STORE_POLICY_V1.name}:last`;
type LastDocumentStorageV1 = () => Pick<Storage, "getItem" | "setItem" | "removeItem"> | undefined;

/** 🧭️ Reads the optional last drawing, including a tab-only hint retained for recovery. */
export function readLastDocumentV1(local: LastDocumentStorageV1, session?: LastDocumentStorageV1): string | null {
  for (const storage of [session, local]) {
    try { const value = storage?.()?.getItem(BROWSER_LAST_DOCUMENT_KEY_V1); if (value != null) return value; } catch {}
  }
  return null;
}

/** 💾️ Remembers a drawing without making its opening depend on browser preference storage. */
export function writeLastDocumentV1(local: LastDocumentStorageV1, id: string, session?: LastDocumentStorageV1): boolean {
  try {
    const storage = local();
    if (storage !== undefined) {
      storage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id);
      try { session?.()?.removeItem(BROWSER_LAST_DOCUMENT_KEY_V1); } catch { try { session?.()?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id); } catch {} }
      return readLastDocumentV1(local, session) === id;
    }
  } catch {}
  try { const storage = session?.(); if (storage !== undefined) { storage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id); return readLastDocumentV1(local, session) === id; } } catch {}
  return false;
}

const RECOVERY_INTENT_KEY_V1 = `${BROWSER_LAST_DOCUMENT_KEY_V1}:recovery`;
const VOLATILE_STORAGE_V1 = Symbol.for("semio.storage.volatile");

/** 🧪️ Checks that this tab can retain and remove a recovery hint without installing a target. */
export function recoveryIntentAvailableV1(session: LastDocumentStorageV1): boolean {
  const key = `${RECOVERY_INTENT_KEY_V1}:probe`;
  try {
    const storage = session();
    if (!storage || (storage as { readonly [key: symbol]: unknown })[VOLATILE_STORAGE_V1] === true) return false;
    try {
      storage.setItem(key, "1");
      if (storage.getItem(key) !== "1") return false;
      storage.removeItem(key);
      return storage.getItem(key) === null;
    } finally { try { storage.removeItem(key); } catch {} }
  } catch { return false; }
}

/** 🛟️ Keeps a one-use recovery target in this tab, independent of the shared recent drawing. */
export function rememberRecoveryIntentV1(session: LastDocumentStorageV1, id: string): boolean {
  try {
    const storage = session();
    if (!storage || !id || (storage as { readonly [key: symbol]: unknown })[VOLATILE_STORAGE_V1] === true) return false;
    storage.removeItem(RECOVERY_INTENT_KEY_V1);
    if (storage.getItem(RECOVERY_INTENT_KEY_V1) !== null) return false;
    storage.setItem(RECOVERY_INTENT_KEY_V1, id);
    return storage.getItem(RECOVERY_INTENT_KEY_V1) === id;
  } catch { return false; }
}

/** 🎟️ Takes the target once; an inaccessible or unremovable hint cannot direct startup. */
export function takeRecoveryIntentV1(session: LastDocumentStorageV1, expected?: string): string | null {
  try {
    const storage = session(), id = storage?.getItem(RECOVERY_INTENT_KEY_V1);
    if (!storage || !id || (storage as { readonly [key: symbol]: unknown })[VOLATILE_STORAGE_V1] === true || (expected !== undefined && id !== expected)) return null;
    storage.removeItem(RECOVERY_INTENT_KEY_V1);
    return storage.getItem(RECOVERY_INTENT_KEY_V1) === null ? id : null;
  } catch { return null; }
}

export type BrowserDocumentRoleV1 = "editor" | "viewer";

/** 🧭️ The document a page starts with, decided before any program runs: the last opened one, else the most recently changed, else `null` for a new one. */
export function chooseStartupDocumentV1(documents: readonly BrowserEntryV1[], last: string | null, schema: string): BrowserEntryV1 | null {
  const fitting = documents.filter((entry) => !entry.deleted && (entry.schema === "" || entry.schema === schema));
  return fitting.find((entry) => entry.id === last) ?? [...fitting].sort((a, b) => b.changedAt - a.changedAt)[0] ?? null;
}

/** 🤝️ Waits for a document to be ready to leave this tab, never longer than `budget`: `settled` when every given input ran and nothing stayed unstored for half a second, `cut` when an input did not finish but all is stored, `unsaved` when something is not stored. */
export async function settleForHandoverV1(port: Readonly<{ quiesce(): Promise<unknown>; unsaved(): boolean; pause(milliseconds: number): Promise<unknown>; now(): number; budget: number }>): Promise<"settled" | "cut" | "unsaved"> {
  const deadline = port.now() + port.budget;
  for (let quiet = 0; quiet < 5; ) {
    const left = deadline - port.now();
    if (left <= 0) return port.unsaved() ? "unsaved" : "cut";
    await port.pause(100);
    const drained = await Promise.race([port.quiesce().then(() => true, () => true), port.pause(Math.max(0, deadline - port.now())).then(() => false)]);
    quiet = drained && !port.unsaved() ? quiet + 1 : 0;
  }
  return "settled";
}

/** 🛟️ Keeps what a program shows apart, before the stored document is loaded over it: input is covered, given input is
 * waited for (never longer than `patience`), and a program that differs from what is about to be loaded, and from the copy
 * kept last, is kept and named. Answers
 * how to uncover, or `null` when nothing could be kept and the load must not happen. A load that was cancelled or whose
 * program is no longer held keeps nothing and says nothing. */
export async function keepUnmergedV1(port: Readonly<{ stored: Uint8Array; patience: number; last: { drawn?: Uint8Array }; signal: AbortSignal; current(): boolean; cover(): () => void; quiesce(): Promise<unknown>; program(): Promise<Uint8Array>; keep(drawn: Uint8Array): Promise<string>; told(name: string): void; failed(): void }>): Promise<(() => void) | null> {
  const uncover = port.cover(), over = () => port.signal.aborted || !port.current();
  const stop = () => { uncover(); return null; };
  try {
    let waited = () => {};
    await Promise.race([port.quiesce().catch(() => {}), new Promise<void>((resolve) => { waited = resolve; setTimeout(resolve, port.patience); port.signal.addEventListener("abort", waited, { once: true }); })]);
    port.signal.removeEventListener("abort", waited);
    if (over()) return stop();
    const drawn = await port.program();
    if (over()) return stop();
    const same = (other: Uint8Array | undefined) => other !== undefined && drawn.length === other.length && drawn.every((byte, index) => byte === other[index]);
    if (!same(port.stored) && !same(port.last.drawn)) {
      port.told(await port.keep(drawn));
      port.last.drawn = drawn;
    }
    return uncover;
  } catch (error) {
    if (over()) return stop();
    console.error("[os-shell] what was drawn could not be kept apart", error);
    uncover();
    port.failed();
    return null;
  }
}

/** 🧷️ Stores what was drawn as its own drawing together with the byte files it names; a program that was retired or a refused
 * write leaves no drawing behind. */
export async function storeRecoveredV1(port: Readonly<{ create(): Promise<string>; references(key: string): Promise<readonly string[]>; current(): boolean; write(key: string, references: readonly string[]): Promise<Readonly<{ ok: true } | { ok: false; reason: string }>>; discard(key: string): Promise<void> }>): Promise<void> {
  const key = await port.create();
  try {
    const references = await port.references(key);
    if (!port.current()) throw new Error("browser-document.program-retired");
    const written = await port.write(key, references);
    if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
  } catch (error) {
    await port.discard(key);
    throw error;
  }
}

/** 🌱️ Keeps the shown state as a new drawing whose history starts here, with the images of the drawing it came from,
 * and opens it; the old drawing is not touched. */
export async function freshHistoryV1(port: Readonly<{ current(): boolean; fresh(): Promise<Uint8Array>; references(): Promise<readonly string[]>; keep(archive: Uint8Array, references: readonly string[]): Promise<string>; open(key: string, assertCurrent: () => void): Promise<void>; discard(key: string): Promise<void> }>): Promise<string> {
  let retired = false;
  const assertCurrent = () => { retired ||= !port.current(); if (retired) throw new Error("fresh-history.source-retired"); };
  assertCurrent();
  const archive = await port.fresh();
  assertCurrent();
  const references = await port.references();
  assertCurrent();
  const key = await port.keep(archive, references);
  try {
    assertCurrent();
    await port.open(key, assertCurrent);
    return key;
  } catch (error) {
    await port.discard(key);
    throw error;
  }
}

/** 🔏️ What a drawing kept in this browser does with a request to check in: the shell's own requests are dropped, a person's is
 * answered in words, everything else passes. A drawing with a check-in takes unusually long to open. */
export function checkInHeldBackV1(input: Readonly<{ controllerId: string; action: string; args?: unknown }>, keptInBrowser: boolean): "pass" | "drop" | "say" {
  const submit = input.controllerId === "framework.checkin" && input.action === "submit";
  if (!keptInBrowser || (input.action !== "commitCheckpoint" && !submit)) return "pass";
  return (input.args as { readonly message?: unknown } | null | undefined)?.message === "auto" ? "drop" : "say";
}

/** 🚑️ Whether a stored drawing failed to load, stalled or refused by its program: the person then gets the ways out. */
export const drawingFailedToLoadV1 = (error: unknown): boolean => ["DocumentArchiveStalledError", "DocumentArchiveFaultError"].includes((error as { readonly name?: unknown } | null | undefined)?.name as string);

/** 🧨️ A fault a test build forces on an opening: camera reports it never answers, or a program that never comes to rest. */
export type OpeningFaultV1 = Readonly<{ swallows(report: number): boolean; busy: boolean }>;

/** 🧨️ The fault this opening of a test build takes. `local` names it as `<swallow-first|swallow-second|busy>@<start|later|every>`;
 * all but `every` strike once in a page session, a reload included. */
export function takeOpeningFaultV1(local: Pick<Storage, "getItem"> | undefined, session: Pick<Storage, "getItem" | "setItem"> | undefined, opening: "start" | "later"): OpeningFaultV1 | null {
  const [fault, at] = (local?.getItem("semio-test:opening-fault") ?? "").split("@");
  if (fault !== "swallow-first" && fault !== "swallow-second" && fault !== "busy") return null;
  if (at !== "every") {
    if (at !== opening || session?.getItem("semio-test:opening-fault-used")) return null;
    session?.setItem("semio-test:opening-fault-used", `${fault}@${at}`);
  }
  return { swallows: (report) => (fault === "swallow-first" && report === 0) || (fault === "swallow-second" && report === 1), busy: fault === "busy" };
}

/** 🫀️ The bounds of a start: the shell binds the started program, the program answers its first message, the picture is
 * there; a page reloads itself at most once within `again`. */
export const START_WATCH_V1 = { bound: 20_000, delivery: 180_000, answer: 150_000, picture: 180_000, again: 600_000, calm: 5_000, switchCalm: 1_000 } as const;

/** ⏳️ A drawing that stalled takes no input while nothing of it could be saved: the opening ends at once only where its document already stores changes, and otherwise when the answer
 * and the picture arrive after all, which also takes the message away. */
export function openingAfterStallV1(port: Readonly<{ changed: boolean; answered: Promise<unknown>; shown: Promise<unknown>; superseded(): boolean; end(): void; clear(): void }>): void {
  if (port.changed) port.end();
  void Promise.all([port.answered, port.shown]).then(() => {
    if (port.superseded()) return;
    port.end();
    port.clear();
  }, () => undefined);
}

/** 🌒️ A wait that runs only while the page is looked at: a page in a background tab draws nothing and is slowed down, so none of that time says anything about its program. */
export function visibleWaitV1(milliseconds: number, page: Readonly<{ hidden(): boolean; subscribe(listener: () => void): () => void }>, step: (milliseconds: number) => Promise<void> = (span) => new Promise((resolve) => setTimeout(resolve, span))): Promise<void> {
  const slice = 1_000;
  return (async () => {
    for (let seen = 0; seen < milliseconds; ) {
      if (page.hidden()) {
        await new Promise<void>((resolve) => { const stop = page.subscribe(() => { if (page.hidden()) return; stop(); resolve(); }); });
        continue;
      }
      const span = Math.min(slice, milliseconds - seen);
      await step(span);
      if (!page.hidden()) seen += span;
    }
  })();
}

/** 🚪️ When an opening is over, whatever its windows can report: the program has the document open and the picture is there. A tab that only shows the document waits for no picture report at all,
 * since nothing in it can be edited or lost, and no camera is asked of a window whose program does not report one. */
export function openingOverV1(port: Readonly<{ answered: Promise<unknown>; shown: Promise<unknown>; viewer(): boolean; superseded(): boolean; end(): void }>): void {
  void port.answered.then(() => (port.viewer() ? undefined : port.shown)).then(() => {
    if (!port.superseded()) port.end();
  }, () => undefined);
}

/** 🔭️ A tab that only shows a document follows the tab that edits it: once the stored drawing stopped changing for `quiet`, it is shown anew. Answers how to stop following. */
export function followNewerV1(port: Readonly<{ id: string; opened: number; subscribe(listener: (change: Readonly<{ id: string; revision: number | null }>) => void): () => void; head(): Promise<number | null>; show(): void; quiet: number; delay(run: () => void, milliseconds: number): () => void }>): () => void {
  let cancel: (() => void) | undefined, live = true, latest = port.opened;
  const notice = (revision: number | null) => {
    if (!live || revision === null || revision <= latest) return;
    latest = revision;
    cancel?.();
    cancel = port.delay(() => { cancel = undefined; if (live) port.show(); }, port.quiet);
  };
  const stop = port.subscribe((change) => { if (change.id === port.id) notice(change.revision); });
  void port.head().then(notice, (error: unknown) => { if (live) console.error("[os-shell] the viewer could not read the stored revision", error); });
  return () => {
    live = false;
    cancel?.();
    stop();
  };
}

/** 🫀️ The two signs only a living program gives after a start: it completed the first state report delivered to it
 * (`answer`), and it presented the scene of its document to a canvas (`present`), an empty one included. */
export function createStartSignsV1(fault: OpeningFaultV1 | null = null, calm: number = START_WATCH_V1.calm) {
  let proven = false;
  let deliver!: () => void, answer!: () => void, present!: () => void;
  const delivered = new Promise<void>((resolve) => { deliver = resolve; }), answered = new Promise<void>((resolve) => { answer = resolve; }), presented = new Promise<void>((resolve) => { present = resolve; });
  const reports: Promise<boolean>[] = [];
  /** 📮️ One report on its way: the guest confirms it, leaves it unconfirmed, or it is refused for a reason of its own. */
  const report = () => {
    const swallowed = fault?.swallows(reports.length) === true;
    let settle!: (confirmed: boolean) => void, settled = false;
    reports.push(new Promise<boolean>((resolve) => { settle = (confirmed) => { settled = true; resolve(confirmed); }; }));
    deliver();
    if (swallowed) return Object.freeze({ confirm: () => {}, fail: () => {}, dismiss: () => {} });
    return Object.freeze({ confirm: () => { if (settled) return; settle(true); proven = true; answer(); }, fail: () => settle(false), dismiss: () => settle(true) });
  };
  const confirmed = () => Promise.all(reports).then((all) => all.every(Boolean));
  return Object.freeze({ delivered, answered, presented, deliver: () => deliver(), answer: () => answer(), present: () => present(), report, confirmed, reported: () => reports.length > 0, calm, hasAnswered: () => proven, busy: fault?.busy === true });
}
/** 🩺️ Watches one opening, the start's included, for a sign of life. A program that stays silent while nothing was changed makes the page reload once;
 * a changed document, a second time, or a start the shell never binds gets the way out instead. A refused window is a sign of life: it says so itself,
 * and it never holds the rest of the app or reloads the page. */
export async function watchStartV1(port: Readonly<{ bound: Promise<unknown>; delivered: Promise<unknown>; answered: Promise<unknown>; shown: Promise<unknown>; refused: Promise<unknown>; confirmed(): Promise<boolean>; camera(): boolean; changed(): boolean; superseded(): boolean; stored(): boolean | Promise<boolean>; wait(milliseconds: number): Promise<unknown>; now(): number; reloadedAt(): number | null; reload(at: number): void; stuck(): void; log(line: string): void }>): Promise<"alive" | "reloaded" | "stuck" | "superseded"> {
  const within = (sign: Promise<unknown>, milliseconds: number) => Promise.race([sign.then(() => true, () => false), port.wait(milliseconds).then(() => false)]);
  const give = (why: string): "stuck" | "superseded" => {
    if (port.superseded()) return "superseded";
    port.log(`start.stuck: ${why}`);
    port.stuck();
    return "stuck";
  };
  if (!(await within(port.bound, START_WATCH_V1.bound))) return give("the shell never bound the started program");
  const judged = Promise.all([
    within(port.delivered, START_WATCH_V1.delivery).then((delivered) => delivered && within(port.answered, START_WATCH_V1.answer)),
    within(port.shown, START_WATCH_V1.picture),
  ]);
  const signs = await Promise.race([judged, port.refused.then(() => null)]);
  if (signs === null) {
    if (port.superseded()) return "superseded";
    port.log("start.window-refused: the program lives, its refused window says why");
    return "alive";
  }
  const [answered, shown] = signs;
  if (!port.camera()) return port.superseded() ? "superseded" : "alive";
  if (answered && shown) {
    await port.wait(START_WATCH_V1.answer);
    if (await Promise.race([within(port.confirmed().then((all) => (all ? true : Promise.reject())), START_WATCH_V1.answer), port.refused.then(() => true)])) return port.superseded() ? "superseded" : "alive";
  }
  if (port.superseded()) return "superseded";
  const why = !answered ? "no answer" : !shown ? "no picture" : "a report was left unconfirmed";
  if (port.changed()) return give(`${why}, and the document was changed`);
  const stored = await port.stored();
  if (port.superseded()) return "superseded";
  if (port.changed()) return give(`${why}, and the document was changed`);
  if (!stored) return give(`${why}, and the document is not stored`);
  const before = port.reloadedAt(), at = port.now();
  if (before !== null && at - before < START_WATCH_V1.again) return give(`${why}, again after a reload`);
  port.log(`start.reloaded: ${why}`);
  port.reload(at);
  return "reloaded";
}

/** 🖼️ The image hashes the store worker last announced for each document, so a file can carry them even when nothing could be stored. */
export function browserReferenceBookV1(channel: Readonly<{ addEventListener(type: "message", listener: (event: { data: unknown }) => void): void }> | undefined): (id: string) => readonly string[] {
  const held = new Map<string, readonly string[]>();
  channel?.addEventListener("message", (event) => {
    const data = event.data as { document?: unknown; references?: unknown } | null;
    if (typeof data?.document === "string" && Array.isArray(data.references)) held.set(data.document, data.references.filter((hash): hash is string => typeof hash === "string"));
  });
  return (id) => held.get(id) ?? [];
}

/** 📷️ Tracks camera reports and the bytes loaded by programs in one shell. */
export function createOpeningSignalsV1() {
  const loadedArchives = new Map<string, Uint8Array>();
  const openedArchives = new Map<string, Uint8Array>();

  /** 📖️ The stored bytes a program last loaded to the end, as against bytes it produced itself. */
  const loadedBytesV1 = (program: string): Uint8Array | undefined => openedArchives.get(program);

  /** 📌️ Notes the stored bytes a program was given before its document was attached. */
  function noteLoadedArchiveV1(program: string, bytes: Uint8Array, loaded = true): void {
    loadedArchives.set(program, bytes);
    if (loaded) openedArchives.set(program, bytes);
    else openedArchives.delete(program);
  }

  /** 🟰️ Whether what is first read back is exactly what the program was given, so there is nothing to merge. Asked once. */
  function takesLoadedArchiveV1(program: string, read: Uint8Array): boolean {
    const held = loadedArchives.get(program);
    loadedArchives.delete(program);
    return held !== undefined && held.length === read.length && held.every((byte, index) => byte === read[index]);
  }

  let signs = createStartSignsV1();
  /** 🫀️ The signs of the opening under way. */
  const currentSignsV1 = () => signs;
  const cameraAskers = new Set<() => void>();
  /** 📷️ A canvas tells how it reports its camera. */
  const onCameraAskedV1 = (report: () => void): (() => void) => {
    cameraAskers.add(report);
    return () => void cameraAskers.delete(report);
  };
  /** 📷️ Asks every canvas to report its camera. */
  const askCameraV1 = (): void => cameraAskers.forEach((report) => report());
  /** 📷️ Whether an opening has a camera to be judged by: a canvas is there, or a report of it was sent. The app's declaration
   * does not tell, since a camera may be declared as an internal action. */
  const cameraThereV1 = (signs: Readonly<{ reported(): boolean }>): boolean => cameraAskers.size > 0 || signs.reported();
  /** 🫀️ Starts the signs of the next opening, before it begins. */
  const renewSignsV1 = (fault: OpeningFaultV1 | null = null, calm: number = START_WATCH_V1.calm) => {
    const { presented, present } = signs;
    return (signs = { ...createStartSignsV1(fault, calm), presented, present });
  };
  return { currentSignsV1, onCameraAskedV1, askCameraV1, cameraThereV1, renewSignsV1, loadedBytesV1, noteLoadedArchiveV1, takesLoadedArchiveV1 };
}
