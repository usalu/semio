import { createHash, randomUUID } from "node:crypto";
import { readFile, readdir, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout as delay } from "node:timers/promises";

const workspace = await realpath(process.cwd());
const at = (path: string) => pathToFileURL(join(workspace, path)).href;
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const repoRoot = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const library = repoRoot + "/📚️library";
const launcher = repoRoot + "/🚀️launcher/📦️packages/🐹️go";
const host = processRoot + "/🏗️build/🌡️host-capacity";
const paths = {
  go: library + "/🧪️testing/🐹️go-plan/🟦️.ts",
  launcherScript: launcher + "/📜️script.ts",
  bootstrap: library + "/🏗️build/📥️caller/📤️child/🟦️.ts",
  toolchain: library + "/⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts",
  routing: processRoot + "/🧭️routing/📥️invocation/🏃️process/🟦️.ts",
  publicRouting: processRoot + "/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",
  storage: repoRoot + "/🧪️test/💾️storage/🟦️.ts",
  compiler: processRoot + "/🏗️build/🎟️capacity/🎫️lease/🟦️.ts",
  sampling: host + "/📡️sampling/🟦️.ts",
  gate: host + "/🎫️gate/🟦️.ts",
  policyPort: library + "/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts",
  policy: library + "/🏗️build/🔣️policy.json",
};
const budgetMs = 360_000;
const sampleMs = 200;
const mode = process.argv[2];
const reservationMb = mode === "--pair-compact" ? 1024 : 3584;
const expected = process.argv[3];
if (process.argv.length !== (mode === "--identify" ? 3 : 4) ||
    (mode !== "--identify" && mode !== "--cold" && mode !== "--pair" && mode !== "--pair-compact") ||
    (mode !== "--identify" && !/^[a-f0-9]{64}$/u.test(expected ?? ""))) {
  throw new Error("Use --identify, or --cold/--pair/--pair-compact with the approved identity digest");
}

const { canonicalGoPlan, runCanonicalGoTests } = await import(at(paths.go));
const moduleRoot = join(workspace, launcher);
const binaryArgs = ["-p", "1", "-parallel", "1", "-count=1", "-v", "-run", "^Test"];

function sourceName(path: string): string {
  const name = relative(workspace, path);
  if (!name || name === ".." || name.startsWith(".." + sep) || isAbsolute(name)) {
    throw new Error("Go qualification source escaped the approved checkout");
  }
  return name.split(sep).join("/");
}

async function sourceIdentity() {
  const plan = canonicalGoPlan(moduleRoot);
  if (plan.packages.length !== 1 || plan.packages[0] !== ".") throw new Error("Expected the single launcher Go package");
  const overlay = Object.entries(plan.replacements)
    .map(([virtual, source]) => [sourceName(virtual), sourceName(source)] as const)
    .sort(([a], [b]) => a < b ? -1 : a === b ? 0 : 1);
  const ownTests = repoRoot + "/🚀️launcher/🧪️tests";
  const fixtures = (await readdir(join(workspace, ownTests), { recursive: true, withFileTypes: true }))
    .filter(entry => entry.isFile() && /\.(?:json|feature|txt|golden|go)$/u.test(entry.name))
    .map(entry => sourceName(join(entry.parentPath, entry.name)));
  const names = new Set([
    ...Object.values(paths), ...overlay.map(([, source]) => source), ...fixtures,
    sourceName(fileURLToPath(import.meta.url)), launcher + "/📋️project.json", launcher + "/go.mod",
    "go.work", "go.work.sum",
    processRoot + "/🏗️build/📜️run-record/🧬️schema/🔣️.json",
    processRoot + "/🏗️build/📜️run-record/🧪️tests/🧫️fixtures/windows-storage.json",
  ]);
  const files: [string, string][] = [];
  for (const name of [...names].sort()) {
    const path = join(workspace, name);
    if (sourceName(await realpath(path)) !== name) throw new Error("Source path aliases another source: " + name);
    files.push([name, createHash("sha256").update(await readFile(path)).digest("hex")]);
  }
  const input = { version: 1, packages: plan.packages, overlay, files, binaryArgs };
  return { ...input, sha256: createHash("sha256").update(JSON.stringify(input)).digest("hex") };
}

async function runBenchmark() {
  const [{ createBuildBootstrapCapabilitiesV1 }, { createScriptProcessEnvelope, withScriptProcessEnvelope },
    { scriptCompilerAdmissionControlV1 }, { withRepositoryTestArtifactsV1, repositoryTestArtifactRootV1 },
    sampling, { readLiveHostGrantV1 }, { BUILD_HOST_CAPACITY_POLICY_V1 }] = await Promise.all([
    import(at(paths.bootstrap)), import(at(paths.publicRouting)), import(at(paths.compiler)), import(at(paths.storage)),
    import(at(paths.sampling)), import(at(paths.gate)), import(at(paths.policyPort)),
  ]);
  const grantId = process.env.SEMIO_HOST_CAPACITY_GRANT;
  if (!grantId) throw new Error("A real Repo capacity run grant is required");
  const liveGrant = () => {
    const grant = readLiveHostGrantV1(process.env, grantId, BUILD_HOST_CAPACITY_POLICY_V1);
    if (!grant || grant.operation !== "command" || grant.retainReservation !== true || grant.quiet || grant.lentSinceMs !== undefined ||
        grant.jobs !== 1 || grant.cpu !== 1 || grant.reservedMegabytes < reservationMb) {
      throw new Error("The live one-job retained capacity reservation does not cover this probe");
    }
    return grant;
  };
  const funding = liveGrant();
  const platform = process.platform;
  let rows: readonly { pid: number; parent: number }[];
  if (platform === "darwin") {
    rows = sampling.parseProcessTableV1(await sampling.runHostCommandV1("ps", ["-axo", "pid=,ppid=,rss="]));
  } else if (platform === "linux") {
    rows = await sampling.readLinuxProcessTableV1(sampling.readHostTextV1, () => readdir("/proc"));
  } else if (platform === "win32") {
    const { systemWindowsMemoryPortV1 } = await import(at(host + "/🪟️native-memory/🟦️.ts"));
    const table = systemWindowsMemoryPortV1().processes();
    if (!table.known) throw new Error("Windows process ancestry is unavailable");
    rows = table.rows;
  } else {
    throw new Error("This host has no supported process tree sampler");
  }
  if (!sampling.treePidsV1(rows, funding.pid).includes(process.pid)) {
    throw new Error("The test process is outside its grant holder's live process tree");
  }

  const verify = async () => {
    const identity = await sourceIdentity();
    if (identity.sha256 !== expected) throw new Error("Go qualification source identity changed");
  };
  await verify();
  const env = {
    ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio", GOMAXPROCS: "1",
    GOENV: "off", GOFLAGS: "", GOCACHE: undefined, GOCACHEPROG: undefined, GOMODCACHE: undefined,
    GOOS: undefined, GOARCH: undefined, GOEXPERIMENT: undefined, CGO_ENABLED: undefined,
    GOWORK: join(workspace, "go.work"), GOPROXY: "off", GOSUMDB: "off", CARGO_NET_OFFLINE: "true",
    SEMIO_TEST_XML_OUTPUT_FILE: undefined, SEMIO_GO_OVERLAY_OWNER: undefined,
  };
  const controller = new AbortController();
  const stop = () => controller.abort(new Error("Go peak qualification interrupted"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const previousScope = process.env.SEMIO_TEST_OUTPUT_SCOPE;
  process.env.SEMIO_TEST_OUTPUT_SCOPE = "go-execution-peak-" + randomUUID();
  const measure = async (label: string, run: () => Promise<void>) => {
    const start = performance.now();
    const warnings: string[] = [];
    let peakMb = 0, samples = 0, misses = 0, last = start, largestGapMs = 0, stopped = false;
    const runHost = (command: string, args: readonly string[]) =>
      sampling.runHostCommandV1(command, args, controller.signal);
    const observe = async () => {
      const now = performance.now();
      largestGapMs = Math.max(largestGapMs, now - last);
      last = now;
      const reading = await sampling.observeTreeMegabytesV1(
        funding.pid, runHost, platform, undefined, (warning: string) => warnings.push(warning));
      if (reading === null) { misses++; return; }
      samples++;
      peakMb = Math.max(peakMb, reading);
    };
    await observe();
    if (!samples) throw new Error("No baseline sample from the admitted holder tree");
    let sampleError: unknown;
    const monitor = (async () => {
      while (!stopped) {
        await delay(sampleMs);
        if (!stopped) await observe();
      }
    })().catch(error => { sampleError = error; controller.abort(error); });
    try {
      await run();
    } finally {
      stopped = true;
      await monitor;
    }
    if (sampleError) throw sampleError;
    if (samples < 2) throw new Error("Execution ended without an in-flight sample");
    if (liveGrant().pid !== funding.pid) throw new Error("The capacity holder changed");
    return { label, elapsedMs: Math.round(performance.now() - start), peakMb, samples, misses,
      largestGapMs: Math.round(largestGapMs), warnings };
  };
  try {
    const capabilities = await createBuildBootstrapCapabilitiesV1(
      workspace, ["repo", "run", "@semio-tech/repo-launcher-go:test"], env);
    const policy = { version: 1, owner: "qualification:go-execution-peak", maximumElapsedMilliseconds: budgetMs };
    const envelope = createScriptProcessEnvelope(policy, capabilities, Date.now());
    const results = await withScriptProcessEnvelope(envelope, invocation => {
      const control = scriptCompilerAdmissionControlV1(invocation, "go:qualification-storage", 0);
      return withRepositoryTestArtifactsV1(workspace, invocation, control, async () => {
        const cache = join(repositoryTestArtifactRootV1(workspace), "cache", "go");
        const entries = () => readdir(cache).catch((error: NodeJS.ErrnoException) => {
          if (error.code === "ENOENT") return [];
          throw error;
        });
        if ((await entries()).length) throw new Error("Cold Go cache must start empty");
        const test = () => runCanonicalGoTests(moduleRoot, [...binaryArgs], invocation,
          { env, packages: ["."], budgetMs, signal: controller.signal });
        const cold = await measure("cold", test);
        if (!(await entries()).length) throw new Error("Go did not populate the issued cache");
        await verify();
        if (mode === "--cold") return [cold];
        const warm = await measure("warm", test);
        await verify();
        return [cold, warm];
      });
    });
    await verify();
    process.stdout.write(JSON.stringify({
      version: 1, mode, sourceSha256: expected, platform, arch: process.arch,
      metric: "Repo platform process-tree footprint; platform sampler may use resident fallback",
      requestedIntervalMs: sampleMs, fundingMb: funding.reservedMegabytes, jobs: 1, results,
    }) + "\n");
  } finally {
    process.removeListener("SIGINT", stop);
    process.removeListener("SIGTERM", stop);
    if (previousScope === undefined) delete process.env.SEMIO_TEST_OUTPUT_SCOPE;
    else process.env.SEMIO_TEST_OUTPUT_SCOPE = previousScope;
  }
}

if (mode === "--identify") {
  const { sha256, files, overlay } = await sourceIdentity();
  process.stdout.write(JSON.stringify({ sha256, sourceFiles: files.length, overlayEntries: overlay.length }) + "\n");
} else {
  await runBenchmark();
}
