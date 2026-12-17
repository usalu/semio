import { acceptanceSuiteOutputV1 } from "./acceptance-layout.mjs";
import { pdfTicketOutputV1 } from "./connected-output.ts";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { withHeldBuildClientV1 } from "@semio-tech/repo-lib/build";
import { receiveScriptProcessInvocation, requireIssuedScriptInvocationV1 } from "@semio-tech/process/routing";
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
import { withRetainedSourceCutPreparationOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import { runPdfNativeCargoOwnerV1 } from "./native-cargo-owner.ts";
import { pdfNativeCargoRequestsV1 } from "./native-cargo-requests.ts";
import { isOwnedCommandFailureV1, ownedCommandExitCodeV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts";

/** ✅️ Runs the PDF 1.7 editor acceptance gates and browser sweeps with isolated fixtures, host data and reports.
 * Usage: repo --tool=semio exec --projects=os-hub -- repo <ticket>/acceptance.ts [gates] [e2e]
 * Run both stages by default. The inventory stage validates the manifest by itself.
 * @see ./🗺️feature-inventory.md */

await receiveScriptProcessInvocation(process.env, async invocation => {
  const { repositoryRoot: original, codeRoot: root } = readNativeCallerAuthorityV1(invocation.capabilities);
  const controlEndpoint = process.env.SEMIO_HELD_CONTROL_ENDPOINT, controlNonce = process.env.SEMIO_HELD_CONTROL_NONCE;
  delete process.env.SEMIO_HELD_CONTROL_ENDPOINT;
  delete process.env.SEMIO_HELD_CONTROL_NONCE;
  const here = import.meta.dir;
  const outputRoot = await pdfTicketOutputV1(invocation, here);
  const args = process.argv.slice(2);
  const stages = args.length > 0 ? args : ["gates", "e2e"];
  if (stages.some(stage => !["gates", "e2e", "inventory"].includes(stage))) throw new Error(`Unknown stages: ${stages.join(", ")}`);
  const generated = await mkdtemp(join(outputRoot, "a-"));
  const fixtures = join(generated, "f");
  const productsRoot = acceptanceProductsRootV1(original);
  const hostState = join(productsRoot, `pdf-${basename(generated)}`);
  let browserModules = join(productsRoot, "browser/prototype/modules/📘️stdio-pdf");
  const committed = join(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json");
  /** 🛡️ Every suite runs under a machine-wide capacity grant: the host warden SIGKILLs a headless-browser tree that holds no grant (the cause of every "Target page, context or browser has been closed"). */
  const suiteGrant = ["repo", "capacity", "run", "--class=interactive", "--memory=2048", "--"];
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
  type Check = { stage: string; name: string; command: string[]; exit: number; seconds: number; log?: string | null; stderrLog?: string | null; error?: string; output?: "managed-owner" };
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
  const signal = invocation.control.signal;
  const stop = () => { for (const child of [...children, ...servers.values()]) child.kill("SIGTERM"); };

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
    requireIssuedScriptInvocationV1(invocation);
    signal.throwIfAborted();
    const log = join(generated, `${name.replace(/[^\w.-]+/gu, "_")}.log`);
    const started = Date.now();
    console.log(`RUN  ${stage} ${name}`);
    const childEnv: NodeJS.ProcessEnv = stage === "e2e" ? acceptanceSuiteEnvironmentV1(process.env, { SEMIO_LANGUAGE: "en", ...env }) : { ...process.env, SEMIO_LANGUAGE: "en", ...env };
    const capacity = command[0] === "repo" && command[1] === "capacity" && command[2] === "run";
    const active = Bun.spawn(command, { cwd: capacity ? original : root, env: childEnv, stdout: Bun.file(log), stderr: Bun.file(`${log}.err`) });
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
    for (; !signal.aborted && Date.now() < deadline; await Bun.sleep(500)) {
      if (server.exitCode !== null) throw new Error(`PDF host exited with ${server.exitCode}`);
      const address = await readFile(ready, "utf8").catch(() => "");
      if (/^http:\/\/127\.0\.0\.1:\d+\/$/u.test(address) && await fetch(address, { signal: AbortSignal.timeout(5000) }).then(response => response.ok, () => false)) return address;
    }
    throw new Error(signal.aborted ? "Acceptance cancelled while starting the PDF host" : "The PDF editor host did not answer within 300 s");
  }


  let error: string | undefined;
  let product: Awaited<ReturnType<typeof productFingerprint>> | undefined;
  let stagedInventory: typeof inventory | undefined;
  let componentReceipt: unknown;
  let official: ReturnType<typeof officialHost>;
  let verifiedOfficial: { module: string; digest: string } | undefined;
  signal.addEventListener("abort", stop, { once: true });
  try {
    signal.throwIfAborted();
    official = stages.includes("gates") || stages.includes("e2e") ? officialHost(process.env) : undefined;
    if (official) {
      const proof = JSON.parse(await readFile(official.proof, "utf8"));
      const module = await verifyAcceptanceCut(productsRoot, official.cut.module, official.cut.sourceRoot, proof, official.instance, original, signal);
      const digest = proof.group?.sourceCutDigest;
      if (typeof digest !== "string" || !/^[a-f0-9]{64}$/u.test(digest)) throw new Error("Complete managed PDF product cut required");
      verifiedOfficial = { module, digest };
    }
    if (stages.includes("gates")) {
      await run("gates", "layout-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", join(here, "acceptance-layout.test.ts")]);
      await run("gates", "cut-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", join(here, "acceptance-cut.test.ts")]);
      await run("gates", "touch-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", join(here, "acceptance-touch.test.ts")]);
      await run("gates", "acceptance-matrix-contract", ["repo", "tools", "exec", "--light", "node", "--", "--test", join(here, "acceptance-coverage.test.mjs")]);
      await run("gates", "pdf-xref-oracle", [...python, join(here, "test-xref-oracle.py")]);
      const proofTests = ["worker-core-network.test.ts", "worker-cdp.test.ts", "proof-receipt.test.ts", "retirement-proof.test.ts", "acceptance-native.test.ts", "native-triroot.test.ts", "native-cargo-capture.test.ts", "connected-runtime-path.test.ts", "pdf-custody.test.ts", "native-pdf-custody.test.ts", "connected-pdf-fresh.test.ts", "connected-pdf-catalog.test.ts"];
      await run("gates", "browser-proof-contract", ["repo", "tools", "exec", "--light", "bun", "--", "test", ...proofTests.map(file => join(here, file))], { PDF_ACCEPTANCE_TEST_OUTPUT: generated });
      if (!controlEndpoint || !controlNonce) throw new Error("Issued held build control required for PDF gates");
      await withHeldBuildClientV1({ endpoint: controlEndpoint, nonce: controlNonce }, signal, async request => {
        for (const target of ["check", "build", "test"]) {
          const name = `repo-stdio-pdf-${target}`, command = ["--tool=semio", "--workers=off", "run", `@semio-tech/stdio-pdf:${target}`, "--language=en", "--parallel=1"], started = Date.now();
          console.log(`RUN  gates ${name}`);
          try { await request(command); checks.push({ stage: "gates", name, command: ["repo", ...command], exit: 0, seconds: Math.round((Date.now() - started) / 1000), output: "managed-owner" }); console.log(`PASS gates ${name}`); }
          catch (error) { checks.push({ stage: "gates", name, command: ["repo", ...command], exit: 1, seconds: Math.round((Date.now() - started) / 1000), output: "managed-owner" }); throw error; }
        }
      });
      await run("gates", "typecheck-harness", ["repo", "capacity", "run", "--class=interactive", "--memory=3584", "--", process.execPath, "--cwd", root, join(here, "typecheck-pdf-harness.ts"), ...["acceptance.ts", "journey-kit.ts", ...suites.map(suite => suite.source), "serve-pdf-native.ts", "probe-connected-pdf-peers.ts", "probe-pdf-live-export.ts", "run-connected-pdf-native.ts", "connected-pdf-owner.ts"].map(file => join(here, file))]);
      const nativeGate = "cargo-pdf-native";
      const contractGate = "cargo-stdio-contract-editing-details";
      const anchorPdfs = join(generated, "anchor-pdfs");
      if (!official || !verifiedOfficial) throw new Error("Verified official PDF product cut required for native gates");
      const officialSourceRoot = official.cut.sourceRoot, officialDigest = verifiedOfficial.digest;
      const nativeLogs = { pdf: "", contract: "" };
      const readLog = async (path: string): Promise<string | undefined> => {
        try { return await readFile(path, "utf8"); }
        catch (caught) { if ((caught as NodeJS.ErrnoException).code === "ENOENT") return undefined; throw caught; }
      };
      const authority = readNativeCallerAuthorityV1(invocation.capabilities);
      if (!("arguments" in authority.original)) throw new Error("Issued original build arguments required for native gates");
      await withRetainedSourceCutPreparationOverlayV1(original, invocation, authority.original.arguments, officialDigest, async (cut, overlay, control) => {
        for (const [gate, name] of [[0, nativeGate], [1, contractGate]] as const) {
          const started = Date.now(), command = ["repo", ...pdfNativeCargoRequestsV1[gate]], log = join(generated, `${name}.log`);
          console.log(`RUN  gates ${name}`);
          let exit = 0, failure: string | undefined;
          try { await runPdfNativeCargoOwnerV1(invocation, cut, overlay, control, officialDigest, officialSourceRoot, gate, generated); }
          catch (caught) { exit = isOwnedCommandFailureV1(caught) ? ownedCommandExitCodeV1(caught.outcome) : 1; failure = String(caught); console.error(caught); }
          const stdout = await readLog(log), stderrLog = `${log}.err`, stderr = await readLog(stderrLog);
          if (exit === 0 && (stdout === undefined || stderr === undefined)) { exit = 1; failure = "Native Cargo output files are missing"; }
          nativeLogs[gate === 0 ? "pdf" : "contract"] = exit === 0 ? stdout ?? "" : "";
          checks.push({ stage: "gates", name, command, exit, seconds: Math.round((Date.now() - started) / 1000), log: stdout === undefined ? null : log, stderrLog: stderr === undefined ? null : stderrLog, ...(failure === undefined ? {} : { error: failure }) });
          console.log(`${exit === 0 ? "PASS" : "FAIL"} gates ${name} (exit ${exit})`);
        }
      });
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
        if (official) browserModules = verifiedOfficial!.module;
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
        if (official) await waitForOfficialHost(address, signal);
        for (let suite = pending.shift(); suite; suite = pending.shift()) {
          const { id, source, steps, device } = suite;
          const folder = join(generated, id);
          await run("e2e", `suite-${id}`, [...suiteGrant, process.execPath, "--cwd", root, join(here, source), ...steps], {
            ...(device ? { PDF_JOURNEY_DEVICE: device } : {}),
            PDF_PANE_URL: address, PDF_JOURNEY_OUT: acceptanceSuiteOutputV1(outputRoot, basename(generated), id), PDF_JOURNEY_FIXTURES: fixtures, REBUILT: "1",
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
    signal.removeEventListener("abort", stop);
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
  const pass = !signal.aborted && error === undefined && inventory.complete && (inventoryOnly || complete && stagedInventory?.complete === true && checks.every(check => check.exit === 0) && failedVerdicts.length === 0 && coverage.every(entry => entry.pass));
  await writeFile(join(generated, "report.json"), `${JSON.stringify({ at: new Date().toISOString(), stages, complete, inventory, stagedInventory, product, componentReceipt, pass, error, cancelled: signal.aborted, checks, verdicts, coverage }, null, 1)}\n`);
  for (const entry of (stages.includes("e2e") ? coverage : []).filter(item => !item.pass)) console.log(`${entry.status.toUpperCase()} ${entry.id} ${entry.feature}: ${[entry.gap, ...entry.missing.map(pattern => `missing ${pattern}`), ...entry.failing].filter(Boolean).join("; ")}`);
  if (!inventory.complete) console.log(`Inventory drift: ${JSON.stringify(inventory)}`);
  if (stagedInventory && !stagedInventory.complete) console.log(`Staged inventory drift: ${JSON.stringify(stagedInventory)}`);
  console.log(`${pass ? "PASS" : "FAIL"} ${inventoryOnly ? "inventory" : "acceptance"}: ${checks.filter(check => check.exit === 0).length}/${checks.length} checks, ${verdicts.length - failedVerdicts.length}/${verdicts.length} verdicts, ${coverage.filter(entry => entry.status === "passed").length} verified features${complete || inventoryOnly ? "" : ", incomplete stages"}`);
  process.exitCode = pass ? 0 : 1;
});
