/** 🛑️ The exit status of a script process the user cancelled with SIGINT: the runtime contract for a SIGINT-cancelled script. */
export const SCRIPT_INTERRUPTED_EXIT_CODE_V1 = 130;

/** 🛑️ The typed cancellation of a script process by SIGINT; it is recognised by its code, never by its message. */
export class ScriptProcessInterruptedV1 extends Error {
  readonly code = "SCRIPT_PROCESS_INTERRUPTED";
  constructor() {
    super("Original Script process interrupted");
    this.name = "ScriptProcessInterruptedV1";
  }
}

/** 🔎️ Whether an error is the user's cancellation of a script process, whichever module instance created it. */
export const isScriptProcessInterruptedV1 = (error: unknown): boolean =>
  typeof error === "object" && error !== null && (error as { code?: unknown }).code === "SCRIPT_PROCESS_INTERRUPTED";

/** 🛑️ The typed cancellation of a script process by SIGTERM or SIGHUP that no owned execution is recorded to have sent: a stop, never a fault; it is recognised by its code and carries the exit status of its signal. */
export class ScriptProcessTerminatedV1 extends Error {
  readonly code = "SCRIPT_PROCESS_TERMINATED";
  readonly exitCode: 129 | 143;
  constructor(exitCode: 129 | 143) {
    super("Original Script process terminated"); this.exitCode=exitCode;
    this.name = "ScriptProcessTerminatedV1";
  }
}

/** 🔎️ The exit status of a script process stopped by an unattributed SIGTERM or SIGHUP, or `undefined` when the error is no such stop. */
export const scriptProcessTerminatedExitCodeV1 = (error: unknown): number | undefined =>
  typeof error === "object" && error !== null && (error as { code?: unknown }).code === "SCRIPT_PROCESS_TERMINATED" && typeof (error as { exitCode?: unknown }).exitCode === "number" ? (error as { exitCode: number }).exitCode : undefined;
