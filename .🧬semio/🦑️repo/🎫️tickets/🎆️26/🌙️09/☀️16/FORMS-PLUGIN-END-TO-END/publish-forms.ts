/** 📤️ Previews and stages the live Forms release with the repository's static-site publisher. */
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { setTimeout as delay } from "node:timers/promises";
import { playgroundReactOutputPath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts";
import { publishStaticSite, type StaticSite, type StaticSitePublicationInput } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { resolveStaticSiteDirectories } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🏃️execution/🟦️.ts";
import { verifyStaticSiteInputs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

import { copyVerifiedFullBuildV1, fullBuildWitnessV1 } from "./forms-full-build-proof.ts";

type Acceptance = Pick<StaticSitePublicationInput, "source" | "target" | "site" | "image" | "forbiddenWords" | "signal" | "progress"> & {
  preview: string;
  verify: (origin: string) => Promise<void>;
  nativeGate: () => Promise<void>;
};

/** 🧭️ Pins publication journeys to the preview and disables inherited release-route remapping. */
export function formsPreviewJourneyEnvironment(origin: string, environment: NodeJS.ProcessEnv): NodeJS.ProcessEnv & { PLAYWRIGHT_BASE_URL: string; FORMS_JOURNEY_PATH: string; PLAY_E2E_RELEASE_ORIGINS: string } {
  const preview = new URL(origin);
  if (!/^https?:$/u.test(preview.protocol) || preview.origin !== origin || preview.username || preview.password) throw Error("Exact preview origin required");
  return { ...environment, PLAYWRIGHT_BASE_URL: origin, FORMS_JOURNEY_PATH: "/", PLAY_E2E_RELEASE_ORIGINS: "{}" };
}

type JourneyOutcome = { projectId?: string; expectedStatus?: string; status?: string; results?: { status?: string }[] };
type JourneySuite = { specs?: { id?: string; tests?: JourneyOutcome[] }[]; suites?: JourneySuite[] };
type JourneyReport = { suites?: JourneySuite[]; stats?: Record<string, unknown>; errors?: unknown };

function reportJourneys(report: JourneyReport, executed: boolean): string[] {
  const identities = new Set<string>();
  const fail = () => Error("Forms browser journeys did not all pass");
  if (!Array.isArray(report.suites) || !Array.isArray(report.errors) || report.errors.length !== 0) throw fail();
  const visit = (suite: JourneySuite) => {
    for (const spec of suite.specs ?? []) {
      if (!spec.id || !Array.isArray(spec.tests) || spec.tests.length === 0) throw fail();
      for (const test of spec.tests) {
        if (test.projectId !== "chromium" || test.expectedStatus !== "passed" ||
          (executed && (test.status !== "expected" || test.results?.length !== 1 || test.results[0]?.status !== "passed"))) throw fail();
        if (identities.has(spec.id)) throw fail();
        identities.add(spec.id);
      }
    }
    for (const child of suite.suites ?? []) visit(child);
  };
  report.suites.forEach(visit);
  if (!identities.size) throw fail();
  return [...identities].sort();
}

/** 🔍️ Records every Chromium journey selected by the exact publication configuration. */
export function discoverJourneys(report: unknown): readonly string[] {
  return reportJourneys((report ?? {}) as JourneyReport, false);
}

/** 🧾️ Requires a real pass for each discovered journey and rejects skipped, flaky or unexpected results. */
export function requirePassedJourneys(report: unknown, required: readonly string[]): number {
  const result = (report ?? {}) as JourneyReport;
  const outcomes = reportJourneys(result, true);
  const stats = result.stats;
  if (outcomes.length !== required.length || !outcomes.every((id, index) => id === required[index]) ||
    stats?.expected !== required.length || stats.skipped !== 0 || stats.unexpected !== 0 || stats.flaky !== 0) {
    throw Error("Forms browser journeys did not all pass");
  }
  return outcomes.length;
}

const nativeRunId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;

/** 🧭 Selects at most one exact native receipt source. */
export function formsNativeRunSelection(id: string | undefined, file: string | undefined): {id:string} | {file:string} | undefined {
  if (id !== undefined && file !== undefined) throw Error("Conflicting Forms native run options");
  if (id !== undefined) { if (!nativeRunId.test(id)) throw Error("Invalid Forms native run id"); return {id}; }
  if (file !== undefined) {
    if (!/^[a-zA-Z0-9][a-zA-Z0-9_-]{0,62}(?:\.[a-zA-Z0-9_-]{1,16})?$/u.test(file) || /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(file)) throw Error("Invalid Forms native run file");
    return {file};
  }
}

/** 🔐️ Requires both independent receipts before any real publication starts. */
export function formsPublicationEvidence(dryRun: boolean, build: string | undefined, native: {id:string} | {file:string} | undefined): void {
  if (build !== undefined && !nativeRunId.test(build)) throw Error("Invalid Forms build run id");
  if (!dryRun && (!build || !native)) throw Error("Full build and native evidence required");
}

/** 📄 Waits for an exact native run ID in the ticket generated directory. */
export async function waitForFormsNativeRunFile(workspace: string, generated: string, name: string, signal: AbortSignal): Promise<void> {
  const selection = formsNativeRunSelection(undefined, name);
  if (!selection || !("file" in selection)) throw Error("Invalid Forms native run file");
  let nextReport = Date.now();
  while (true) {
    signal.throwIfAborted();
    let contents: string;
    try { contents = await readFile(join(generated, selection.file), {encoding:"utf8", signal}); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      if (Date.now() >= nextReport) { console.log(`Waiting for Forms native run file: ${selection.file}`); nextReport = Date.now() + 30_000; }
      await delay(5000, undefined, {signal});
      continue;
    }
    signal.throwIfAborted();
    const id = contents.endsWith("\r\n") ? contents.slice(0, -2) : contents.endsWith("\n") ? contents.slice(0, -1) : contents;
    if (!nativeRunId.test(id)) throw Error("Invalid Forms native run id in file");
    return waitForFormsNativeRun(workspace, id, signal, generated);
  }
}

const formsManifest = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/📦️packages/🦀️rust/Cargo.toml";
const formsSubset = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any";
const nativeSources = [
  ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-native.ts",
  formsManifest, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.toml", "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock",
  ...["✍️answering/🖼️render/🦀️.rs", "✍️answering/🧪️tests/🦀️.rs", "✍️answering/🧪️tests/🧫️fixtures/🖼️multiple-resources.json",
    "👁️viewer/🚶️walkthrough/🦀️.rs", "👁️viewer/🚶️walkthrough/🧪️tests/🦀️.rs", "👁️viewer/🎭️modes/👁️view/🪟️windows/▶️try/🦀️.rs"].map(path => formsSubset + "/" + path),
];
const nativeHarnesses = [
  ["semio_s_artifact_forms_forms_diff", "mirror::answering::tests::resource_choice_pages_match_the_carrier_budget"],
  ["semio_s_artifact_forms_forms_viewer", "viewer::forms::component::walkthrough::tests::resource_choice_chunks_follow_rendered_page_sizes"],
] as const;

type NativeRun = { id: string; state: string; exitCode?: number; startedAtMs?: number; finishedAtMs?: number; command?: string };

/** 🧾️ Requires Cargo's full structured command and actual passing tests from their owning harnesses. */
async function verifyFormsNativeEvidence(workspace: string, generated: string, row: NativeRun, output: string, signal: AbortSignal): Promise<void> {
  const fail = () => Error("Forms native tests: current workspace evidence required");
  const root = resolve(workspace), capture = resolve(generated, "forms-native-capture.json");
  if (row.command !== "repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-native.ts" ||
      !Number.isFinite(row.startedAtMs) || !Number.isFinite(row.finishedAtMs) || row.startedAtMs! > row.finishedAtMs!) throw fail();
  const outerLines = output.split(/\r?\n/u);
  const lines = outerLines;
  if (outerLines.filter(line => line.startsWith("Cargo capture written to " + capture + ": ") && /, exit 0(?:\s*\/|$)/u.test(line)).length !== 1) throw fail();
  const [captureStat, ...sourceStats] = await Promise.all([stat(capture), ...nativeSources.map(path => stat(resolve(root,path)))]);
  if (!captureStat.isFile() || captureStat.mtimeMs < row.startedAtMs! - 1000 || captureStat.mtimeMs > row.finishedAtMs! + 1000 ||
      sourceStats.some(file => !file.isFile() || file.mtimeMs > row.startedAtMs!)) throw fail();
  const data = JSON.parse(await readFile(capture, {encoding:"utf8", signal})) as any;
  const args = data.command;
  if (data.schema !== "semio.cargo.capture/v1" || data.version !== 1 || data.sourceRoot !== root ||
      data.graph?.workspaceRoot !== resolve(root, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms") ||
      data.exit?.status !== 0 || data.exit?.signal !== null || data.exit?.capacity !== "none" ||
      !data.observation || data.diagnostics?.errors !== 0 || data.diagnostics?.refusedUnits !== 0 ||
      !Array.isArray(args) || args.length !== 6 || args[0] !== "test" || args[1] !== "--locked" || args[2] !== "--manifest-path" ||
      resolve(root,args[3]) !== resolve(root,formsManifest) || args[4] !== "--workspace" || args[5] !== "--lib" ||
      data.receipt?.path !== capture + ".receipt.json" || !/^[0-9a-f]{64}$/u.test(data.receipt?.sha256 ?? "")) throw fail();
  const receiptStat = await stat(data.receipt.path);
  if (!receiptStat.isFile() || receiptStat.mtimeMs < row.startedAtMs! - 1000 || receiptStat.mtimeMs > row.finishedAtMs! + 1000) throw fail();
  const bytes = await readFile(data.receipt.path, {signal});
  if (createHash("sha256").update(bytes).digest("hex") !== data.receipt.sha256) throw fail();
  const proof = JSON.parse(bytes.toString("utf8")) as any;
  if (proof.schema !== "semio.cargo.provenance-receipt/v1" || proof.status !== 0 || proof.cancelled !== false ||
      proof.cwd !== root || proof.manifest !== resolve(root,"✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.toml") ||
      JSON.stringify(proof.args) !== JSON.stringify(args)) throw fail();
  let harness = ""; const counts = new Map(nativeHarnesses.map(([,name]) => [name,0]));
  for (const line of lines) {
    const running = /^\s*Running\s+.+\(([^()]+)\)\s*$/u.exec(line);
    if (running) {
      const file = running[1]!.split(/[\\/]/u).at(-1)!.replace(/\.exe$/u, "");
      harness = /^(.*)-[0-9a-f]+$/u.exec(file)?.[1] ?? "";
    } else {
      const test = /^test (.+) \.\.\. (.+)$/u.exec(line);
      if (!test) continue;
      for (const [owner,name] of nativeHarnesses) if (test[1] === name) {
        if (harness !== owner || test[2] !== "ok") throw fail();
        counts.set(name, counts.get(name)! + 1);
      }
    }
  }
  if ([...counts.values()].some(count => count !== 1)) throw fail();
}

/** 🚦 Waits for the exact native test run without publishing on refusal or cancellation. */
export async function waitForFormsNativeRun(workspace: string, id: string, signal: AbortSignal, generated = join(import.meta.dir,"🗑️generated")): Promise<void> {
  if (!nativeRunId.test(id)) throw Error("Invalid Forms native run id");
  let nextReport = Date.now();
  while (true) {
    signal.throwIfAborted();
    const directory = join(workspace, ".cache", "f", "runs", id);
    const row = JSON.parse(await readFile(join(directory,"run.json"), "utf8")) as NativeRun;
    signal.throwIfAborted();
    if (row.id !== id) throw Error(`Unexpected repo run id for ${id}`);
    if (row.state === "finished" && row.exitCode === 0) {
      await verifyFormsNativeEvidence(workspace,generated,row,await readFile(join(directory,"output.log"),{encoding:"utf8",signal}),signal);
      return;
    }
    if (row.state !== "running") throw Error(`Forms native tests: repo run ${id} ended with ${row.state} (${row.exitCode ?? "unknown exit"})`);
    if (Date.now() >= nextReport) { console.log(`Waiting for Forms native tests: ${id}`); nextReport = Date.now() + 30_000; }
    await delay(5000, undefined, { signal });
  }
}

/** 🧫️ Runs acceptance against the same staged bytes the publisher will install. */
export async function stageAcceptedPages({ preview, verify, nativeGate, target, ...publication }: Acceptance) {
  await mkdir(join(preview, ".git"), { recursive: true });
  await writeFile(join(preview, "CNAME"), `${publication.site.host}\n`);
  const verifiedPreview = await publishStaticSite({ ...publication, target: preview });
  const { server, origin } = await serveStaticSite(preview);
  try {
    await verify(origin);
    publication.signal?.throwIfAborted();
  } finally {
    await closeStaticSite(server);
  }
  publication.signal?.throwIfAborted();
  await nativeGate();
  publication.signal?.throwIfAborted();
  return publishStaticSite({ ...publication, target, verifiedPreview: { scope: "publication", receipt: verifiedPreview } });
}

if (import.meta.main) {
  const root = resolve(import.meta.dir, "../../../../../../..");
  const { values, positionals: [checkout, ...extra] } = parseArgs({
    allowPositionals: true, options: { "dry-run": { type: "boolean" }, "native-run": { type: "string" }, "native-run-file": { type: "string" }, "build-run": { type: "string" } },
  });
  const nativeSelection = formsNativeRunSelection(values["native-run"], values["native-run-file"]);
  const buildRun = values["build-run"];
  formsPublicationEvidence(values["dry-run"] === true, buildRun, nativeSelection);
  if (extra.length) throw Error("Usage: repo publish-forms.ts [--dry-run] [--native-run id | --native-run-file name] [checkout]");
  const staging = playgroundReactOutputPath(root, root, { variant: "forms" }, "release");
  const { distribution, checkout: target } = await resolveStaticSiteDirectories(staging, resolve(checkout ?? join(dirname(root), "forms.semio-tech.com")))
    .catch((error: NodeJS.ErrnoException) => {
      if (error.code === "ENOENT" && error.path === staging) throw Error(`The live Forms release distribution is missing at ${staging}`, { cause: error });
      throw error;
    });
  const controller = new AbortController();
  const cancel = () => { controller.abort(new Error("Publication cancelled")); process.exitCode = 130; };
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  const { signal } = controller;
  const site: StaticSite = sites.forms;
  let work: string | undefined;
  try {
    const generated = join(import.meta.dir, "🗑️generated");
    await mkdir(generated, { recursive: true });
    const scratch = join(root, ".cache/scratch");
    await mkdir(scratch, { recursive: true });
    work = await mkdtemp(join(scratch, "p-"));
    let candidate = distribution;
    if (buildRun) {
      const receipt = join(root, ".cache", "f", "runs", buildRun);
      const witness = fullBuildWitnessV1(buildRun, JSON.parse(await readFile(join(receipt, "run.json"), { encoding: "utf8", signal })), await readFile(join(receipt, "output.log"), { encoding: "utf8", signal }));
      candidate = join(work, "s");
      await copyVerifiedFullBuildV1(distribution, candidate, witness, signal);
    }
    await verifyStaticSiteInputs(candidate, site.requiredFiles, signal);
    const source = join(work, "b");
    await packStaticSite({
      source: candidate, out: source, documentStorage: site.documentStorage, versioned: site.versioned,
      signal, notices: site.packages && { license: join(root, "LICENSE.md"), modules: join(root, "node_modules"), packages: site.packages },
      progress: ({ done, total }) => { if (done === total || done % 100 === 0) console.log(`Pack ${done}/${total}`); },
    });
    const publication = {
      source, target, site, signal, image: await readFile(join(root, site.image)), forbiddenWords: [userInfo().username],
      progress: ({ phase, done, total }: Parameters<NonNullable<StaticSitePublicationInput["progress"]>>[0]) => {
        if (done === total || done % 100 === 0) console.log(`${phase} ${done}/${total}`);
      },
    };
    const receipt = values["dry-run"] ? await publishStaticSite({
      ...publication, dryRun: true,
      changes({ write, replace, remove, unchanged }) {
        for (const [kind, paths] of Object.entries({ write, replace, remove })) for (const path of paths) console.log(`${kind} ${path}`);
        console.log(`write ${write.length}, replace ${replace.length}, remove ${remove.length}, unchanged ${unchanged.length}`);
      },
    }) : await stageAcceptedPages({
      ...publication, preview: join(work, "v"),
      nativeGate: () => {
        if (!nativeSelection) throw Error("Full build and native evidence required");
        return "id" in nativeSelection ? waitForFormsNativeRun(root, nativeSelection.id, signal) : waitForFormsNativeRunFile(root, generated, nativeSelection.file, signal);
      },
      async verify(origin) {
        const output = await mkdtemp(join(generated, "j-"));
        const listing = join(output, "discovery.json");
        const report = join(output, "report.json");
        const runJourneys = (result: string, args: string[]) => new Promise<void>((passed, failed) => {
          const browser = spawn("repo", [
            "tools", "exec", "bun", "--", join(import.meta.dir, "forms-journeys-run.ts"),
            origin, "--forbid-only", ...args,
          ], { cwd: root, signal, stdio: "inherit", env: formsPreviewJourneyEnvironment(origin, { ...process.env, PLAYWRIGHT_JSON_OUTPUT_FILE: result }) });
          browser.once("error", failed);
          browser.once("exit", code => code === 0 ? passed() : failed(Error(`Forms browser journeys failed (${code ?? "interrupted"})`)));
        });
        await runJourneys(listing, ["--list", "--reporter=json"]);
        const required = discoverJourneys(JSON.parse(await readFile(listing, "utf8")));
        console.log(`Running ${required.length} Forms journeys at ${origin}. Failure artifacts: ${output}`);
        await runJourneys(report, ["--trace", "retain-on-failure", "--output", join(output, "results"), "--reporter=line,json"]);
        const passed = requirePassedJourneys(JSON.parse(await readFile(report, "utf8")), required);
        console.log(`Passed ${passed} Forms browser journeys.`);
      },
    });
    console.log(`${values["dry-run"] ? "Would stage" : "Staged"} Forms release ${receipt.release} with ${receipt.files.length} files.`);
  } finally {
    process.removeListener("SIGINT", cancel);
    process.removeListener("SIGTERM", cancel);
    if (work) await rm(work, { recursive: true, force: true });
  }
}
