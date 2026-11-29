/** 🧭️ `journeys <suite.json>`: the one command per app — rebuild the variant (changed components only), stage what changed into this agent's own serve instance (or start that instance), select the journeys the change affects and run them through `repo test-file`, which spreads the files over idle fleet machines against the instance relayed into the fleet network.
 * @see ../🟦️.ts
 * @see ../../../♻️activation/🪪️instance/🟦️.ts */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { bindCatalogV1, textV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { BundleScript, withHandledScriptInvocationSignalV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { currentAgentSessionV1 } from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import { exposeServiceToFleetV1, FLEET_SERVICE_ENVIRONMENT_V1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🛰️fleet-service/🟦️.ts";
import { moduleDirectoryName } from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { runtimeCatalogBuildInventoryV1 } from "../../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { builtPluginModulesRootIn, developmentRuntimeRoot, readActivationReceipt } from "../../../♻️activation/🟦️.ts";
import { ActivationScript } from "../../../♻️activation/🏃️execution/🟦️.ts";
import { readServeInstanceLeaseV1, seedServeInstanceV1, serveInstanceLayoutV1, type ServeInstanceLayoutV1, type ServeInstanceLeaseV1 } from "../../../♻️activation/🪪️instance/🟦️.ts";
import { journeyTriggersV1, readJourneySuiteV1, selectAffectedJourneysV1 } from "../🟦️.ts";
import texts from "../📖️texts/🔣️.json" with { type: "json" };

const TEXTS = bindCatalogV1("journeys", texts), SERVE_DEADLINE_MS = 900_000;
type TestFileVerdict = Readonly<{ status: string; counts: Readonly<{ passed: number; failed: number }>; files: readonly Readonly<{ file: string; status: string; seconds: number; tail?: string }>[] }>;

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

/** 🧭️ Runs one app's affected journeys on this agent's own serve instance. */
export class JourneysScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    const lang = language(process.env), say = (key: string, values: Readonly<Record<string, string | number>> = {}) => console.log(textV1(TEXTS.catalog, key, lang, values));
    const [suitePath, ...rest] = args, flags = new Map<string, string | true>();
    for (let index = 0; index < rest.length; index++) { const flag = rest[index]!; if (["--all", "--keep"].includes(flag)) flags.set(flag, true); else if (["--files", "--offload"].includes(flag) && rest[index + 1] !== undefined) flags.set(flag, rest[++index]!); else throw Error(textV1(TEXTS.catalog, "usage", lang)); }
    const offload = (flags.get("--offload") ?? "auto") as string;
    if (!suitePath || !["auto", "never", "always"].includes(offload)) throw Error(textV1(TEXTS.catalog, "usage", lang));
    const { suite, matrix } = readJourneySuiteV1(this.repoRoot, suitePath), triggers = [...new Set(Object.values(journeyTriggersV1(suitePath, suite, matrix)).flat())];
    const changed = flags.has("--all") ? undefined : typeof flags.get("--files") === "string" ? (flags.get("--files") as string).split(",").filter(Boolean) : changedPathsV1(this.repoRoot, triggers);
    const affected = selectAffectedJourneysV1(suitePath, suite, matrix, changed);
    if (affected.length === 0) { say("none", { app: suite.app, changed: changed?.length ?? 0 }); return; }
    say("selected", { app: suite.app, count: affected.length, total: suite.journeys.length, ids: affected.map(row => row.id).join(", ") });
    say("rebuild", { app: suite.app, variant: suite.variant, profile: suite.profile });
    await new ActivationScript(this.root, this.repoRoot, this.invocation).run([suite.variant, "react", suite.profile]);
    const layout = serveInstanceLayoutV1(this.repoRoot, currentAgentSessionV1().id, suite.variant, suite.profile), stop = new AbortController();
    let lease = readServeInstanceLeaseV1(layout), serving: Promise<unknown> | undefined;
    if (lease?.state === "serving") {
      const receipt = readActivationReceipt(join(developmentRuntimeRoot(this.repoRoot, suite.variant, suite.profile, "react"), "activation")), modules = runtimeCatalogBuildInventoryV1().moduleDirectories;
      const staged = await seedServeInstanceV1(layout, { sourceModuleRoot: builtPluginModulesRootIn(this.repoRoot, suite.profile), sourceReceipt: receipt, directoryName: pluginId => moduleDirectoryName(pluginId, modules), signal: this.invocation.control.signal });
      say("staged", { app: suite.app, count: staged.filter(row => row.changed).length, origin: lease.origin });
    } else {
      say("starting", { app: suite.app, variant: suite.variant });
      const { ServeScript } = await import("../../../♻️activation/🌐️serve/🟦️.ts");
      serving = withHandledScriptInvocationSignalV1(this.invocation, stop.signal, child => new ServeScript(this.root, this.repoRoot, child).run([suite.variant, "react", suite.profile]));
      lease = await this.awaitServing(layout, serving, suite.app, lang);
    }
    const relay = offload === "never" ? undefined : await exposeServiceToFleetV1(lease.origin, process.env);
    if (relay !== undefined) say("relay", { app: suite.app, origin: relay.origin });
    say("serving", { app: suite.app, origin: lease.origin });
    try {
      const output = await captureOwnedCommandV1("repo", ["test-file", "--json", "--", ...affected.map(row => row.file)], this.repoRoot, { env: { ...process.env, [FLEET_SERVICE_ENVIRONMENT_V1.origin]: relay?.origin ?? lease.origin, SEMIO_TEST_FILE_OFFLOAD: offload, SEMIO_LANGUAGE: lang }, signal: this.invocation.control.signal }).catch((error: { stdout?: string }) => { if (typeof error?.stdout === "string") return error.stdout; throw error; });
      const verdict = JSON.parse(output.slice(output.lastIndexOf("\n{\n") + 1)) as TestFileVerdict;
      say("verdict", { app: suite.app, passed: verdict.counts.passed, failed: verdict.counts.failed, count: affected.length });
      for (const file of verdict.files) { say("file", { status: file.status, file: file.file, seconds: file.seconds }); if (file.status !== "passed" && file.tail) console.log(file.tail.slice(-3000)); }
      if (verdict.status !== "passed") process.exitCode = 1;
    } finally {
      await relay?.close();
      if (serving !== undefined && !flags.has("--keep")) { stop.abort(new Error("journeys finished")); await serving.catch(() => undefined); }
      else if (serving !== undefined) await serving;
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
