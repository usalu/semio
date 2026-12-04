/** 🧾️ Resumable acceptance of the development runner: every case keeps its own receipt (exact source and publication digests, step list, errors, completion status, fault attribution, phase timing) in a directory next to a plan that names all cases and receipt locations. A run decides per case from its receipt: a passed case of the same identity is never run again, a proven transport failure or a cancelled attempt is retried alone, a product failure is kept (and replayed only on request), and a missing, unreadable or stale receipt runs.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟦️.ts */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { bindCatalogV1, textV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import texts from "./📖️texts/🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 📐️ The closed policy of receipts: attempt ceiling, bounds, phase-line prefix and the attribution signatures. */
export const RECEIPT_POLICY_V1 = schema.definitions.Policy.const;
const TEXTS = bindCatalogV1("journey-receipts", texts);
const PHASES = ["rebuildMs", "serveStartMs", "relayMs", "admissionWaitMs", "browserStartupMs", "previewSuspendedMs", "scenarioMs"] as const;

/** 🧾️ The receipt of one case on one identity. */
export type ReceiptV1 = Readonly<{ version: 1; suite: string; case: string; status: "passed" | "failed" | "cancelled"; completed: boolean; attribution: "none" | "product" | "transport" | "cancelled"; evidence: string; attempts: number; sourceDigest: string; publicationDigest: string; steps: readonly string[]; errors: readonly Readonly<{ message: string }>[]; phases: Readonly<Partial<Record<(typeof PHASES)[number], number>>>; finishedAt: string }>;
/** 🗺️ The published plan: every case with its receipt location and the command that resumes. */
export type PlanV1 = Readonly<{ version: 1; suite: string; directory: string; publicationDigest: string; cases: readonly Readonly<{ case: string; file: string; sourceDigest: string; receipt: string }>[]; resume: readonly string[] }>;
/** 🎯️ One case of a run. */
export type CaseV1 = Readonly<{ id: string; file: string; sourceDigest: string }>;
/** 🔎️ What a store holds for a case. */
export type LookupV1 = Readonly<{ state: "missing" } | { state: "corrupt" } | { state: "found"; receipt: ReceiptV1 }>;
/** 🚦️ The action decided for a case. */
export type ActionV1 = "keep-passed" | "keep-product" | "keep-exhausted" | "run-fresh" | "run-missing" | "run-corrupt" | "run-stale" | "run-cancelled" | "run-transport" | "run-product";
/** 🚦️ The decision of one case. */
export type DecisionV1 = Readonly<{ case: string; action: ActionV1; run: boolean }>;
/** 🎚️ What a caller can ask for. */
export type ResumeOptionsV1 = Readonly<{ fresh: boolean; retryProduct: boolean }>;
/** 🏁️ What one case ended with, as the executor saw it. */
export type OutcomeV1 = Readonly<{ kind: "passed" | "failed" | "cancelled"; seconds: number; tail: string; waitSeconds?: number }>;
/** 📦️ Where receipts and the plan live. */
export interface ReceiptStoreV1 { read(id: string): LookupV1; write(receipt: ReceiptV1): void; writePlan(plan: PlanV1): void; locate(id: string): string; readonly directory: string }

const sha256 = (value: string | Uint8Array): string => createHash("sha256").update(value).digest("hex");
const clip = (value: string): string => value.slice(0, RECEIPT_POLICY_V1.maximumMessageCharacters);
const canonical = (value: unknown): string => JSON.stringify(value, (_key, row) => row !== null && typeof row === "object" && !Array.isArray(row) ? Object.fromEntries(Object.entries(row).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0)) : row);

/** 🔏️ The digest of a published identity (any JSON value, key order ignored). */
export function publicationDigestV1(value: unknown): string { return sha256(canonical(value)); }

/** 🔏️ The digest of the source that affects a case: the path and content hash of every tracked or untracked file below its prefixes, read from the working tree (read-only git). */
export function sourceDigestV1(workspace: string, prefixes: readonly string[]): string {
  const run = spawnSync("git", ["-c", "core.quotepath=false", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", ...prefixes], { cwd: workspace, encoding: "utf8", maxBuffer: 1 << 26 });
  if (run.status !== 0) throw Error(`git ls-files failed: ${run.stderr.slice(0, 300)}`);
  const hash = createHash("sha256");
  for (const path of [...new Set(run.stdout.split("\0").filter(Boolean))].sort()) {
    let content: string;
    try { content = sha256(readFileSync(join(workspace, path))); } catch { content = "absent"; }
    hash.update(`${path}\0${content}\n`);
  }
  return hash.digest("hex");
}

/** 🛂️ Admits a receipt; anything that does not match the schema is unreadable. */
export function admitReceiptV1(value: unknown): ReceiptV1 | undefined {
  return validateJsonSchemaSubset({ $ref: "#/definitions/Receipt" }, value, schema).length === 0 ? value as ReceiptV1 : undefined;
}

/** 🛂️ Admits a plan. */
export function admitPlanV1(value: unknown): PlanV1 | undefined {
  return validateJsonSchemaSubset({ $ref: "#/definitions/Plan" }, value, schema).length === 0 ? value as PlanV1 : undefined;
}

/** 🚦️ The decision table of one case: `--fresh` runs; no receipt, an unreadable receipt, or one of another source or publication runs; passed is kept; cancelled runs; a transport failure runs until the attempt ceiling and is then kept; a product failure is kept unless `--retry-product`. */
export function decideCaseV1(lookup: LookupV1, identity: Readonly<{ sourceDigest: string; publicationDigest: string }>, options: ResumeOptionsV1): ActionV1 {
  if (options.fresh) return "run-fresh";
  if (lookup.state === "missing") return "run-missing";
  if (lookup.state === "corrupt") return "run-corrupt";
  const receipt = lookup.receipt;
  if (receipt.sourceDigest !== identity.sourceDigest || receipt.publicationDigest !== identity.publicationDigest) return "run-stale";
  if (receipt.status === "passed") return "keep-passed";
  if (receipt.status === "cancelled") return "run-cancelled";
  if (receipt.attribution === "transport") return receipt.attempts >= RECEIPT_POLICY_V1.maximumAttempts ? "keep-exhausted" : "run-transport";
  return options.retryProduct ? "run-product" : "keep-product";
}

/** 🕵️ Attributes a failure: a product signature proves the product ran and failed; otherwise a transport signature proves the transport failed; a failure without any step line or signature never reached a scenario and counts as transport; anything else is the product's. */
export function attributeFaultV1(kind: OutcomeV1["kind"], tail: string, stepCount: number): Readonly<{ attribution: ReceiptV1["attribution"]; evidence: string }> {
  if (kind === "passed") return { attribution: "none", evidence: "passed" };
  if (kind === "cancelled") return { attribution: "cancelled", evidence: "cancelled" };
  const lower = tail.toLowerCase(), product = RECEIPT_POLICY_V1.productSignatures.find(row => lower.includes(row)), transport = RECEIPT_POLICY_V1.transportSignatures.find(row => lower.includes(row));
  if (product !== undefined) return { attribution: "product", evidence: `signature:${product}` };
  if (transport !== undefined) return { attribution: "transport", evidence: `signature:${transport}` };
  return stepCount === 0 ? { attribution: "transport", evidence: "no-scenario-report" } : { attribution: "product", evidence: "unattributed" };
}

/** 🪜️ The step lines of a scenario tail: every line with an `n/m` ordinal, bounded. */
export function stepLinesV1(tail: string): readonly string[] {
  return tail.split("\n").map(row => row.trim()).filter(row => /\b\d+\/\d+\b/u.test(row)).slice(0, RECEIPT_POLICY_V1.maximumSteps).map(clip);
}

/** ⏱️ One phase line a scenario writes to its stderr. */
export function phaseLineV1(name: (typeof PHASES)[number], milliseconds: number): string { return `${RECEIPT_POLICY_V1.phaseLinePrefix} ${name}=${Math.max(0, Math.round(milliseconds))}`; }

/** ⏱️ The phase lines of a tail, summed per phase. */
export function phaseLinesV1(tail: string): ReceiptV1["phases"] {
  const sums: Record<string, number> = {};
  for (const row of tail.split("\n")) {
    const match = new RegExp(`^${RECEIPT_POLICY_V1.phaseLinePrefix} (\\w+)=(\\d+)$`, "u").exec(row.trim());
    if (match !== null && (PHASES as readonly string[]).includes(match[1]!)) sums[match[1]!] = (sums[match[1]!] ?? 0) + Number(match[2]);
  }
  return sums;
}

/** 🧯️ The error lines of a failed tail: the last lines that name an error, else the last line. */
export function errorLinesV1(tail: string): readonly Readonly<{ message: string }>[] {
  const rows = tail.split("\n").map(row => row.trim()).filter(Boolean), named = rows.filter(row => /error|fail|expect|refused|reset|closed|cancel/iu.test(row));
  return (named.length > 0 ? named : rows.slice(-1)).slice(-RECEIPT_POLICY_V1.maximumErrors).map(message => ({ message: clip(message) }));
}

/** 🧾️ Builds the receipt of one finished attempt; scenario time is the case's wall time without browser startup and preview suspension. */
export function receiptV1(input: Readonly<{ suite: string; case: string; sourceDigest: string; publicationDigest: string; attempts: number; outcome: OutcomeV1; shared: ReceiptV1["phases"]; finishedAt: string }>): ReceiptV1 {
  const { outcome } = input, steps = stepLinesV1(outcome.tail), fault = attributeFaultV1(outcome.kind, outcome.tail, steps.length), seen = phaseLinesV1(outcome.tail);
  const scenarioMs = Math.max(0, Math.round(outcome.seconds * 1000) - (seen.browserStartupMs ?? 0) - (seen.previewSuspendedMs ?? 0));
  const phases = { ...input.shared, ...seen, scenarioMs, ...(outcome.waitSeconds === undefined ? {} : { admissionWaitMs: Math.round(outcome.waitSeconds * 1000) }) };
  return { version: 1, suite: input.suite, case: input.case, status: outcome.kind, completed: fault.attribution === "none" || fault.attribution === "product", attribution: fault.attribution, evidence: fault.evidence, attempts: input.attempts, sourceDigest: input.sourceDigest, publicationDigest: input.publicationDigest, steps, errors: outcome.kind === "passed" ? [] : errorLinesV1(outcome.tail), phases, finishedAt: input.finishedAt };
}

/** 📦️ A store of receipts in a directory: one `<case>.receipt.json` per case and `plan.json`, each written atomically so a killed run leaves whole files only. */
export function fileReceiptStoreV1(directory: string): ReceiptStoreV1 {
  const locate = (id: string) => join(directory, id + RECEIPT_POLICY_V1.receiptSuffix);
  const put = (path: string, value: unknown) => { mkdirSync(directory, { recursive: true }); const temporary = `${path}.${process.pid}.tmp`; writeFileSync(temporary, JSON.stringify(value, null, 2) + "\n"); renameSync(temporary, path); };
  return {
    directory, locate,
    read(id) {
      let text: string;
      try { text = readFileSync(locate(id), "utf8"); } catch { return { state: "missing" }; }
      try { const receipt = admitReceiptV1(JSON.parse(text)); return receipt !== undefined && receipt.case === id ? { state: "found", receipt } : { state: "corrupt" }; } catch { return { state: "corrupt" }; }
    },
    write: receipt => put(locate(receipt.case), receipt),
    writePlan: plan => put(join(directory, RECEIPT_POLICY_V1.planFile), plan),
  };
}

/** 📦️ A store of receipts in memory; `raw` seeds values that may be invalid. */
export function memoryReceiptStoreV1(raw: Readonly<Record<string, unknown>> = {}): ReceiptStoreV1 & Readonly<{ plans: PlanV1[] }> {
  const rows = new Map(Object.entries(raw)), plans: PlanV1[] = [];
  return {
    directory: "memory", plans, locate: id => `memory/${id}${RECEIPT_POLICY_V1.receiptSuffix}`,
    read(id) { if (!rows.has(id)) return { state: "missing" }; const receipt = admitReceiptV1(rows.get(id)); return receipt !== undefined && receipt.case === id ? { state: "found", receipt } : { state: "corrupt" }; },
    write: receipt => { rows.set(receipt.case, receipt); },
    writePlan: plan => { plans.push(plan); },
  };
}

/** 🏃️ What a run reports. */
export type CampaignResultV1 = Readonly<{ decisions: readonly DecisionV1[]; ran: readonly string[]; receipts: Readonly<Record<string, ReceiptV1>>; missing: readonly string[]; cancelled: boolean; exitCode: 0 | 1 }>;

/** 🏃️ Resumes an acceptance run: publishes the plan, decides every case from its receipt, hands only the cases to run to `execute` (which reports each outcome through `record` as soon as it is known) and writes one receipt per outcome; cases the executor never reported end as cancelled when the run was aborted and as a transport failure without scenario report otherwise. */
export async function resumeCampaignV1(input: Readonly<{ suite: string; cases: readonly CaseV1[]; publicationDigest: string; store: ReceiptStoreV1; options: ResumeOptionsV1; execute: (cases: readonly CaseV1[], record: (id: string, outcome: OutcomeV1) => void, signal: AbortSignal) => Promise<void>; signal?: AbortSignal; shared?: () => ReceiptV1["phases"]; announce?: (decisions: readonly DecisionV1[]) => void; command?: readonly string[]; now?: () => Date }>): Promise<CampaignResultV1> {
  const { store, suite } = input, now = input.now ?? (() => new Date()), signal = input.signal ?? new AbortController().signal;
  const lookups = new Map(input.cases.map(row => [row.id, store.read(row.id)] as const));
  const decisions = input.cases.map((row): DecisionV1 => { const action = decideCaseV1(lookups.get(row.id)!, { sourceDigest: row.sourceDigest, publicationDigest: input.publicationDigest }, input.options); return { case: row.id, action, run: action.startsWith("run-") }; });
  input.announce?.(decisions);
  store.writePlan({ version: 1, suite, directory: store.directory, publicationDigest: input.publicationDigest, cases: input.cases.map(row => ({ case: row.id, file: row.file, sourceDigest: row.sourceDigest, receipt: store.locate(row.id) })), resume: input.command ?? [] });
  const todo = input.cases.filter(row => decisions.find(decision => decision.case === row.id)!.run), written = new Map<string, ReceiptV1>(), attemptsOf = (row: CaseV1) => { const prior = lookups.get(row.id)!; return prior.state === "found" && prior.receipt.status !== "passed" && !input.options.fresh && prior.receipt.sourceDigest === row.sourceDigest && prior.receipt.publicationDigest === input.publicationDigest ? prior.receipt.attempts + 1 : 1; };
  const record = (id: string, outcome: OutcomeV1) => {
    const row = todo.find(candidate => candidate.id === id);
    if (row === undefined || written.has(id)) return;
    const receipt = receiptV1({ suite, case: id, sourceDigest: row.sourceDigest, publicationDigest: input.publicationDigest, attempts: attemptsOf(row), outcome, shared: input.shared?.() ?? {}, finishedAt: now().toISOString() });
    store.write(receipt); written.set(id, receipt);
  };
  if (todo.length > 0) {
    let failure = "";
    try { await input.execute(todo, record, signal); } catch (error) { failure = error instanceof Error ? error.message : String(error); }
    const aborted = signal.aborted;
    for (const row of todo) if (!written.has(row.id)) record(row.id, { kind: aborted ? "cancelled" : "failed", seconds: 0, tail: failure });
  }
  const receipts: Record<string, ReceiptV1> = {}, missing: string[] = [];
  for (const row of input.cases) { const kept = lookups.get(row.id)!, fresh = written.get(row.id); if (fresh !== undefined) receipts[row.id] = fresh; else if (kept.state === "found" && decisions.find(decision => decision.case === row.id)!.run === false) receipts[row.id] = kept.receipt; else missing.push(row.id); }
  return { decisions, ran: todo.map(row => row.id), receipts, missing, cancelled: Object.values(receipts).some(row => row.status === "cancelled"), exitCode: missing.length === 0 && Object.values(receipts).every(row => row.status === "passed") ? 0 : 1 };
}

const say = (language: "en" | "de", key: string, values: Readonly<Record<string, string | number>> = {}): string => textV1(TEXTS.catalog, key, language, values);

/** 🗣️ The lines that announce the decisions before anything runs. */
export function planLinesV1(language: "en" | "de", app: string, directory: string, decisions: readonly DecisionV1[]): readonly string[] {
  const todo = decisions.filter(row => row.run);
  if (todo.length === 0) return [say(language, "none-to-run", { app }), ...decisions.map(row => say(language, "case", { case: row.case, text: say(language, `action.${row.action}`) }))];
  return [say(language, "plan", { app, run: todo.length, total: decisions.length, kept: decisions.length - todo.length, first: todo[0]!.case, directory }), ...decisions.map(row => say(language, "case", { case: row.case, text: say(language, `action.${row.action}`) }))];
}

/** 🗣️ The lines that report a run: one line per receipt with its phases, the counts, and how to resume. */
export function resultLinesV1(language: "en" | "de", app: string, result: CampaignResultV1, command: readonly string[]): readonly string[] {
  const rows = Object.values(result.receipts), count = (test: (row: ReceiptV1) => boolean) => rows.filter(test).length;
  const lines = rows.map(row => say(language, "receipt", { case: row.case, status: row.status, attribution: row.attribution, attempts: row.attempts, steps: row.steps.length, scenario: row.phases.scenarioMs ?? 0, browser: row.phases.browserStartupMs ?? 0, admission: row.phases.admissionWaitMs ?? 0, preview: row.phases.previewSuspendedMs ?? 0 }));
  lines.push(say(language, "summary", { app, passed: count(row => row.status === "passed"), product: count(row => row.attribution === "product"), transport: count(row => row.attribution === "transport"), cancelled: count(row => row.status === "cancelled"), total: result.decisions.length }));
  if (result.exitCode !== 0) lines.push(say(language, "resume-hint", { app, command: command.join(" ") }));
  return lines;
}

/** 🗣️ The line for a run that ended by cancellation. */
export function cancelledLineV1(language: "en" | "de", app: string, count: number): string { return say(language, "cancelled", { app, count }); }
