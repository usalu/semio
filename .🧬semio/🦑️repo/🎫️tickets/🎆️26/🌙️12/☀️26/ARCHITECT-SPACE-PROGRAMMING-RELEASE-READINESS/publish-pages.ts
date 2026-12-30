import assert from "node:assert/strict";
import { requireOptimizedArchitectCoresV1 } from "./architect-production-cores.ts";
import { preparedProgrammingCohortV1, verifyPreparedProgrammingPageV1 } from "./prepared-pages.ts";
import { COMPONENT_RECEIPT_FILE } from "@semio-tech/framework-plugin/describe/component-receipt";
import type { PlayModuleCatalogV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/🟦️.ts";
import { PUBLISHED_CATALOG_TARGETS_V1, pagesOwnedTargetV1 } from "./pages-owned-targets.ts";
import { architectBrowserDescriptorRunV1, architectBrowserReleaseReportV1, requireArchitectBrowserReleaseBindingV1 } from "./browser-describe-receipt.ts";
import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { setTimeout } from "node:timers/promises";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { publishedCatalogProjectionRootV1, readGeneratedCatalogProjection, resolveProjectedPluginIdsV1 } from "@semio-tech/plugin-registry/catalog-view";
import { MODULE_PLUGIN_ROUTE } from "@semio-tech/plugin-registry/deployment";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const workspace = resolve(ticket, "../../../../../../..");
const checkout = resolve(workspace, "../programming.semio-tech.com");
const generated = join(ticket, "🗑️generated");
const host = "programming.semio-tech.com";
const installer = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts";
const environment: NodeJS.ProcessEnv = { ...process.env, SEMIO_PLAY_SITE: "programming" };
delete environment.SEMIO_HOST_CAPACITY;
delete environment.SEMIO_TECH_PLAY_SCOPE;
delete environment.SEMIO_TECH_PLAY_SITE;
const controller = new AbortController();
const cancel = (signal: string) => controller.abort(new Error(`Cancelled by ${signal}`));
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);

/** 🏃 Runs one repository action and keeps its output attached to the caller. */
async function repo(args: string[], capture = false): Promise<string> {
  controller.signal.throwIfAborted();
  const child = Bun.spawn(["repo", ...args], { cwd: workspace, env: environment, stdout: capture ? "pipe" : "inherit", stderr: "inherit", signal: controller.signal });
  const output = child.stdout ? await new Response(child.stdout).text() : "";
  const code = await child.exited;
  assert.equal(code, 0, `Repository action failed (${code}): ${args.join(" ")}`);
  return output;
}

/** 🧾 Captures the verified release identity while streaming the repository output. */
async function verifiedStandaloneCohort(args: string[]): Promise<string> {
  const child = Bun.spawn(["repo", ...args], { cwd: workspace, env: environment, stdout: "pipe", stderr: "pipe", signal: controller.signal });
  const digests = new Set<string>();
  const record = (line: string) => {
    const digest = line.match(/Play standalone verified cohort ([a-f0-9]{64})\s*$/)?.[1];
    if (digest) digests.add(digest);
  };
  const drain = async (input: ReadableStream<Uint8Array>, emit: (text: string) => void) => {
    let pending = "";
    for await (const chunk of input.pipeThrough(new TextDecoderStream())) {
      emit(chunk);
      const lines = (pending + chunk).split("\n");
      pending = lines.pop() ?? "";
      for (const line of lines) record(line);
    }
    record(pending);
  };
  await Promise.all([drain(child.stdout, chunk => process.stdout.write(chunk)), drain(child.stderr, chunk => process.stderr.write(chunk))]);
  assert.equal(await child.exited, 0, "Standalone release build failed.");
  assert.equal(digests.size, 1, "The standalone build must emit exactly one verified cohort identity.");
  return [...digests][0]!;
}

/** 🏗️ Selects the authored standalone target and keeps its verified cohort identity. */
function buildStandalone(target: "build-standalone" | "publish-standalone"): Promise<string> {
  const task = `@semio-tech/semio-tech-play:${target}:release`;
  const stream = "--output=stream-without-prefixes";
  return verifiedStandaloneCohort(target === "publish-standalone" ? pagesOwnedTargetV1(task, [stream]) :
    ["--tool=semio", "run", task, "--parallel=1", "--language=en", stream]);
}

const describeRun = process.argv[2];
const { positionals, values } = parseArgs({
  args: process.argv.slice(3),
  allowPositionals: true,
  options: { cohort: { type: "string" }, "published-components": { type: "boolean" }, "native-prepare": { type: "boolean" }, prepared: { type: "string" }, after: { type: "string", multiple: true } },
});
const [mode = "proof"] = positionals;
assert.ok((mode === "proof" || mode === "production" || mode === "proof-then-production") && positionals.length <= 1, "Select a Pages publication gate.");
const gates = mode === "proof-then-production" ? ["proof", "production"] as const : [mode];
const resumeCohort = values.cohort;
const publishedComponents = values["published-components"] === true;
const nativePrepare = values["native-prepare"] === true;
const preparedRun = values.prepared;
assert.ok([resumeCohort !== undefined, publishedComponents, nativePrepare, preparedRun !== undefined].filter(Boolean).length <= 1,
  "Select at most one retained cohort, published-components, native preparation or finished preparation route.");
if (resumeCohort !== undefined) assert.match(resumeCohort, /^[a-f0-9]{64}$/, "A verified cohort SHA-256 is required to resume publication.");

assert.ok(describeRun, "An Architect descriptor run receipt is required.");
let preparedCommand: string | undefined;
const pending = new Set([describeRun, ...(values.after ?? []), ...(preparedRun === undefined ? [] : [preparedRun])]);
for (const id of pending) assert.match(id, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/, "A repository run receipt is required.");
while (pending.size) {
  await Promise.all([...pending].map(async id => {
    const receipt = JSON.parse(await repo(["run-record", "show", id, "--json"], true));
    if (id === describeRun) assert.ok(architectBrowserDescriptorRunV1(receipt.command), "The receipt must belong to the Architect browser descriptor command.");
    if (receipt.state === "running") return;
    assert.equal(receipt.state, "finished", `Required run ${id} ended as ${receipt.state}`);
    assert.equal(receipt.exitCode, 0, `Required run failed: ${id}`);
    if (id === preparedRun) preparedCommand = receipt.command;
    pending.delete(id);
  }));
  if (pending.size) await setTimeout(30_000, undefined, { signal: controller.signal });
}

/** 📄️ Reads a bounded regular build evidence file from a trusted local run. */
async function readEvidence(path: string): Promise<string> {
  const info = await lstat(path);
  assert.ok(info.isFile() && info.size > 0 && info.size <= 64 * 1024 * 1024, `Invalid build evidence file: ${path}`);
  return readFile(path, "utf8");
}

const output = await readEvidence(join(workspace, ".cache", "f", "runs", describeRun, "output.log"));
const report = architectBrowserReleaseReportV1(output);
assert.ok(isAbsolute(report) && basename(report) === "report.md", "The compiler must report its absolute telemetry path.");
const leaves = JSON.parse(await readEvidence(join(dirname(report), "provenance", "leaves.json")));

const descriptorDirectory = join(workspace, "🌎️hub/🧩️compositions/🏛️architect/🧩️component");
const [descriptorJson, descriptorPack] = await Promise.all([
  readFile(join(descriptorDirectory, "🔣️.json")),
  readFile(join(descriptorDirectory, "🛂️.descriptor.semio")),
]);
const liveDescriptor = verifySemanticDescriptorPairBytesV1(descriptorJson, descriptorPack);
assert.equal(liveDescriptor.pluginId, "architect", "The live descriptor must belong to Architect.");

const prepared = preparedRun === undefined ? undefined : preparedProgrammingCohortV1(preparedCommand ?? "",
  await readEvidence(join(workspace, ".cache", "f", "runs", preparedRun, "output.log")), generated);

console.log(`Architect descriptor verified for ${mode} publication.`);
if (!resumeCohort && !nativePrepare && !prepared) {
  if (publishedComponents) {
    for (const target of PUBLISHED_CATALOG_TARGETS_V1) await repo(pagesOwnedTargetV1(target));
  } else {
    await repo(["--tool=semio", "run", "@semio-tech/s-dev-composition:generate", "--parallel=1", "--language=en"]);
  }
  const catalogRoot = publishedCatalogProjectionRootV1(workspace, {});
  assert.ok(catalogRoot, "The authored S catalog publication is required.");
  const catalog = readGeneratedCatalogProjection(catalogRoot);
  assert.ok(catalog.playgrounds.some(row => row.variant === "architect" && row.pluginId === "architect"), "The generated catalog has no Architect playground.");
  const components = resolveProjectedPluginIdsV1("architect", catalog.entries, catalog.playgrounds);
  assert.ok(components.includes("architect"), "The generated catalog did not admit the Architect component closure.");
  console.log(`Architect catalog admitted ${components.join(", ")} for the standalone snapshot.`);
}
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "p-"));
try {
  if (publishedComponents) await repo(pagesOwnedTargetV1("@semio-tech/semio-tech-play:bundle:release"));
  const exportDirectory = prepared?.directory ?? join(scratch, "c");
  const expected = prepared?.cohort ?? (nativePrepare
    ? await verifiedStandaloneCohort(["tools", "exec", "--light", "repo", "--", "./📜️script.ts", "site", "programming", "prepare", exportDirectory])
    : resumeCohort ?? await buildStandalone(publishedComponents ? "publish-standalone" : "build-standalone"));
  if (resumeCohort) console.log(`Resuming from verified cohort ${expected}`);
  if (!nativePrepare && !prepared) await repo(pagesOwnedTargetV1("@semio-tech/semio-tech-play:release-export:release", ["--", exportDirectory, "--cohort", expected]));
  const cohort = await readFile(join(exportDirectory, "🔣️cohort.json"));
  assert.equal(createHash("sha256").update(cohort).digest("hex"), expected, "The exported cohort differs from the verified build.");
  const source = prepared ? await verifyPreparedProgrammingPageV1(exportDirectory, expected, controller.signal) : join(exportDirectory, "play");
  assert.equal((await readFile(join(source, "CNAME"), "utf8")).trim(), host, "Unexpected Pages cohort host.");
  const catalog = JSON.parse(await readEvidence(join(source, MODULE_PLUGIN_ROUTE.replace(/^\/+/, ""), "🧾️catalog.json"))) as PlayModuleCatalogV1;
  requireArchitectBrowserReleaseBindingV1(leaves, catalog, liveDescriptor.semanticSha256);
  for (const gate of gates) {
    if (gate === "production") {
      const row = catalog.modules.find(module => module.pluginId === "architect")!;
      const route = MODULE_PLUGIN_ROUTE.replace(/^\/+/, "");
      assert.equal(row.route, route, "The packed Architect module must belong to the plugin route.");
      assert.match(row.directory, /^[^/\\]+$/u, "Invalid packed Architect module directory.");
      assert.ok(row.directory !== "." && row.directory !== "..", "Invalid packed Architect module directory.");
      const moduleDirectory = join(source, route, row.directory);
      const evidence = JSON.parse(await readEvidence(join(moduleDirectory, "🧾️transpile.json")));
      await requireOptimizedArchitectCoresV1(moduleDirectory, row.files.map(file => file.path), evidence,
        await readFile(join(moduleDirectory, COMPONENT_RECEIPT_FILE)), row.receipt.wasmSha256, controller.signal);
      console.log("The packed Architect cores match the applied release optimization.");
    }
    const verifier = join(ticket, gate === "proof" ? "verify-programming-proof.ts" : "verify-programming-release.ts");
    console.log(`Running the staged Architect ${gate} browser gate for cohort ${expected}.`);
    await repo([installer, "static-site", "programming", source, checkout, "--verify-with", relative(workspace, verifier)]);
    await repo(["tools", "exec", "--light", "bun", "--", "run", gate === "proof" ? verifier : join(ticket, "verify-pages.ts"), checkout]);
    console.log(gate === "production" ? `Architect production staged gate (including large Checks) and installed smoke verified at ${checkout} | cohort ${expected}` : `Architect proof staged and installed gates verified at ${checkout} | cohort ${expected}`);
  }
} finally {
  await rm(scratch, { recursive: true, force: true });
}
