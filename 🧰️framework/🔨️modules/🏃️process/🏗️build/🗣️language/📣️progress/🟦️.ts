import { AsyncLocalStorage } from "node:async_hooks";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CATALOG_LANGUAGES_V1, LanguageTextErrorV1, handleTextV1, qualifiedKeyV1, textV1, type CatalogHandleV1, type TextValuesV1 } from "../📖️catalog/🟦️.ts";
import { foreignRepoErrorTextV1, isRepoErrorV1, renderRepoErrorV1, repoErrorExitCodeV1, type RepoErrorV1 } from "../🚨️error/🟦️.ts";
import { resolveLanguageV1, type LanguageEnvironmentV1, type OsLanguageListV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import { createRequire } from "node:module";
import { writeDiagnosticLineV1 } from "../../📤️output/🟦️.ts";
import { isOwnedCommandFailureV1, ownedCommandExitCodeV1, type OwnedCommandFailure } from "../../../🎛️owned-execution/📪️outcome/🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";
import { SCRIPT_INTERRUPTED_EXIT_CODE_V1, isScriptProcessInterruptedV1, scriptProcessTerminatedExitCodeV1 } from "../../../🛑️interruption/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🏷️ The severity of one progress event; every level goes to the diagnostic stream, because the result stream carries only the command result. */
export type ProgressLevelV1 = "info" | "warn" | "error";

/** 🎚️ The closed set of progress levels. */
export const PROGRESS_LEVELS_V1: readonly string[] = Object.freeze(schema.properties.level.enum);

/**
 * 📣️ One line of progress as data.
 * @see ./🧬️schema/🔣️.json the schema this shape is written first in
 */
export type ProgressEventV1 = Readonly<{ version: 1; key: string; values: TextValuesV1; level: ProgressLevelV1 }>;

/** 📮️ Receives progress events and decides what to do with them; only the CLI boundary renders. */
export type ProgressSinkV1 = (event: ProgressEventV1) => void;

/** 🖋️ Where a rendered line is written. */
export type ProgressWriteV1 = (line: string) => void;

const scope = new AsyncLocalStorage<ProgressSinkV1>();

/** 🧱️ Builds one progress event of a catalog message and proves at the call site that both languages render with exactly these values. */
export function progressV1(handle: CatalogHandleV1, key: string, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): ProgressEventV1 {
  for (const language of CATALOG_LANGUAGES_V1) textV1(handle.catalog, key, language, values);
  return Object.freeze({ version: 1, key: `${handle.id}.${key}`, values: Object.freeze({ ...values }), level });
}

/** 🖨️ Renders one event in one language from the catalog its key names. */
export function renderProgressV1(event: ProgressEventV1, language: string): string {
  try {
    const { handle, key } = qualifiedKeyV1(event.key);
    return handleTextV1(handle, key, language, event.values);
  } catch (caught) {
    if (!(caught instanceof LanguageTextErrorV1) || (caught.reason !== "unknown-key" && caught.reason !== "unknown-catalog")) throw caught;
    return foreignRepoErrorTextV1(event);
  }
}

/** 🖍️ Writes to the diagnostic stream of the process; the one default writer of the CLI boundary. */
export const processWriteV1: ProgressWriteV1 = writeDiagnosticLineV1;

/** 🛰️ The sink of the CLI boundary: it resolves the language when a line is rendered, through the one shared resolver, and refuses bilingually when none is chosen. */
export function createCliSinkV1(options: Readonly<{ environment?: LanguageEnvironmentV1; args?: readonly string[]; osLanguages?: OsLanguageListV1; write?: ProgressWriteV1 }> = {}): ProgressSinkV1 {
  const write = options.write ?? processWriteV1;
  return (event) => {
    const language = resolveLanguageV1(CATALOG_LANGUAGES_V1, options.args ?? [], options.environment ?? process.env, options.osLanguages).language;
    write(renderProgressV1(event, language));
  };
}

/** 🧵️ Runs `body` with a sink that receives every event emitted inside it, also across awaits. */
export function withProgressSinkV1<T>(sink: ProgressSinkV1, body: () => T): T {
  return scope.run(sink, body);
}

/** 📡️ Sends an event to the sink of the running scope or, outside any scope, to the sink of the CLI boundary. */
export function emitProgressV1(event: ProgressEventV1): void {
  (scope.getStore() ?? createCliSinkV1())(event);
}

/** 📢️ Builds and emits one progress event. */
export function sayV1(handle: CatalogHandleV1, key: string, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): void {
  emitProgressV1(progressV1(handle, key, values, level));
}

/** 🛑️ Turns a failed child command into a refusal of the process catalog that keeps the child's evidence as its cause; the CLI boundary takes the exit status from the same evidence. */
export const refuseChildFailureV1 = (failure: OwnedCommandFailure): RepoErrorV1 => failure.outcome.status !== null
  ? refuseProcessV1("failed", "execution.child-failed", { label: failure.label, status: failure.outcome.status }, { cause: failure })
  : refuseProcessV1("failed", "execution.child-killed", { label: failure.label, signal: failure.outcome.signal ?? "" }, { cause: failure });

type RefusalOptionsV1 = Readonly<{ environment?: LanguageEnvironmentV1; args?: readonly string[]; osLanguages?: OsLanguageListV1; write?: ProgressWriteV1; setExitCode?: (code: number) => void; faultDirectory?: string }>;

/** 🏷️ One typed refusal class of the boundary: a fault matched by `name` or `code` whose text is in `texts` (both languages) or is its `message`. @see ./🧬️schema/🔣️.json */
export type TypedRefusalClassV1 = Readonly<{ id: string; name?: string; code?: string; text: "texts" | "message"; exit: number }>;

/** 📋️ The closed list of typed refusal classes the boundary renders as themselves; the law over this list is the proof that no typed refusal reaches the internal-error text. */
export const TYPED_REFUSAL_CLASSES_V1: readonly TypedRefusalClassV1[] = Object.freeze(schema.definitions.TypedRefusals.const as readonly TypedRefusalClassV1[]);

type TypedRefusalV1 = Readonly<{ kind: TypedRefusalClassV1; error: Error & { texts?: Readonly<Record<string, string>>; diagnostic?: Readonly<{ stderr?: string }>; exitCode?: unknown } }>;

const typedRefusalClassV1 = (error: Error & { code?: unknown; texts?: unknown }): TypedRefusalClassV1 | undefined => TYPED_REFUSAL_CLASSES_V1.find((kind) => (kind.name !== undefined && error.name === kind.name || kind.code !== undefined && error.code === kind.code) && (kind.text === "message" || typeof error.texts === "object" && error.texts !== null));

/** 🔎️ The first typed refusal of a fault, looked for through aggregated faults and causes (first failure first, bounded depth), so a settlement that wrapped it renders it instead of an internal error. */
const firstTypedRefusalV1 = (error: unknown, depth = 0): TypedRefusalV1 | undefined => {
  if (typeof error !== "object" || error === null) return undefined;
  const kind = typedRefusalClassV1(error as Error);
  if (kind) return { kind, error: error as TypedRefusalV1["error"] };
  if (depth >= 8 || !(error instanceof Error)) return undefined;
  for (const member of error instanceof AggregateError ? error.errors : error.cause === undefined ? [] : [error.cause]) {
    const found = firstTypedRefusalV1(member, depth + 1);
    if (found) return found;
  }
  return undefined;
};

/** 🪆️ The message of a fault with the messages of the faults it aggregates, so a settlement that failed for several reasons names each of them instead of only its own summary. */
export const faultMessageV1 = (error: unknown): string => error instanceof AggregateError ? `${error.message}: ${error.errors.map(faultMessageV1).join("; ")}` : error instanceof Error ? error.message : String(error);

/** 🔖️ The reference of an unexpected fault: eight hexadecimal digits of the digest of its name and message, so the same fault carries the same reference on every machine and a report can be matched without a stack. */
export const faultReferenceV1 = (error: unknown): string => createHash("sha256").update(`${error instanceof Error ? error.name : typeof error}\n${faultMessageV1(error)}`).digest("hex").slice(0, 8);

/** 🧾️ The message of a cause that is no `Error`: the JSON of a plain data object (the structured evidence a thrower attached, e.g. an installer exit status and digests) cut at `maximumPlainCauseCharacters`, otherwise its string form, so `[object Object]` never hides it. */
const plainCauseMessageV1 = (value: unknown, maximum: number): string => {
  if (value === null || typeof value !== "object" || Array.isArray(value) || Object.getPrototypeOf(value) !== Object.prototype && Object.getPrototypeOf(value) !== null) return String(value);
  try { return JSON.stringify(value).slice(0, maximum); } catch { return String(value); }
};

/** 🔬️ The line of the cause chain of an unexpected fault for the failed-stage log of a fleet worker: reference, then name, message and top stack frames of the fault, of its causes and of the faults it aggregates, bounded by `FaultDetail`. */
export const faultDetailLineV1 = (error: unknown): string => {
  const policy = schema.definitions.FaultDetail.const, chain: object[] = [];
  const visit = (value: unknown): void => {
    if (chain.length >= policy.maximumErrors) return;
    chain.push(value instanceof Error ? { name: value.name, message: value.message, stack: (value.stack ?? "").split("\n").slice(1, 1 + policy.maximumStackLines).map((row) => row.trim()) } : { name: typeof value, message: plainCauseMessageV1(value, policy.maximumPlainCauseCharacters), stack: [] });
    if (value instanceof AggregateError) for (const member of value.errors) visit(member);
    else if (value instanceof Error && value.cause !== undefined) visit(value.cause);
  };
  visit(error);
  return `${policy.prefix}${faultReferenceV1(error)} ${JSON.stringify(chain)}`.slice(0, policy.maximumCharacters);
};

/** 🗄️ Writes the unredacted cause chain of an unexpected fault to the local-only file `<directory>/<reference><extension>` (`FaultStore`: the directory of the variable or the default beneath the working folder), so the reference of an internal-error line names a record on this machine; never throws and never shares the file. Returns the path, or `undefined` when the store is not writable. */
export const recordFaultV1 = (error: unknown, environment: LanguageEnvironmentV1 = process.env, directory?: string): string | undefined => {
  const store = schema.definitions.FaultStore.const;
  try {
    const folder = directory ?? environment[store.environment] ?? join(process.cwd(), store.directory), path = join(folder, faultReferenceV1(error) + store.extension);
    mkdirSync(folder, { recursive: true });
    writeFileSync(path, faultDetailLineV1(error).slice(0, store.maximumCharacters) + "\n");
    return path;
  } catch { return undefined; }
};

/** 💽️ Loaded on the first fault only: the disk module pulls the native-build image relief into startup. */
const refuseDiskFullLazilyV1=(error:unknown):RepoErrorV1|undefined=>createRequire(import.meta.url)("../../💽️disk/🟦️.ts").refuseDiskFullV1(error);

/** 🧯️ Turns anything that is not a typed refusal into a refusal that keeps the original message and never the stack: an expired resource loan is classified as such, a full disk (`ENOSPC`, `database or disk is full`) becomes the typed disk refusal that names the partition, its free bytes and the command that frees space, and only the rest is an internal fault with its reference. */
export const refuseInternalV1 = (error: unknown): RepoErrorV1 => error instanceof Error && error.name === "ResourceLoanDeadlineExhausted"
  ? refuseProcessV1("failed", "execution.loan-expired", { label: "repo", message: error.message }, { cause: error })
  : refuseDiskFullLazilyV1(error) ?? refuseProcessV1("failed", "error.internal", { message: faultMessageV1(error), reference: faultReferenceV1(error) }, { cause: error });

/** 🚪️ Reports a refusal at the CLI boundary: a typed refusal of `TYPED_REFUSAL_CLASSES_V1` or a `RepoErrorV1` is rendered in the resolved language to the standard error and sets its own numeric `exitCode` when it carries one (a retryable capacity refusal), else the exit status of its class; a failed child command is rendered as a refusal and passes on its own exit status; anything else is not handled and answers `false`. */
export function reportRepoErrorV1(error: unknown, options: RefusalOptionsV1 = {}): boolean {
  const typed = firstTypedRefusalV1(error);
  if (typed) {
    const language = resolveLanguageV1(CATALOG_LANGUAGES_V1, options.args ?? [], options.environment ?? process.env, options.osLanguages).language, write = options.write ?? processWriteV1;
    write(typed.kind.text === "texts" ? typed.error.texts?.[language] ?? "" : typed.error.message);
    if (typed.error.diagnostic?.stderr) write(typed.error.diagnostic.stderr.trimEnd());
    (options.setExitCode ?? ((code) => { process.exitCode = code; }))(typeof typed.error.exitCode === "number" ? typed.error.exitCode : typed.kind.exit);
    return true;
  }
  const child = isOwnedCommandFailureV1(error) ? error : undefined, refusal = child ? refuseChildFailureV1(child) : isRepoErrorV1(error) ? error : undefined;
  if (!refusal) return false;
  const language = resolveLanguageV1(CATALOG_LANGUAGES_V1, options.args ?? [], options.environment ?? process.env, options.osLanguages).language;
  (options.write ?? processWriteV1)(renderRepoErrorV1(refusal, language));
  (options.setExitCode ?? ((code) => { process.exitCode = code; }))(child ? ownedCommandExitCodeV1(child.outcome) : repoErrorExitCodeV1(refusal.code));
  return true;
}

/** 🛡️ Reports any error at a CLI boundary: a user cancellation (SIGINT) of a script process is not a fault and exits with 130 silently, typed refusals render as themselves, every other error renders as the localized internal error with exit status 1, so no runtime source excerpt or stack ever reaches the terminal. */
export function reportBoundaryErrorV1(error: unknown, options: RefusalOptionsV1 = {}): void {
  if (isScriptProcessInterruptedV1(error)) {
    (options.setExitCode ?? ((code) => { process.exitCode = code; }))(SCRIPT_INTERRUPTED_EXIT_CODE_V1);
    return;
  }
  const stopped = scriptProcessTerminatedExitCodeV1(error);
  if (stopped !== undefined) {
    (options.setExitCode ?? ((code) => { process.exitCode = code; }))(stopped);
    return;
  }
  if (reportRepoErrorV1(error, options)) return;
  const detail = schema.definitions.FaultDetail.const;
  if ((options.environment ?? process.env)[detail.environment] === detail.enabled) (options.write ?? processWriteV1)(faultDetailLineV1(error));
  recordFaultV1(error, options.environment ?? process.env, options.faultDirectory);
  reportRepoErrorV1(refuseInternalV1(error), options);
}
