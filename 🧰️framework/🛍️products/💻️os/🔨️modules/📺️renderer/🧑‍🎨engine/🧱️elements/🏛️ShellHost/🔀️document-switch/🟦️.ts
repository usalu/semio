/** 🔀️ The one document switch of the shell: from the moment another document is chosen until it is shown, no input of a
 * person reaches the old one. A later choice supersedes the running one and aborts it.
 * @see ./🔣️.json */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

export const DOCUMENT_SWITCH_CONTRACT_V1 = contract;

/** 🛑️ A person kept the current drawing when asked before discarding it. */
export class DocumentSwitchDiscardCancelledV1 extends Error {}

/** 🧭️ Turns only the explicit discard refusal into the caller’s cancelled outcome. */
export async function withDocumentSwitchCancellationV1<T>(work: () => Promise<T>, cancelled: () => T): Promise<T> {
  try { return await work(); } catch (error) { if (error instanceof DocumentSwitchDiscardCancelledV1) return cancelled(); throw error; }
}

/** 🧾️ `track` counts one load that brings the document in and answers how to report it done; `settled` waits for every counted load and says whether all of them brought their document in. */
export type DocumentSwitchV1 = Readonly<{ name: string; signal: AbortSignal; track(): (loaded: boolean) => void; settled(): Promise<boolean>; cancel(): void; end(): void }>;
/** 🗂️ `occupy` counts a report the program is still answering, until the returned release: a document chosen meanwhile waits for it, because a load that meets an unfinished answer never advances. */
export type DocumentSwitchesV1 = Readonly<{ occupy(): () => void; occupied(): boolean; current(): DocumentSwitchV1 | null; begin(name: string, cause?: "chosen" | "covering"): DocumentSwitchV1; choiceMark(): Readonly<{ running: boolean; made: number }>; subscribe(listener: () => void): () => void }>;
export type DocumentSwitchAdmissionV1 = "pass" | "drop" | "refuse";

/** 🫧️ What the page sends by itself when another document takes a pane's place (focus lost, capture lost, the pointer leaving or moving with no button held): it carries nobody's intention,
 * so it is dropped without a word. A press, a key, the wheel, a drop and a paste are not among them. */
export function automaticConsequenceV1(action: string, args?: unknown): boolean {
  if (contract.automaticActions.includes(action)) return true;
  return /PointerMove$/u.test(action) && !(Number((args as Readonly<{ buttons?: unknown }> | null | undefined)?.buttons) > 0);
}

/** 🚦️ What a running switch does to one input: the program's own follow-ups and cancellations pass, ephemeral chrome notes and ticks are dropped, everything a person does is refused in words. */
export function documentSwitchAdmissionV1(input: Readonly<{ action: string; origin: string; cancellation: boolean; args?: unknown }>): DocumentSwitchAdmissionV1 {
  if (input.cancellation) return "pass";
  if (automaticConsequenceV1(input.action, input.args)) return "drop";
  if (contract.passingActions.includes(input.action)) return "pass";
  if (contract.droppedActions.includes(input.action) || contract.droppedOrigins.includes(input.origin)) return "drop";
  return contract.passingOrigins.includes(input.origin) ? "pass" : "refuse";
}

/** 🗣️ Whether a person has to be told that an input was dropped: anything they chose outside the covered canvas. A stroke on the
 * canvas lies under the cover, and what the program or the clock sends is nobody's choice. */
export const toldWhenDroppedV1 = (action: string, origin: string): boolean => !contract.automaticActions.includes(action) && !contract.passingOrigins.includes(origin) && !contract.droppedOrigins.includes(origin) && !contract.droppedActions.includes(action) && !contract.waitingReports.includes(action) && !/(Pointer(Down|Move|Up|Cancel)|Wheel)$/.test(action);

/** ⏲️ What a held command still needs when the opening ends: `live` says the press that asked for it still counts (a file
 * dialog opens only shortly after one), and `tell` says in words that it was not carried out. */
export type HeldCommandV1 = Readonly<{ live(): boolean; tell(): void }>;

type DeclaredCommandsV1 = Readonly<{ commands?: readonly Readonly<{ id: string; kind: string }>[]; modes?: readonly Readonly<{ commands?: readonly Readonly<{ id: string; kind: string }>[] }>[] }>;

/** 🫴️ Whether a command given during an opening is held until the drawing is there: one the shell carries out by reading the
 * document or by asking the person first, never one that edits what they have not seen. */
export function heldForOpeningV1(app: DeclaredCommandsV1, actionId: string): boolean {
  return [...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])].some((command) => command.id === actionId && contract.heldCommandKinds.includes(command.kind));
}

type OpeningOwner = Readonly<{
  program: string;
  windowId: string | null;
  currentProgram: () => string | null;
  windowIsCurrent: () => boolean;
}>;

/** 🚪️ The one state of an opening, from the person's choice (or the start) to the camera the program confirms: the cover shows it
 * and the input gate obeys it, so both begin and end together. A choice of state made meanwhile is kept, the last of each kind per owner,
 * and delivered when it ends. So is a held `command` (see {@link heldForOpeningV1}), for the program it was given to, as long
 * as its press still counts; otherwise it is said not to have been carried out. */
export function createOpeningStateV1(): Readonly<{ active(): boolean; subscribe(listener: () => void): () => void; begin(): void; hold(): () => void; keep(kind: string, deliver: () => void, owner?: OpeningOwner, command?: HeldCommandV1): boolean; answers(claims: OpeningKeyClaimsV1): () => void; key(event: KeyboardEvent): "pass" | "swallow"; end(): void }> {
  let open = false, holds = 0, owed = false, program: OpeningKeyClaimsV1 | null = null;
  const listeners = new Set<() => void>(), kept = new Map<string, () => void>();
  const become = (next: boolean): void => {
    if (open === next) return;
    open = next;
    for (const listener of [...listeners]) listener();
  };
  const end = (): void => {
    if (holds > 0) { owed = open; return; }
    owed = false;
    become(false);
    const due = [...kept.values()];
    kept.clear();
    for (const deliver of due) deliver();
  };
  return Object.freeze({
    active: () => open,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    begin: () => { owed = false; become(true); },
    hold() {
      let held = true;
      holds++;
      return () => {
        if (!held) return;
        held = false;
        if (--holds === 0 && owed) end();
      };
    },
    answers(claims: OpeningKeyClaimsV1) {
      program = claims;
      return () => { if (program === claims) program = null; };
    },
    key: (event: KeyboardEvent) => coveredKeyV1(event, open, program),
    keep(kind: string, deliver: () => void, owner?: OpeningOwner, command?: HeldCommandV1) {
      const scope = Object.hasOwn(contract.keptChoices, kind) ? contract.keptChoices[kind as keyof typeof contract.keptChoices] : command && "program";
      if (!open || scope === undefined) return false;
      if (scope === "shell") {
        kept.set(kind, deliver);
        return true;
      }
      if (!owner?.program || (scope === "window" && !owner.windowId)) return false;
      const key = JSON.stringify([kind, owner.program, scope === "window" ? owner.windowId : null]);
      kept.set(key, () => {
        if (scope === "window" && !owner.windowIsCurrent()) return;
        if (owner.currentProgram() !== owner.program) return;
        if (command && !command.live()) command.tell();
        else deliver();
      });
      return true;
    },
    end,
  });
}

/** ⌨️ What the shell says a key would do while the view is covered: a shortcut of the `chrome` around the document, a
 * `choice` the opening keeps (a tool, a utility or a held command), a `command` that edits the document, or nothing it
 * knows; `tell` says in words that a key was not carried out. */
export type OpeningKeyClaimsV1 = Readonly<{ claim(event: KeyboardEvent): "chrome" | "choice" | "command" | null; tell(): void }>;

/** 🚦️ What the cover does with one key: a chrome shortcut touches no document and passes. A choice made during an opening
 * passes on to the program's dispatcher, whose input the opening keeps and delivers when the view is ready. A command that
 * edits is not kept, because it would edit a document the person has not seen yet, and is said so. A key still held from
 * before the cover only repeats and is left unsaid. */
export function coveredKeyV1(event: KeyboardEvent, opening: boolean, claims: OpeningKeyClaimsV1 | null): "pass" | "swallow" {
  if (event.repeat) return "swallow";
  const claim = claims?.claim(event) ?? null;
  if (claim === "chrome" || (claim === "choice" && opening)) return "pass";
  if (claim !== null) claims!.tell();
  return "swallow";
}

/** 🧘️ Gives a program that just took a document a short time to come to rest before the first camera report; it never refuses. */
export async function calmBeforeCameraV1(program: Parameters<typeof quietAfterLoadV1>[0], instanceId: number, opening: Readonly<{ calm: number; busy: boolean }>): Promise<void> {
  if (opening.busy) await new Promise<void>((resolve) => setTimeout(resolve, opening.calm));
  else await quietAfterLoadV1(program, instanceId, opening.calm);
}

/** 🏭️ One register of running switches. */
export function createDocumentSwitchesV1(): DocumentSwitchesV1 {
  let current: DocumentSwitchV1 | null = null;
  const listeners = new Set<() => void>();
  let choosing = false, made = 0, running = 0;
  const publish = (next: DocumentSwitchV1 | null, chosen = false): void => {
    if (chosen || choosing) made++;
    choosing = chosen;
    current = next;
    for (const listener of [...listeners]) listener();
  };
  return Object.freeze({
    occupy() {
      let held = true;
      running++;
      return () => {
        if (held) running--;
        held = false;
      };
    },
    occupied: () => running > 0,
    current: () => current,
    choiceMark: () => ({ running: choosing, made }),
    begin(name: string, cause: "chosen" | "covering" = "chosen"): DocumentSwitchV1 {
      current?.cancel();
      const abort = new AbortController();
      let tracked = 0, pending = 0, failed = false;
      const waiters = new Set<() => void>();
      const wake = (): void => { for (const waiter of [...waiters]) waiter(); };
      abort.signal.addEventListener("abort", wake, { once: true });
      const own: DocumentSwitchV1 = Object.freeze({
        name,
        signal: abort.signal,
        track: () => {
          tracked++;
          pending++;
          wake();
          let done = false;
          return (loaded: boolean) => {
            if (done) return;
            done = true;
            pending--;
            failed ||= !loaded;
            wake();
          };
        },
        settled: () => new Promise<boolean>((resolve) => {
          let announce: ReturnType<typeof setTimeout> | undefined;
          const check = (): void => {
            if (!abort.signal.aborted && (pending > 0 || (tracked === 0 && announce !== undefined))) return;
            waiters.delete(check);
            clearTimeout(announce);
            resolve(!abort.signal.aborted && !failed);
          };
          if (tracked === 0) announce = setTimeout(() => { announce = undefined; check(); }, contract.loadAnnounceGraceMs);
          waiters.add(check);
          check();
        }),
        cancel: () => abort.abort(new DOMException("document-switch.cancelled", "AbortError")),
        end: () => { if (current === own) publish(null); },
      });
      publish(own, cause === "chosen");
      return own;
    },
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  });
}

/** 🫥️ Holds a person's input back, visibly, while the shown document is loaded or merged, unless a switch already does; the
 * cover's cancel aborts the signal the load is given. */
export async function coveredLoadV1<Result>(switches: DocumentSwitchesV1, load: (signal: AbortSignal) => Promise<Result>, outer?: AbortSignal): Promise<Result> {
  if (switches.current() !== null) return load(outer ?? new AbortController().signal);
  const covering = switches.begin("", "covering");
  try {
    return await load(outer === undefined ? covering.signal : AbortSignal.any([outer, covering.signal]));
  } finally {
    covering.end();
  }
}

/** ⏳️ Holds a choice of another document until nothing opens the shown one any more, so it never cancels that load or
 * is overwritten by it; `false` when that did not happen within `patience`, and the choice has to be said to have failed. */
export async function choiceAfterOpeningV1(switches: DocumentSwitchesV1, opening: () => boolean, patience = 20_000, pause: (milliseconds: number) => Promise<unknown> = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds))): Promise<boolean> {
  for (let waited = 0; opening() || switches.occupied() || switches.current()?.name === ""; waited += 50) {
    if (waited >= patience) {
      if (opening()) return false;
      const covering = switches.current();
      covering?.cancel();
      covering?.end();
      return true;
    }
    await pause(50);
  }
  return true;
}

/** ✋️ The sentence for a person whose change a load ended (`document.replaced`) or refused (`document.loading`), or whose
 * work the program gave up as stalled; `null` for anything else, so camera and pointer moves (`interactive-job.worker-idle`)
 * stay silent. `name` is the action's own name, when the shell knows it. */
export function loadInterruptionTextV1(code: string, origin: string, locale: string, name = ""): string | null {
  if (origin !== "user") return null;
  if (code === "interactive-job.worker-stalled") return documentSwitchTextV1(locale, name === "" ? "stalled" : "stalledNamed", name);
  return code === "document.loading" || code === "document.replaced" ? documentSwitchTextV1(locale, "interrupted") : null;
}

/** 🚧️ What the opening of the shown document does to one input: nothing a person or a tick does reaches the program, and
 * nothing is queued, since it was aimed at a picture that was not there yet. A press dropped this way takes its moves and its
 * release with it, even when they arrive after the opening ended. The program's own follow-ups and cancellations pass. */
export function createOpeningInputGateV1(): (input: Readonly<{ action: string; origin: string; cancellation: boolean }>, opening: boolean) => "pass" | "drop" {
  let strayed = false;
  return (input, opening) => {
    if (opening) {
      if (input.cancellation || (contract.passingOrigins.includes(input.origin) && !contract.passingActions.includes(input.action))) return "pass";
      strayed ||= input.action.endsWith("PointerDown");
      return "drop";
    }
    if (input.action.endsWith("PointerDown")) strayed = false;
    if (!strayed || !(input.action.endsWith("PointerMove") || input.action.endsWith("PointerUp"))) return "pass";
    strayed = !input.action.endsWith("PointerUp");
    return "drop";
  };
}

/** 📷️ A state report: what a view says about itself only when it changes, so it must never be dropped. */
export const documentStateReportV1 = (action: string): boolean => contract.stateReports.includes(action);

/** 🗂️ A view observation delivered after document opening without confirming the opening camera. */
export const documentWaitingReportV1 = (action: string): boolean => contract.waitingReports.includes(action);

/** 📷️ Holds the latest state report of each view while the shown document opens: `after` answers `true` when a report is still
 * the latest once nothing opens any more, and `pending` says that one of a program instance (the first part of its view) is
 * still to be delivered, so no input to it overtakes the report, while one left waiting for an instance the person has left
 * closes nothing. */
export function createHeldReportsV1(pause: (milliseconds: number) => Promise<unknown> = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds))): Readonly<{ after(view: string, opening: () => boolean): Promise<boolean>; pending(instanceId?: number): boolean }> {
  const latest = new Map<string, symbol>();
  return Object.freeze({
    pending: (instanceId?: number) => (instanceId === undefined ? latest.size > 0 : [...latest.keys()].some((view) => view.startsWith(`${instanceId}:`))),
    async after(view: string, opening: () => boolean): Promise<boolean> {
      const report = Symbol();
      latest.set(view, report);
      while (opening() && latest.get(view) === report) await pause(50);
      if (latest.get(view) !== report) return false;
      latest.delete(view);
      return true;
    },
  });
}

/** 🤫️ How long the gate waits for a program to be quiet after a load before the start's net takes over. */
export const QUIET_AFTER_LOAD_MS_V1 = 5_000;

/** 🤫️ Has the program polled, after a load, until its own answer is "no more work": an operation admitted before that can
 * stay unadmitted for ever. A program that does not get there within `limit` is said so and left to the start's net. */
export async function quietAfterLoadV1(program: Readonly<{ calmAfterLoad?(instanceId: number, limit: number): Promise<boolean> }> | undefined, instanceId: number, limit = QUIET_AFTER_LOAD_MS_V1): Promise<boolean> {
  const calm = (await program?.calmAfterLoad?.(instanceId, limit)) ?? true;
  if (!calm) console.warn(`[os-shell] load.not-calm: instance ${instanceId} still answers more-work after ${limit} ms`);
  return calm;
}

export function documentSwitchTextV1(locale: string, word: keyof typeof contract.labels, name = ""): string {
  return localizedLabelTextV1(contract.labels[word], locale).replaceAll("{name}", () => name);
}

/** 🎯️ Whether a cover that goes away gives the focus back to where it was taken from: only when nobody has moved it on,
 * so a list or a form a person opened meanwhile outside the cover stays open. */
export const returnsFocusV1 = <Node,>(active: Node | null, body: Node | null, cover: Readonly<{ contains(node: Node): boolean }> | null): boolean => active === null || active === body || (cover?.contains(active) ?? false);
