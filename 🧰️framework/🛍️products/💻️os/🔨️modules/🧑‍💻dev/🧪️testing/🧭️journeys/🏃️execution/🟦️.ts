/** 🧭️ `journeys <suite.json>`: the one command per app — rebuild the variant (changed components only), stage what changed into this agent's own serve instance (or start that instance), select the journeys the change affects and run them through `repo test-file`, which spreads the files over idle fleet machines against the instance relayed into the fleet network.
 * @see ../🟦️.ts
 * @see ../../../♻️activation/🪪️instance/🟦️.ts */
import { spawnSync } from "node:child_process";
import { join, resolve } from "node:path";
import { bindCatalogV1, textV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { BundleScript, withHandledScriptInvocationSignalV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { currentAgentSessionV1 } from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import { exposeServiceToFleetV1, FLEET_SERVICE_ENVIRONMENT_V1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🛰️fleet-service/🟦️.ts";
import { adoptCatalogProjectionRootV1, requiredRuntimeCatalogProjectionRootV1 } from "../../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { developmentRuntimeRoot, readActivationReceipt } from "../../../♻️activation/🟦️.ts";
import { ActivationScript } from "../../../♻️activation/🏃️execution/🟦️.ts";
import { readServeInstanceLeaseV1, serveInstanceLayoutV1, type ServeInstanceLayoutV1, type ServeInstanceLeaseV1 } from "../../../♻️activation/🪪️instance/🟦️.ts";
import { seedOwnedServeInstanceV1 } from "../../../♻️activation/🌐️serve/🟦️.ts";
import { journeyTriggersV1, readJourneySuiteV1, selectAffectedJourneysV1 } from "../🟦️.ts";
import { cancelledLineV1, fileReceiptStoreV1, planLinesV1, publicationDigestV1, resultLinesV1, resumeCampaignV1, sourceDigestV1, type OutcomeV1 } from "../🧾️receipts/🟦️.ts";
import texts from "../📖️texts/🔣️.json" with { type: "json" };

const TEXTS = bindCatalogV1("journeys", texts), SERVE_DEADLINE_MS = 900_000;
type TestFileVerdict = Readonly<{ status: string; counts: Readonly<{ passed: number; failed: number }>; files: readonly Readonly<{ file: string; status: string; seconds: number; waitSeconds?: number; tail?: string }>[] }>;
const sameFile = (reported: string, file: string): boolean => reported === file || reported.endsWith("/" + file) || file.endsWith("/" + reported);
const outcomeKind = (status: string): OutcomeV1["kind"] => status === "passed" ? "passed" : /cancel/iu.test(status) ? "cancelled" : "failed";

/** 🌍️ The language of the command's lines: `SEMIO_LANGUAGE`, else the locale; none is assumed. */
function language(environment: Readonly<Record<string, string | undefined>>): "en" | "de" {
  const value = (environment.SEMIO_LANGUAGE ?? environment.LC_ALL ?? environment.LANG ?? "").slice(0, 2).toLowerCase();
  if (value !== "en" && value !== "de") throw Error(`${textV1(TEXTS.catalog, "usage", "en")} (SEMIO_LANGUAGE=en|de) / ${textV1(TEXTS.catalog, "usage", "de")} (SEMIO_LANGUAGE=en|de)`);
  return value;
}

/** 🔀️ The repository paths changed against HEAD below `prefixes`, tracked and untracked (read-only git). */
export function changedPathsV1(workspace: string, prefixes: readonly string[]): readonly string[] {
  const git = (args: readonly string[]) => { const run = spawnSync("git", ["-c", "core.quotepath=false", ...args, "--", ...prefixes], { cwd: workspace, encoding: "utf8", maxBuffer: 1 << 26 }); if (run.status !== 0) throw Error(`git ${args[0]} failed: ${run.stderr.slice(0, 300)}`); return run.stdout.split("\0").filter(Boolean); };
  return [...new Set([...git(["diff", "--name-only", "-z", "HEAD"]), ...git(["ls-files", "--others", "--exclude-standard", "-z"])])].sort();
}

/** 📚️ Hands the generated plugin catalog to the whole run: the rebuild, the serve and every test child read the process `SEMIO_PLUGIN_CATALOG` the launcher supplied, else the published one; a repository without any generated catalog refuses with the catalog owner's English and German message instead of building against an empty one.
 * @see ../../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts */
export function adoptJourneyCatalogV1(repoRoot: string): string {
  adoptCatalogProjectionRootV1(repoRoot);
  return requiredRuntimeCatalogProjectionRootV1();
}

/** 🧭️ Runs one app's affected journeys on this agent's own serve instance, once per artifact identity: every case keeps its own receipt (source and publication digests, steps, errors, fault attribution, phase timing) in `--receipts` (default: beside the instance), a run executes only the cases without a valid receipt of this identity (`--fresh` runs all, `--retry-product` also replays product failures, `--cases` names the cases) and a cancelled or transport-failed case is retried alone. */
export class JourneysScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    adoptJourneyCatalogV1(this.repoRoot);
    const lang = language(process.env), say = (key: string, values: Readonly<Record<string, string | number>> = {}) => console.log(textV1(TEXTS.catalog, key, lang, values));
    const [suitePath, ...rest] = args, flags = new Map<string, string | true>();
    for (let index = 0; index < rest.length; index++) { const flag = rest[index]!; if (["--all", "--keep", "--fresh", "--retry-product"].includes(flag)) flags.set(flag, true); else if (["--files", "--offload", "--receipts", "--cases"].includes(flag) && rest[index + 1] !== undefined) flags.set(flag, rest[++index]!); else throw Error(textV1(TEXTS.catalog, "usage", lang)); }
    const offload = (flags.get("--offload") ?? "auto") as string;
    if (!suitePath || !["auto", "never", "always"].includes(offload)) throw Error(textV1(TEXTS.catalog, "usage", lang));
    const { suite, matrix } = readJourneySuiteV1(this.repoRoot, suitePath), triggersById = journeyTriggersV1(suitePath, suite, matrix), triggers = [...new Set(Object.values(triggersById).flat())];
    const named = typeof flags.get("--cases") === "string" ? (flags.get("--cases") as string).split(",").filter(Boolean) : undefined;
    const changed = flags.has("--all") || named !== undefined ? undefined : typeof flags.get("--files") === "string" ? (flags.get("--files") as string).split(",").filter(Boolean) : changedPathsV1(this.repoRoot, triggers);
    const affected = selectAffectedJourneysV1(suitePath, suite, matrix, changed).filter(row => named === undefined || named.includes(row.id));
    if (affected.length === 0) { say("none", { app: suite.app, changed: changed?.length ?? 0 }); return; }
    say("selected", { app: suite.app, count: affected.length, total: suite.journeys.length, ids: affected.map(row => row.id).join(", ") });
    say("rebuild", { app: suite.app, variant: suite.variant, profile: suite.profile });
    const timings: Record<string, number> = {}, lap = async <T>(name: string, work: () => Promise<T>): Promise<T> => { const started = performance.now(); try { return await work(); } finally { timings[name] = Math.round(performance.now() - started); } };
    await lap("rebuildMs", () => new ActivationScript(this.root, this.repoRoot, this.invocation).run([suite.variant, "react", suite.profile]));
    const layout = serveInstanceLayoutV1(this.repoRoot, currentAgentSessionV1().id, suite.variant, suite.profile), activation = join(developmentRuntimeRoot(this.repoRoot, suite.variant, suite.profile, "react"), "activation");
    const store = fileReceiptStoreV1(typeof flags.get("--receipts") === "string" ? resolve(this.repoRoot, flags.get("--receipts") as string) : join(developmentRuntimeRoot(this.repoRoot, suite.variant, suite.profile, "react"), "journeys", suite.app));
    const command = ["repo", "journeys", suitePath, "--cases", affected.map(row => row.id).join(","), "--receipts", store.directory];
    const result = await resumeCampaignV1({
      suite: suitePath, store, command, signal: this.invocation.control.signal, shared: () => timings,
      cases: affected.map(row => ({ id: row.id, file: row.file, sourceDigest: sourceDigestV1(this.repoRoot, triggersById[row.id]!) })),
      publicationDigest: publicationDigestV1(readActivationReceipt(activation)),
      options: { fresh: flags.has("--fresh"), retryProduct: flags.has("--retry-product") },
      announce: decisions => { for (const line of planLinesV1(lang, suite.app, store.directory, decisions)) console.log(line); },
      execute: (todo, record, signal) => this.serveAndRun(suite, layout, todo, record, signal, flags, offload, lang, lap),
    });
    if (result.cancelled) console.log(cancelledLineV1(lang, suite.app, Object.values(result.receipts).filter(row => row.status === "cancelled").length));
    for (const line of resultLinesV1(lang, suite.app, result, command)) console.log(line);
    if (result.ran.length > 0) say("phases", { app: suite.app, rebuild: timings.rebuildMs ?? 0, serve: timings.serveStartMs ?? 0, relay: timings.relayMs ?? 0, run: timings.runMs ?? 0 });
    if (result.exitCode !== 0) process.exitCode = 1;
  }

  private async serveAndRun(suite: ReturnType<typeof readJourneySuiteV1>["suite"], layout: ServeInstanceLayoutV1, todo: readonly Readonly<{ id: string; file: string }>[], record: (id: string, outcome: OutcomeV1) => void, signal: AbortSignal, flags: ReadonlyMap<string, string | true>, offload: string, lang: "en" | "de", lap: <T>(name: string, work: () => Promise<T>) => Promise<T>): Promise<void> {
    const say = (key: string, values: Readonly<Record<string, string | number>> = {}) => console.log(textV1(TEXTS.catalog, key, lang, values)), stop = new AbortController();
    let lease = readServeInstanceLeaseV1(layout);
    const held: { serving?: Promise<unknown> } = {};
    await lap("serveStartMs", async () => {
      if (lease?.state === "serving") {
        const receipt = readActivationReceipt(join(developmentRuntimeRoot(this.repoRoot, suite.variant, suite.profile, "react"), "activation"));
        const staged = await seedOwnedServeInstanceV1(this.repoRoot, this.invocation, layout, receipt, signal);
        say("staged", { app: suite.app, count: staged.filter(row => row.changed).length, origin: lease!.origin });
      } else {
        say("starting", { app: suite.app, variant: suite.variant });
        const { ServeScript } = await import("../../../♻️activation/🌐️serve/🟦️.ts");
        const running = withHandledScriptInvocationSignalV1(this.invocation, stop.signal, child => new ServeScript(this.root, this.repoRoot, child).run([suite.variant, "react", suite.profile]));
        held.serving = running;
        lease = await this.awaitServing(layout, running, suite.app, lang);
      }
    });
    const origin = lease!.origin, relay: Awaited<ReturnType<typeof exposeServiceToFleetV1>> = offload === "never" ? undefined : await lap("relayMs", () => exposeServiceToFleetV1(origin, process.env));
    if (relay !== undefined) say("relay", { app: suite.app, origin: relay.origin });
    say("serving", { app: suite.app, origin });
    try {
      const output = await lap<string>("runMs", () => captureOwnedCommandV1("repo", ["test-file", "--json", "--", ...todo.map(row => row.file)], this.repoRoot, { env: { ...process.env, [FLEET_SERVICE_ENVIRONMENT_V1.origin]: relay?.origin ?? origin, SEMIO_TEST_FILE_OFFLOAD: offload, SEMIO_LANGUAGE: lang }, signal }).catch((error: { stdout?: string }) => { if (typeof error?.stdout === "string") return error.stdout; throw error; }));
      const verdict = JSON.parse(output.slice(output.lastIndexOf("\n{\n") + 1)) as TestFileVerdict;
      say("verdict", { app: suite.app, passed: verdict.counts.passed, failed: verdict.counts.failed, count: todo.length });
      for (const file of verdict.files) {
        say("file", { status: file.status, file: file.file, seconds: file.seconds });
        if (file.status !== "passed" && file.tail) console.log(file.tail.slice(-3000));
        const row = todo.find(candidate => sameFile(file.file, candidate.file));
        if (row !== undefined) record(row.id, { kind: outcomeKind(file.status), seconds: file.seconds, tail: file.tail ?? "", ...(file.waitSeconds === undefined ? {} : { waitSeconds: file.waitSeconds }) });
      }
    } finally {
      await relay?.close();
      if (held.serving !== undefined && !flags.has("--keep")) { stop.abort(new Error("journeys finished")); await held.serving.catch(() => undefined); }
      else if (held.serving !== undefined) await held.serving;
    }
  }

  private async awaitServing(layout: ServeInstanceLayoutV1, serving: Promise<unknown>, app: string, lang: "en" | "de"): Promise<ServeInstanceLeaseV1> {
    let failure: unknown, ended = false;
    void serving.then(() => { ended = true; }, error => { ended = true; failure = error; });
    const deadline = Date.now() + SERVE_DEADLINE_MS;
    while (Date.now() < deadline) {
      const lease = readServeInstanceLeaseV1(layout);
      if (lease?.state === "serving") return lease;
      if (ended) throw failure ?? Error(textV1(TEXTS.catalog, "timeout", lang, { app, seconds: 0 }));
      this.invocation.control.signal.throwIfAborted();
      await new Promise(resolve => setTimeout(resolve, 500));
    }
    throw Error(textV1(TEXTS.catalog, "timeout", lang, { app, seconds: SERVE_DEADLINE_MS / 1000 }));
  }
}
