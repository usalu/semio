import {openSync,writeSync,closeSync,readFileSync} from "node:fs";
import {spawn} from "node:child_process";
import {settleOwnedChildV1} from "../🎛️owned-execution/🏁️settlement/🟦️.ts";
import {terminateOwnedProcessTree} from "../🪓️termination/🟦️.ts";
import {adoptOwnedChildV1} from "../🪓️termination/🪢️adopt/🟦️.ts";
import { advanceScriptInvocation, checkScriptInvocation, type ScriptInvocation, type ScriptProgress } from "../🧭️routing/📥️invocation/🟦️.ts";
import { validateJsonSchemaSubset } from "../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import policySchema from "./📋️policy/🧬️schema/🔣️.json" with { type: "json" };
import {isDeepStrictEqual} from "node:util";

export type OwnedProcessCaptureResult = { status: number | null; signal: string | null; stdout: string; stderr: string } & { reason?: "exit" | "timeout" | "cancelled" | "output-limit" | "spawn-error" };
export type OwnedProcessCaptureOptions = {
  invocation: ScriptInvocation;
  cwd: string;
  env: Readonly<Record<string, string | undefined>>;
  budgetMs: number;
  deadline?: Readonly<{ remainingMilliseconds(): number | null }>;
  maxOutputBytes: number;
  stdoutPath: string;
  stderrPath: string;
};
/** 📥️ Captures evidence under the original caller's signal, decreasing time and awaited publication. A nonzero `budgetMs` is one fixed phase; the caller's own deadline and an optional live `deadline` are read again whenever they are believed due, so a renewable (idle-window) deadline keeps a long compile alive while a fixed one is met exactly. */
export async function captureOwnedProcess(command: string, args: string[], options: OwnedProcessCaptureOptions): Promise<OwnedProcessCaptureResult> {
  const started = performance.now(), invocation = options.invocation;
  if (validateJsonSchemaSubset(policySchema, { budgetMs: options.budgetMs, maxOutputBytes: options.maxOutputBytes }).length) throw Error("Complete original capture policy required");
  try { checkScriptInvocation(invocation); }
  catch (error) {
    if (invocation?.control?.signal instanceof AbortSignal && invocation.control.signal.aborted && error === invocation.control.signal.reason) return { status: null, signal: null, reason: "cancelled", stdout: "", stderr: "" };
    throw error;
  }
  const originalPolicy=invocation.policy,originalCapabilities=invocation.capabilities,control=invocation.control,{signal:originalSignal,remainingMilliseconds,publish:publication,yieldContinuation}=control,original=structuredClone({policy:originalPolicy,capabilities:originalCapabilities}),execution=structuredClone({args,cwd:options.cwd,env:options.env,budgetMs:options.budgetMs,maxOutputBytes:options.maxOutputBytes,stdoutPath:options.stdoutPath,stderrPath:options.stderrPath});
  const retain=():void=>{if(options.invocation!==invocation||invocation.policy!==originalPolicy||invocation.capabilities!==originalCapabilities||invocation.control!==control||control.signal!==originalSignal||control.remainingMilliseconds!==remainingMilliseconds||control.publish!==publication||control.yieldContinuation!==yieldContinuation||!isDeepStrictEqual(original,structuredClone({policy:invocation.policy,capabilities:invocation.capabilities}))||!isDeepStrictEqual(execution,structuredClone({args,cwd:options.cwd,env:options.env,budgetMs:options.budgetMs,maxOutputBytes:options.maxOutputBytes,stdoutPath:options.stdoutPath,stderrPath:options.stderrPath})))throw Error("Original capture invocation changed");};
  const liveRemaining = (): number | null => {
    if (options.deadline === undefined) return null;
    try { const value = options.deadline.remainingMilliseconds(); return value === null || !Number.isFinite(value) ? null : value; }
    catch { return 0; }
  };
  const remaining = (): number | null => {
    const parent = remainingMilliseconds.call(control), phase = execution.budgetMs === 0 ? null : execution.budgetMs - (performance.now() - started), live = liveRemaining();
    return [parent, phase, live].reduce<number | null>((least, value) => value === null ? least : least === null ? value : Math.min(least, value), null);
  };
  const publish = async (stage: ScriptProgress["stage"]): Promise<void> => {
    const budget = remaining();
    if (budget !== null && budget <= 0) throw new CaptureInterrupted("timeout");
    let timer: ReturnType<typeof setTimeout> | undefined, abort: (() => void) | undefined;
    const interrupted = new Promise<never>((_, reject) => {
      abort = () => reject(new CaptureInterrupted("cancelled"));
      originalSignal.addEventListener("abort", abort, { once: true });
      if (originalSignal.aborted) abort();
      if (budget !== null) timer = setTimeout(() => reject(new CaptureInterrupted("timeout")), budget);
    });
    try { retain();await Promise.race([advanceScriptInvocation(invocation, command, stage), interrupted]);retain(); }
    finally { clearTimeout(timer); if (abort) originalSignal.removeEventListener("abort", abort); }
  };
  try { await publish("running"); }
  catch (error) { if (error instanceof CaptureInterrupted) return { status: null, signal: null, reason: error.reason, stdout: "", stderr: "" }; throw error; }
  const admittedBudget = remaining();
  if (admittedBudget !== null && admittedBudget <= 0) return { status: null, signal: null, reason: "timeout", stdout: "", stderr: "" };
  const stdout = openSync(execution.stdoutPath, "wx", 0o600);
  let stderr: number;
  try { stderr = openSync(execution.stderrPath, "wx", 0o600); }
  catch (error) { closeSync(stdout); throw error; }
  if (originalSignal.aborted) {
    closeSync(stdout); closeSync(stderr);
    return { status: null, signal: null, reason: "cancelled", stdout: "", stderr: "" };
  }
  const result = await new Promise<OwnedProcessCaptureResult>((resolveResult, rejectResult) => {
    let reason: OwnedProcessCaptureResult["reason"] = "exit";
    let count = 0;
    let finished = false;
    const child = spawn(command, execution.args, { cwd: execution.cwd, env: execution.env, stdio: ["ignore", "pipe", "pipe"], detached: process.platform !== "win32", windowsHide: true });
    const unreap = adoptOwnedChildV1(child.pid,command);
    const terminate = (cause: NonNullable<OwnedProcessCaptureResult["reason"]>): void => {
      if (reason !== "exit") return;
      reason = cause;
      if (child.pid) terminateOwnedProcessTree(child.pid);
    };
    const originalAbort = () => terminate("cancelled");
    originalSignal.addEventListener("abort", originalAbort, { once: true });
    if (originalSignal.aborted) originalAbort();
    const append = (descriptor: number, bytes: Buffer): void => {
      const remaining = Math.max(0, execution.maxOutputBytes - count);
      if (remaining) writeSync(descriptor, bytes.subarray(0, remaining));
      count += bytes.length;
      if (count > execution.maxOutputBytes) terminate("output-limit");
    };
    child.stdout?.on("data", (bytes) => append(stdout, bytes));
    child.stderr?.on("data", (bytes) => append(stderr, bytes));
    let timer: ReturnType<typeof setTimeout> | undefined;
    const arm = (): void => {
      if (finished) return;
      let left: number | null;
      try { left = remaining(); } catch { terminate("timeout"); return; }
      if (left === null) return;
      if (left <= 0) { terminate("timeout"); return; }
      timer = setTimeout(arm, Math.max(1, Math.min(2147483647, Math.ceil(left))));
    };
    arm();
    let publication: Promise<void> | undefined, publicationFailure: unknown;
    const progress = setInterval(() => {
      if (publication || finished) return;
      publication = publish("running").catch(error => { publicationFailure = error; terminate(error instanceof CaptureInterrupted ? error.reason : "cancelled"); }).finally(() => { publication = undefined; });
    }, 10000);
    child.on("error", (error) => {
      reason = "spawn-error";
      append(stderr, Buffer.from(error.message));
    });
    void settleOwnedChildV1(child, command).then(({code: status, signal}) => {
      if (finished) return;
      finished = true;
      unreap();
      clearTimeout(timer);
      clearInterval(progress);
      originalSignal.removeEventListener("abort", originalAbort);
      closeSync(stdout);
      closeSync(stderr);
      const evidence = { status, signal, reason, stdout: readFileSync(execution.stdoutPath, "utf8"), stderr: readFileSync(execution.stderrPath, "utf8") };
      Promise.resolve(publication).then(() => publicationFailure && !(publicationFailure instanceof CaptureInterrupted) ? rejectResult(publicationFailure) : resolveResult(evidence), rejectResult);
    });
  });
  if (result.reason === "exit" || result.reason === "spawn-error") await publish("complete");
  retain();return result;
}

/** 🛑️ Reports interruption from the same original signal or decreasing deadline. */
class CaptureInterrupted extends Error {
  readonly reason: "cancelled" | "timeout";
  constructor(reason: "cancelled" | "timeout") { super("Owned capture stopped: " + reason); this.reason = reason; }
}
