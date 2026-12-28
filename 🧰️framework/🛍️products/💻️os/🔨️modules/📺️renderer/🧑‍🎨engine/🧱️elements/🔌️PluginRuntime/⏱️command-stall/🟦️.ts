/** ⏱️ Command stall watch: a command turn that holds an actor's serialized ingress lane longer than the contract's
 * `stallBoundMs` (`🔣️.json`) is reported — program, command, start — until it settles, and the person may cancel it:
 * the cancelled turn rejects with `plugin.command-cancelled` and releases the lane, so every later input runs. A held
 * lane is therefore always visible and always escapable, never a silent hold (ticket 26/09/23 S15: a program whose turn
 * waited 20 s behind a busy main thread swallowed every later undo without a trace). The watch starts a turn's clock
 * when the lane STARTS the turn, so a command waiting its turn is never reported.
 *
 * ⛔️ The guest owns the verdict while it still answers turns. The watch covers only what the guest cannot say: a command
 * that returns no turn for `idleBoundMs` (its stage and progress move with every returned turn) is refused, however slow
 * a moving one is. An expendable chrome note is refused at the stall bound, and every turn of a retired document at once.
 * Each rejects like a cancelled turn, so the lane goes on. */

import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

//#region 🧬️Contract
export const COMMAND_STALL_CONTRACT_V1 = contract;

/** 🏷️ What one watched turn is: the actor lane it holds, the program and the command the person asked for. `operation` names the kind of input when it is no declared command (`media-in`, `config-command`, ...) and `stage` reads where the turn is right now (offered ingress page, continuation count and guest status, acknowledgement settle), so a held lane says what it waits for. */
export type CommandStallLabelV1 = Readonly<{ actorId: string; programId: string; commandId: string | null; operation?: string; stage?: () => string; progress?: () => CommandStallProgressV1 | undefined }>;

/** 📶️ Monotone progress of one watched turn: `pages` is determinate (`done` of `total` ingress pages offered); `work` counts the guest's own work units (the cumulative `fuel-used` of its turns) with no total, so a bar built on it is indeterminate and only its counter moves. */
export type CommandStallProgressV1 = Readonly<{ phase: "pages" | "work"; done: number; total?: number }>;

/** 🚧️ One turn that has held its lane past the bound. */
export type CommandStallV1 = CommandStallLabelV1 & Readonly<{ id: number; startedAtMs: number }>;

/** 🛑️ The fault a cancelled turn rejects with. */
export class CommandCancelledErrorV1 extends Error {
  readonly code = contract.cancelledFault;
  readonly stall: CommandStallV1;
  constructor(stall: CommandStallV1) {
    super(`${contract.cancelledFault}: ${stall.programId} ${stall.commandId ?? "interaction"} (${stall.actorId})`);
    this.stall = stall;
  }
}

/** 🕰️ The clock a watch runs on; the real host passes `performance.now` and `setTimeout`. */
export type CommandStallClockV1 = Readonly<{
  now: () => number;
  setTimer: (run: () => void, delayMs: number) => unknown;
  clearTimer: (handle: unknown) => void;
}>;

export type CommandStallWatchV1 = Readonly<{
  /** 🪦️ Refuses every watched turn of an actor whose document is retired. */
  retire(actorId: string): void;
  /** 👂️ Runs `run` as one watched turn; rejects with {@link CommandCancelledErrorV1} when the person cancels it. */
  watch<T>(label: CommandStallLabelV1, run: () => Promise<T>): Promise<T>;
  /** ⏹️ Cancels a reported stall; `false` when it already settled. */
  cancel(id: number): boolean;
  stalls(): readonly CommandStallV1[];
  subscribe(listener: () => void): () => void;
}>;
//#endregion 🧬️Contract

//#region ⏱️Watch
export function createCommandStallWatchV1(clock: CommandStallClockV1, boundMs: number = contract.stallBoundMs): CommandStallWatchV1 {
  let nextId = 0;
  let current: readonly CommandStallV1[] = [];
  const cancellers = new Map<number, () => void>();
  const actors = new Map<number, string>();
  const listeners = new Set<() => void>();
  const publish = (next: readonly CommandStallV1[]): void => {
    current = next;
    for (const listener of [...listeners]) listener();
  };
  const forget = (id: number): void => {
    cancellers.delete(id);
    actors.delete(id);
    if (current.some((stall) => stall.id === id)) publish(current.filter((stall) => stall.id !== id));
  };
  return Object.freeze({
    watch<T>(label: CommandStallLabelV1, run: () => Promise<T>): Promise<T> {
      nextId += 1;
      const stall: CommandStallV1 = Object.freeze({ ...label, id: nextId, startedAtMs: clock.now() });
      const standing = () => `${stall.stage?.() ?? ""}|${stall.progress?.()?.done ?? ""}`;
      const expendable = stall.commandId !== null && contract.expendableCommands.includes(stall.commandId);
      let seen = "", still = 0;
      const recheck = (): void => {
        if (!cancellers.has(stall.id)) return;
        const now = standing();
        still = now === seen ? still + boundMs : 0;
        seen = now;
        if (still >= contract.idleBoundMs) {
          console.warn(`[os-shell] command refused: ${stall.programId} ${stall.commandId ?? "interaction"} returned no turn on ${stall.actorId}'s lane for ${still} ms`);
          cancellers.get(stall.id)!();
        } else timer = clock.setTimer(recheck, boundMs);
      };
      let timer = clock.setTimer(() => {
        if (!cancellers.has(stall.id)) return;
        console.warn(`[os-shell] command stalled: ${stall.programId} ${stall.commandId ?? "interaction"} has held ${stall.actorId}'s lane for ${boundMs} ms (operation: ${stall.commandId ?? stall.operation ?? "unnamed"}, stage: ${stall.stage?.() ?? "unreported"})`);
        if (expendable) return cancellers.get(stall.id)!();
        publish([...current, stall]);
        seen = standing();
        timer = clock.setTimer(recheck, boundMs);
      }, boundMs);
      actors.set(stall.id, stall.actorId);
      const cancelled = new Promise<never>((_, reject) => cancellers.set(stall.id, () => reject(new CommandCancelledErrorV1(stall))));
      const settled = run();
      void settled.catch(() => undefined);
      return Promise.race([settled, cancelled]).finally(() => {
        clock.clearTimer(timer);
        forget(stall.id);
      });
    },
    cancel(id: number): boolean {
      const cancel = cancellers.get(id);
      if (!cancel) return false;
      cancel();
      return true;
    },
    retire(actorId: string): void {
      for (const [id, owner] of [...actors]) if (owner === actorId) cancellers.get(id)?.();
    },
    stalls: () => current,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  });
}
//#endregion ⏱️Watch

//#region 🥀️NoProgress
/** 🤲️ The lane of the next drain poll. A poll that answered more work and carried nothing shows that the guest waits for the host, so the next one queues behind whatever waits there, a job step first of all. */
export function drainPollLaneV1(previous: Readonly<{ moreWork: boolean; carried: boolean }> | undefined): "UserVisible" | "Background" {
  return previous?.moreWork === true && !previous.carried ? "Background" : "UserVisible";
}

/** 🥀️ Bounds a guest that keeps answering `more-work` while nothing observable changes: `observe` is called once per turn and answers the quiet milliseconds once they reach the contract's `noProgressBoundMs`, else `undefined`. Only awake time counts, by the maintenance ladder's `StallWait` rule: one observation adds at most `noProgressCreditMs`, so a suspended machine or a frozen tab is not a stall. @see ./🧪️tests/🟦️.ts */
export function createNoProgressWatchV1(now: () => number, boundMs: number = contract.noProgressBoundMs, creditMs: number = contract.noProgressCreditMs): { observe(observable: boolean): number | undefined } {
  let last = now();
  let quiet = 0;
  return Object.freeze({
    observe(observable: boolean): number | undefined {
      const at = now();
      quiet = observable ? 0 : quiet + Math.min(at - last, creditMs);
      last = at;
      return quiet >= boundMs ? quiet : undefined;
    },
  });
}

/** 🛑️ The bilingual fault text of a turn chain that made no visible progress, naming the step it was stopped at. */
export function commandNoProgressMessageV1(program: string, operation: string, step: string, quietMs: number): string {
  const sentence = (locale: string): string =>
    text(contract.labels.noProgressFault, locale)
      .replace("{program}", program)
      .replace("{operation}", operation)
      .replace("{seconds}", new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(quietMs / 1_000))
      .replace("{step}", step);
  return `${contract.noProgressFaultCode}: ${sentence("en")} / ${sentence("de")}`;
}
//#endregion 🥀️NoProgress

//#region 🔤️Text
/** ⏲️ How long a reported stall has held its lane, in seconds, read against the shell's display clock `nowMs`. A stall is
 * only reported once it has held the lane for `boundMs`, so a display clock that has not ticked since the report (the first
 * paint of the band, or a throttled page) still reads the bound — never "0 s" (ticket 26/09/23 S15, live de band). */
export function commandStallHeldSecondsV1(stall: Pick<CommandStallV1, "startedAtMs">, nowMs: number, boundMs: number = contract.stallBoundMs): number {
  return Math.max(boundMs, nowMs - stall.startedAtMs) / 1_000;
}

type FrozenText = Readonly<{ en: string; de: string }>;
const text = (label: FrozenText, locale: string): string => localizedLabelTextV1(label, locale);

/** 🔤️ The band line for one stall, in the person's language; `commandLabel` is the program's own label of the command
 * (null for an input that is no declared command). */
export function commandStallBandTextV1(programLabel: string, commandLabel: string | null, seconds: number, locale: string): string {
  return text(contract.labels.band, locale)
    .replace("{program}", programLabel)
    .replace("{command}", commandLabel ?? text(contract.labels.interaction, locale))
    .replace("{seconds}", new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(seconds));
}

/** 🛑️ The localized sentence for the reactor's `plugin.command-stalled` fault (a command that stayed pending without consuming work or changing stage for the contract's turn bound). The turn pump has no display locale, so its thrown message carries the code and both languages; the shell renders [`commandStalledTextV1`] in the person's own language. */
export function commandStalledTextV1(program: string, operation: string, locale: string): string {
  return text(contract.labels.stalledFault, locale).replace("{program}", program).replace("{operation}", operation);
}

export function commandStalledMessageV1(program: string, operation: string): string {
  return `${contract.stalledFaultCode}: ${commandStalledTextV1(program, operation, "en")} / ${commandStalledTextV1(program, operation, "de")}`;
}

export function isCommandStalledFaultV1(display: string): boolean {
  return display.includes(contract.stalledFaultCode);
}

/** 📶️ The localized sentence that names a stall's progress; it is the accessible name and the visible text of its bar. */
export function commandStallProgressTextV1(progress: CommandStallProgressV1, locale: string): string {
  const format = new Intl.NumberFormat(locale, { maximumFractionDigits: 0 });
  return text(progress.phase === "pages" ? contract.labels.progressPages : contract.labels.progressWork, locale).replace("{done}", format.format(progress.done)).replace("{total}", format.format(progress.total ?? 0));
}

export function commandStallCancelTextV1(locale: string): string {
  return text(contract.labels.cancel, locale);
}
//#endregion 🔤️Text
