import { acceptanceProductsRootV1, verifyAcceptanceCut } from "./acceptance-cut.ts";
import { python } from "./command-python.ts";
import touch from "./acceptance-touch.json";
import { acceptanceSuiteEnvironmentV1 } from "./acceptance-suite.mjs";
import { officialHost, officialReceiptsComplete, waitForOfficialHost } from "./acceptance-host.mjs";
import { nativeGatePassed } from "./acceptance-native.mjs";
import { productFingerprint } from "./browser-fingerprint.ts";
import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { assessCoverage, auditInventory, verbRoster, type Feature } from "./acceptance-coverage.mjs";
import { CONNECTED_AGENT_FILE, CONNECTED_AGENT_TEXT, CONNECTED_FILE, CONNECTED_TEXT, connectedPdfVerdicts } from "./connected-pdf-evidence.mjs";
import { resolveManifestActionSets, type ManifestWithActionSets } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧺️action-sets/🟦️.ts";

/** ✅️ Runs the PDF 1.7 editor acceptance gates and browser sweeps with isolated fixtures, host data and reports.
 * Usage: repo tools exec --light bun -- <ticket>/acceptance.ts [gates] [e2e]
 * Run both stages by default. The inventory stage validates the manifest by itself.
 * @see ./🗺️feature-inventory.md */

const here = import.meta.dir;
const root = process.cwd();
const args = process.argv.slice(2);
const stages = args.length > 0 ? args : ["gates", "e2e"];
if (stages.some(stage => !["gates", "e2e", "inventory"].includes(stage))) throw new Error(`Unknown stages: ${stages.join(", ")}`);
const outputRoot = join(here, "🗑️generated");
await mkdir(outputRoot, { recursive: true });
const generated = await mkdtemp(join(outputRoot, "a-"));
const fixtures = join(generated, "f");
const productsRoot = acceptanceProductsRootV1(root);
const hostState = join(productsRoot, `pdf-${basename(generated)}`);
let browserModules = join(productsRoot, "browser/prototype/modules/📘️stdio-pdf");
const pdfCargo = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--manifest-path", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml"];
const committed = join(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json");
/** 🛡️ Every suite runs under a machine-wide capacity grant: the host warden SIGKILLs a headless-browser tree that holds no grant (the cause of every "Target page, context or browser has been closed"). */
const suiteGrant = ["repo", "capacity", "run", "--memory=2048", "--"];
const locales = ["en", "de"];
const localized = (...steps: string[]) => locales.flatMap(locale => steps.map(step => `${step}-${locale}`));
const suites: { id: string; source: string; steps: string[]; device?: string }[] = [
  { id: touch.id, source: touch.source, steps: touch.steps, device: touch.device },
  { id: "journey", source: "pdf-pane-journey.ts", steps: [] },
  { id: "content", source: "sweep-content.ts", steps: [] },
  { id: "document", source: "sweep-document.ts", steps: localized("docA", "invalid", "inline", "transfer", "fixtures", "encrypt", "large") },
  { id: "protected", source: "protected-open.ts", steps: [] },
  { id: "annotations", source: "sweep-annotations.ts", steps: [] },
  { id: "views", source: "sweep-views-history.ts", steps: [...localized("view", "undo-rail", "undo-keys", "fail", "obj", "det", "deti", "pal", "rev", "tedit-new", "tedit-overwrite", "tedit-back", "history-filter", "history-withdraw", "history-replay", "hedit"), "history-opened", "ckpt", "ckpt-de", "shell", "webgpu", "cancel", "cancel-de"] },
];
const rust = ["inferences", "pdf-snapshot-value-tests", "io-export", "page-editor-tests", "page-editor-authoring-tests", "pdf17-editor-test-harness", "pdf17-natural-route-tests", "pdf17-save-route-tests", "editor-kit", "editor-document", "image-route", "save-cause", "native-save", "native-save-original-tests"];
type Check = { stage: string; name: string; command: string[]; exit: number; seconds: number; log: string };
type Verdict = { step: string; pass: boolean; suite: string; evidence?: unknown };
type Verb = { id: string };
type App = ManifestWithActionSets["apps"][number] & {
  commands?: Verb[];
  modes?: { commands?: Verb[] }[];
  windowKinds: { actions?: Verb[] }[];
};
type PdfManifest = Omit<ManifestWithActionSets, "apps"> & { apps: App[] };
const checks: Check[] = [];
const verdicts: Verdict[] = [];
const children = new Set<ReturnType<typeof Bun.spawn>>();
const servers = new Map<string, ReturnType<typeof Bun.spawn>>();
const cancellation = new AbortController();
let cancelled = false;
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.on(signal, () => {
    cancelled = true;
    cancellation.abort(new Error("Acceptance cancelled while waiting for the PDF host"));
    for (const child of [...children, ...servers.values()]) child.kill(signal);
  });
}

console.log(`Acceptance report: ${join(generated, "report.json")}`);
const manifest = JSON.parse(await readFile(join(here, "acceptance-features.json"), "utf8")) as { features: Feature[] };

async function inventoryAt(path: string) {
  const { manifest } = JSON.parse(await readFile(path, "utf8")) as { manifest: PdfManifest };
  const { apps } = resolveManifestActionSets(manifest);
  const app = apps.find(candidate => candidate.id === "s.stdio.pdf@1.7/*#editor");
  if (!app) throw new Error(`PDF 1.7 editor descriptor is missing from ${path}`);
  return verbRoster(app);
}

const inventory = auditInventory(await inventoryAt(committed), manifest.features);

/** 🏃 Runs a command with separate file-backed logs, leaving partial evidence available on failure. */
async function run(stage: string, name: string, command: string[], env: Record<string, string> = {}) {
  if (cancelled) throw new Error("Acceptance cancelled");
  const log = join(generated, `${name.replace(/[^\w.-]+/gu, "_")}.log`);
  const started = Date.now();
  console.log(`RUN  ${stage} ${name}`);
  const childEnv: NodeJS.ProcessEnv = stage === "e2e" ? acceptanceSuiteEnvironmentV1(process.env, { SEMIO_LANGUAGE: "en", ...env }) : { ...process.env, SEMIO_LANGUAGE: "en", ...env };
  const active = Bun.spawn(command, { cwd: root, env: childEnv, stdout: Bun.file(log), stderr: Bun.file(`${log}.err`) });
  children.add(active);
  const exit = await active.exited.finally(() => children.delete(active));
  checks.push({ stage, name, command, exit, seconds: Math.round((Date.now() - started) / 1000), log });
  console.log(`${exit === 0 ? "PASS" : "FAIL"} ${stage} ${name} (exit ${exit})`);
  return exit;
}

async function loadHost(slot: number) {
  const ready = join(generated, `ready-${slot}`);
  const state = `${hostState}-${slot}`;
  const server = Bun.spawn([process.execPath, join(here, "serve-pdf-native.ts")], {
    cwd: root,
    env: { ...process.env, S_OS_PORT: "0", S_DATA_DIR: join(state, "data"), SEMIO_VITE_CACHE_DIRECTORY: join(state, "vite"), PDF_HOST_READY: ready },
    stdout: Bun.file(join(generated, `host-${slot}.log`)), stderr: Bun.file(join(generated, `host-${slot}.log.err`)),
  });
  servers.set(state, server);
  const deadline = Date.now() + 300_000;
  for (; !cancelled && Date.now() < deadline; await Bun.sleep(500)) {
    if (server.exitCode !== null) throw new Error(`PDF host exited with ${server.exitCode}`);
    const address = await readFile(ready, "utf8").catch(() => "");
    if (/^http:\/\/127\.0\.0\.1:\d+\/$/u.test(address) && await fetch(address, { signal: AbortSignal.timeout(5000) }).then(response => response.ok, () => false)) return address;
  }
  throw new Error(cancelled ? "Acceptance cancelled while starting the PDF host" : "The PDF editor host did not answer within 300 s");
}


let error: string | undefined;
let product: Awaited<ReturnType<typeof productFingerprint>> | undefined;
let stagedInventory: typeof inventory | undefined;
let componentReceipt: unknown;
try {
  if (stages.includes("gates")) {
    await run("gates", "cut-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", join(here, "acceptance-cut.test.ts")]);
    await run("gates", "touch-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", join(here, "acceptance-touch.test.ts")]);
    await run("gates", "acceptance-matrix-contract", ["repo", "tools", "exec", "--light", "node", "--", "--test", join(here, "acceptance-coverage.test.mjs")]);
    await run("gates", "pdf-xref-oracle", [...python, join(here, "test-xref-oracle.py")]);
    const proofTests = ["worker-core-network.test.ts", "worker-cdp.test.ts", "proof-receipt.test.ts", "retirement-proof.test.ts", "acceptance-native.test.ts", "connected-runtime-path.test.ts", "pdf-custody.test.ts", "native-pdf-custody.test.ts", "connected-pdf-fresh.test.ts", "connected-pdf-catalog.test.ts"];
    await run("gates", "browser-proof-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", ...proofTests.map(file => join(here, file))]);
    for (const target of ["check", "build", "test"]) await run("gates", `repo-stdio-pdf-${target}`, ["repo", "--tool=semio", "--workers=off", "run", `@semio-tech/stdio-pdf:${target}`, "--language=en", "--parallel=1"]);
    await run("gates", "typecheck-harness", ["repo", "capacity", "run", "--memory=3584", "--", process.execPath, join(here, "typecheck-pdf-harness.ts"), ...["acceptance.ts", "journey-kit.ts", ...suites.map(suite => suite.source), "serve-pdf-native.ts", "probe-connected-pdf-peers.ts", "probe-pdf-live-export.ts", "run-connected-pdf-native.ts", "connected-pdf-owner.ts"].map(file => join(here, file))]);
    const nativeGate = "cargo-pdf-native";
    const contractGate = "cargo-stdio-contract-editing-details";
    const anchorPdfs = join(generated, "anchor-pdfs");
    await mkdir(anchorPdfs);
    const packages = ["pdf17-registered-edit-tests", "pdf17-media-in-tests", ...rust].map(crate => `semio-s-artifact-stdio-pdf-${crate}`);
    const nativeEnv = { SEMIO_PDF_CLIPBOARD_ANCHOR_DIR: anchorPdfs, RUST_MIN_STACK: String(64 << 20), RUST_TEST_THREADS: "1" };
    await run("gates", nativeGate, [...pdfCargo, ...packages.flatMap(crate => ["-p", crate]), "--no-fail-fast"], nativeEnv);
    await run("gates", contractGate, [...pdfCargo.slice(0, -1), "✏️s/🔌️plugins/🗄️stdio/Cargo.toml", "-p", "semio-s-artifact-stdio-contract-editing-details", "--no-fail-fast"], nativeEnv);
    const nativeLogs = { pdf: await readFile(join(generated, `${nativeGate}.log`), "utf8"), contract: await readFile(join(generated, `${contractGate}.log`), "utf8") };
    const passed = (test: string) => nativeGatePassed(nativeLogs, "pdf", test);
    for (const [test, step] of [
      ["registered_pdf_draft_publishes_once_refuses_stale_and_undoes_redoes", "revision-guarded page draft applies, undoes, redoes and refuses stale input"],
      ["registered_pdf_png_picker_publishes_an_atomic_revision_guarded_image_edit", "PNG import publishes the RGB samples and soft mask atomically and rejects stale or reused picker input"],
      ["details_root_add_window_is_served_for_the_real_edited_pdf", "the edited PDF serves the exact window of Details Add rows"],
    ] as const) {
      verdicts.push({ suite: "native", step, pass: passed(test) });
    }
    verdicts.push({ suite: "native", step: "Details Add rows carry the exact typed insertion arguments", pass: nativeGatePassed(nativeLogs, "contract", "root_add_section_uses_the_parent_window_path_for_all_seven_variants") });
    const anchors = passed("clipboard_places_multiple_rectangles_at_each_anchor")
      && await run("gates", "clipboard-anchor-oracle", [...python, join(here, "oracle-content.py"), "clipboard-anchors", anchorPdfs]) === 0;
    verdicts.push({ suite: "native", step: "all seven Paste anchors translate a two-object selection and agree with both PDF readers", pass: anchors });
  }

  if (stages.includes("e2e")) {
    const official = officialHost(process.env);
    const wasm = process.env.PDF_ACCEPTANCE_WASM_DIR;
    const described = process.env.PDF_ACCEPTANCE_DESCRIPTOR_DIR;
    if (Boolean(wasm) !== Boolean(described)) throw new Error("Native component staging requires both the Wasm directory and the native descriptor directory");
    const build = wasm && described
      ? [process.execPath, join(here, "stage-pdf-component.ts"), wasm, join(generated, "transpile"), described]
      : ["repo", "run", "@semio-tech/framework-os-dev:plugin", "--", "stdio-pdf-1-7"];
    const stagedProof = process.env.PDF_ACCEPTANCE_STAGED_PROOF;
    if (stagedProof) {
      if (wasm || described) throw new Error("Choose a verified staged product or component build inputs");
      const verified = JSON.parse(await readFile(stagedProof, "utf8"));
      if (official) browserModules = await verifyAcceptanceCut(productsRoot, official.cut.module, official.cut.sourceRoot, verified, official.instance, root, cancellation.signal);
      if (!isDeepStrictEqual(verified.files, await productFingerprint(browserModules))) throw new Error("Served PDF product differs from the verified staging receipt");
      if (official && !isDeepStrictEqual(verified.files, await productFingerprint(join(official.instance, "modules", "📘️stdio-pdf")))) throw new Error("Official PDF instance differs from the verified staging receipt");
    } else if (await run("setup", "build-browser-plugin", build, { SEMIO_BUILD_MODE: "prototype", SEMIO_PLUGIN: "stdio-pdf-1-7", SEMIO_RENDERER: "react", SEMIO_PLUGIN_CATALOG: join(root, "✏️s", "🧑‍💻dev", "🧩️catalog", "🤖️generated") }) !== 0) throw new Error("PDF browser plugin build or descriptor verification failed");
    await mkdir(fixtures);
    for (const fixture of ["document", "content", "annotations", "resources", "png"]) {
      if (await run("setup", `fixture-${fixture}`, [...python, join(here, `${fixture}-fixture.py`), fixtures]) !== 0) throw new Error(`Failed to generate ${fixture} fixtures`);
    }
    stagedInventory = auditInventory(await inventoryAt(join(browserModules, "🔣️.json")), manifest.features);
    product = await productFingerprint(browserModules);
    componentReceipt = await readFile(join(browserModules, "🧾️receipt.json"), "utf8").then(value => JSON.parse(value), () => undefined);
    const pending = [...suites];
    const worker = async (slot: number) => {
      const address = official?.url ?? await loadHost(slot);
      if (official) await waitForOfficialHost(address, cancellation.signal);
      for (let suite = pending.shift(); suite; suite = pending.shift()) {
        const { id, source, steps, device } = suite;
        const folder = join(generated, id);
        await run("e2e", `suite-${id}`, [...suiteGrant, process.execPath, join(here, source), ...steps], {
          ...(device ? { PDF_JOURNEY_DEVICE: device } : {}),
          PDF_PANE_URL: address, PDF_JOURNEY_OUT: join(basename(generated), id), PDF_JOURNEY_FIXTURES: fixtures, REBUILT: "1",
          ...(official ? { PDF_OFFICIAL_COMPONENT_PROOF: official.proof, PDF_OFFICIAL_INSTANCE: official.instance } : {}),
        });
        try {
          const entries = JSON.parse(await readFile(join(folder, "journey.json"), "utf8")) as Omit<Verdict, "suite">[];
          if (!entries.length || entries.some(entry => typeof entry.step !== "string" || typeof entry.pass !== "boolean")) throw new Error("empty or invalid journey verdicts");
          verdicts.push(...entries.map(verdict => ({ ...verdict, suite: id })));
        } catch (caught) {
          verdicts.push({ suite: id, step: "suite emits verdicts", pass: false, evidence: String(caught) });
        }
        const oracle = id === "protected"
          ? [join(here, "persistence-oracle.py"), "--password", "user", "--require-encryption", "--required-text", "Plain Page", folder]
          : [join(here, "journey-oracle.py"), "all", folder];
        await run("e2e", `oracle-${id}`, [...python, ...oracle]);
      }
    };
    const jobs = official?.jobs ?? Number(process.env.PDF_ACCEPTANCE_JOBS ?? 2);
    if (!Number.isInteger(jobs) || jobs < 1 || jobs > suites.length) throw new Error(`PDF_ACCEPTANCE_JOBS must be between 1 and ${suites.length}`);
    const workers = await Promise.allSettled(Array.from({ length: jobs }, (_, slot) => worker(slot)));
    for (const result of workers) if (result.status === "rejected") throw result.reason;
    if (official) {
      const receipts = verdicts.filter(verdict => verdict.suite === "journey" && verdict.step === "the official browser received fresh PDF 1.7 editor WASM");
      verdicts.push({ suite: "journey", step: "both official locale journeys verify delivered editor cores", pass: officialReceiptsComplete(verdicts), evidence: { receipts: receipts.length } });
      verdicts.push({ suite: touch.id, step: "both official touch locales verify delivered editor cores", pass: officialReceiptsComplete(verdicts, touch.id) });
    }
    const connectedProof = process.env.PDF_ACCEPTANCE_CONNECTED_REPORT;
    if (connectedProof) {
      const proof = JSON.parse(await readFile(connectedProof, "utf8"));
      const pdf = join(dirname(connectedProof), CONNECTED_FILE);
      const bytes = await readFile(pdf).catch(() => undefined);
      const hashMatches = bytes !== undefined && createHash("sha256").update(bytes).digest("hex") === proof.export?.sha256;
      const readable = hashMatches && await run("e2e", "oracle-connected-export", [...python, join(here, "oracle-content.py"), "live-export", pdf, CONNECTED_TEXT, CONNECTED_AGENT_TEXT]) === 0;
      const agentPdf = join(dirname(connectedProof), CONNECTED_AGENT_FILE);
      const agentBytes = await readFile(agentPdf).catch(() => undefined);
      const agentHashMatches = agentBytes !== undefined && createHash("sha256").update(agentBytes).digest("hex") === proof.agent?.saved?.sha256;
      const agentReadable = agentHashMatches && await run("e2e", "oracle-connected-agent-export", [...python, join(here, "oracle-content.py"), "live-export", agentPdf, CONNECTED_TEXT, CONNECTED_AGENT_TEXT]) === 0;
      verdicts.push(...connectedPdfVerdicts(proof, product, readable, agentReadable));
    }
    if (JSON.stringify(await productFingerprint(browserModules)) !== JSON.stringify(product)) throw new Error("Staged PDF browser artifacts changed during the acceptance run");
    if (official && !isDeepStrictEqual(product, await productFingerprint(join(official.instance, "modules", "📘️stdio-pdf")))) throw new Error("Official PDF instance changed during the acceptance run");
  }
} catch (caught) {
  error = String(caught);
  console.error(error);
} finally {
  for (const server of servers.values()) server.kill();
  await Promise.all([...servers].map(async ([state, server]) => {
    await server.exited;
    await rm(state, { recursive: true, force: true });
  }));
}

const coverage = assessCoverage(manifest.features, verdicts);
const failedVerdicts = verdicts.filter(verdict => !verdict.pass);
const complete = ["gates", "e2e"].every(stage => stages.includes(stage));
const inventoryOnly = stages.length === 1 && stages[0] === "inventory";
const pass = !cancelled && error === undefined && inventory.complete && (inventoryOnly || complete && stagedInventory?.complete === true && checks.every(check => check.exit === 0) && failedVerdicts.length === 0 && coverage.every(entry => entry.pass));
await writeFile(join(generated, "report.json"), `${JSON.stringify({ at: new Date().toISOString(), stages, complete, inventory, stagedInventory, product, componentReceipt, pass, error, cancelled, checks, verdicts, coverage }, null, 1)}\n`);
for (const entry of (stages.includes("e2e") ? coverage : []).filter(item => !item.pass)) console.log(`${entry.status.toUpperCase()} ${entry.id} ${entry.feature}: ${[entry.gap, ...entry.missing.map(pattern => `missing ${pattern}`), ...entry.failing].filter(Boolean).join("; ")}`);
if (!inventory.complete) console.log(`Inventory drift: ${JSON.stringify(inventory)}`);
if (stagedInventory && !stagedInventory.complete) console.log(`Staged inventory drift: ${JSON.stringify(stagedInventory)}`);
console.log(`${pass ? "PASS" : "FAIL"} ${inventoryOnly ? "inventory" : "acceptance"}: ${checks.filter(check => check.exit === 0).length}/${checks.length} checks, ${verdicts.length - failedVerdicts.length}/${verdicts.length} verdicts, ${coverage.filter(entry => entry.status === "passed").length} verified features${complete || inventoryOnly ? "" : ", incomplete stages"}`);
process.exitCode = pass ? 0 : 1;
