import{detachTestMountV1}from"../../../../../../../🔨️modules/🏃️process/💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
/**
 * 🧊️ Adapter of the dashboard execution case: the bootstrap library installs the native dashboard as immutable bytes, decides
 * from a source digest and a compiled freshness basis whether the installation is current, and starts it with the original
 * process envelope. The subject handlers drive that library on frozen fixture trees below the work directory and a private
 * copy of the repository; the oracle handlers state the same projections with Ajv and the installation schemas, an in-memory
 * SQL database, the standard SHA-256 and a second TOML parser.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org/
 * @see https://bun.sh/docs/api/sqlite
 * @see https://github.com/iarna/iarna-toml
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect as bunExpect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { parse as parseToml } from "@iarna/toml";
import { EventEmitter } from "node:events";
import { createHash } from "node:crypto";
import { appendFileSync, chmodSync, constants, copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import ts from "typescript";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { captureOwnedCommandV1 } from "@semio-tech/process/owned-execution";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { stageArtifacts } from "@semio-tech/process/artifact-publication";
import { publishedCargoArtifactDirectoryV1 } from "@semio-tech/process/artifacts/native-build/published";
import { withRepositoryCompilerStoreV1, withRepositoryToolingStoreV1 } from "@semio-tech/repo-lib/storage";
import { buildGraphPathV1 } from "@semio-tech/repo-lib/build";
import { captureDashboardSources, changedDashboardSourceV1, currentDashboardArtifactV1, dashboardBuildDescendantsV1, dashboardInstalled, dashboardInvocation, dashboardPackageRoot, digestDashboardSources, installDashboard, installDashboardArtifactV1, installedDashboard, launchDashboard, mayRunStale, movedDashboardSourceV1, staleDashboard, type DashboardExecutionOptions } from "../../../📦️packages/🟦️typescript/💾️storage/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts";
import installationSchema from "../../../📦️packages/🟦️typescript/💾️storage/🚀️bootstrap/🎛️dashboard/📦️installation/🧬️schema/🔣️json/🟦️.ts";
import launchSchema from "../../../📦️packages/🟦️typescript/💾️storage/🚀️bootstrap/🎛️dashboard/📦️installation/🧬️schema/🚀️launch/🔣️json/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../📦️packages/🟦️typescript/🏗️build/📥️caller/📤️child/🟦️.ts";
import { createNativeBuildCallerCapabilitiesV1, type NativeBuildCallerCapabilitiesV1 } from "../../../📦️packages/🟦️typescript/🏗️build/📥️caller/🟦️.ts";
import { declaredCapabilitiesV1 } from "../../../📦️packages/🟦️typescript/🏗️build/📥️caller/🛰️service/🟦️.ts";
import { buildOperationArgumentsV1 } from "../../../📦️packages/🟦️typescript/🏗️build/⚙️operations/🔤️options/🟦️.ts";
import callerSchema from "../../../📦️packages/🟦️typescript/🏗️build/🧬️schema/📥️caller.json/🟦️.ts";
import orchestrationSchema from "../../../📦️packages/🟦️typescript/🏗️build/📥️caller/📤️orchestration/🧬️schema/🔣️json/🟦️.ts";
import executionSchema from "../../../📦️packages/🟦️typescript/🏗️build/🏃️execution/🧬️schema/🔣️json/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { privateRepositoryWorkspaceV1 } from "../../../🧪️testing/🧫️private-repository/🟦️.ts";
import { buildDashboardArtifactV1, dashboardExecutable } from "../../../../🎛️dashboard/🛤️task-routes/🟦️.ts";
import project from "../../../../🎛️dashboard/📦️packages/🦀️rust/📋️project.json" with { type: "json" };
import coldSchema from "../../../../🎛️dashboard/🧬️schema/🧊️execution/❄️cold-start/🔣️.json" with { type: "json" };

/** ⚖️ Bun's `expect` whose mismatches carry the name `AssertionError`, so the host reports them as failed rather than errored. */
function expect(value: unknown, message?: string): any {
  const raise = (error: unknown): never => { throw Object.assign(error instanceof Error ? error : new Error(String(error)), { name: "AssertionError" }); };
  const guard = (target: any): any => new Proxy(target, { get: (owner, key) => { const member = owner[key]; return typeof member === "function" ? (...args: unknown[]) => { try { const result = member.apply(owner, args); return result instanceof Promise ? result.catch(raise) : result; } catch (error) { return raise(error); } } : member !== null && typeof member === "object" ? guard(member) : member; } });
  return guard(bunExpect(value, message));
}

const VECTORS = "shared://🧊️dashboard-execution/🔣️.json";
const COMPILED = "shared://🧊️dashboard-execution/🧾️compiled.json";
const WORKSPACES = "shared://🧊️dashboard-execution/🧱️workspaces.json";
const COLD = "shared://🧊️dashboard-execution/❄️cold-start.json";
const LIBRARY_SOURCE = new URL("../../🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts", import.meta.url);
const CALLER_SOURCE = new URL("../../../🏗️build/📥️caller/🟦️.ts", import.meta.url);
const STATE = ".🧬semio/🦑️repo/⚡️cache/🎛️dashboard";
const NAME = process.platform === "win32" ? "semio.exe" : "semio";
const BUDGET = 21600000;

type Json = Record<string, any>;

let privateRepository: ReturnType<typeof privateRepositoryWorkspaceV1> | undefined;
let sequence = 0;

/** 🧫️ A committed vector file. */
const read = (ctx: AdapterContext, uri: string): Json => JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri)));

/** 🔐️ The standard SHA-256 of bytes. */
const sha = (data: string | Uint8Array): string => createHash("sha256").update(data).digest("hex");

/** 🎚️ The build mode the case runs in. */
const selectedMode = (): "prototype" | "release" => (process.env.SEMIO_BUILD_MODE === "release" ? "release" : "prototype");

/** 🔒️ The private copy of the repository every store of the case lives in. */
const repository = () => (privateRepository ??= privateRepositoryWorkspaceV1());

/** 🗂️ A fresh directory below the work directory. */
function fixtureRoot(ctx: AdapterContext): string {
  const root = join(ctx.workDir, "d" + (sequence++).toString(36));
  rmSync(root, { recursive: true, force: true });
  mkdirSync(root, { recursive: true });
  return root;
}

/** 🧹️ Detaches the cache volumes a fixture root mounted, then removes it. */
async function cleanupFixtureRoot(ctx: AdapterContext, root: string): Promise<void> {
  const control = scriptCompilerAdmissionControlV1(ctx.invocation, "dashboard:fixture-cleanup", 120000);
  if (process.platform === "darwin") for (const partition of ["r", "t", "l"]) {
    const mounted = join(root, ".cache/b", partition, "m");
    if (existsSync(mounted) && statSync(mounted).dev !== statSync(dirname(mounted)).dev) detachTestMountV1(mounted, false);
  }
  rmSync(root, { recursive: true, force: true });
}

/** 🌳️ The frozen crate closure of the staleness vectors. */
function stalenessTree(ctx: AdapterContext, vectors: Json): { root: string; packageRoot: string } {
  const root = fixtureRoot(ctx);
  for (const [path, content] of Object.entries<string>(vectors.staleness.files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  return { root, packageRoot: join(root, vectors.staleness.package) };
}

/** 📤️ Publishes executables into the private repository's compiler store and runs `body` with the options of the original. */
async function withPublishedFixture<T>(ctx: AdapterContext, root: string, packageRoot: string, body: (publish: (bytes: string | Uint8Array) => Promise<void>, options: DashboardExecutionOptions) => Promise<T>): Promise<T> {
  const selected = selectedMode();
  const workspace = (await repository()).root;
  const control = scriptCompilerAdmissionControlV1(ctx.invocation, "dashboard:fixture", 120000);
  const manifest = join(packageRoot, "Cargo.toml");
  const options: DashboardExecutionOptions = { workspace: process.cwd(), mode: selected, network: { offline: true }, control, invocation: ctx.invocation };
  return withRepositoryCompilerStoreV1(workspace, selected, control, process.env, async (store, held) => {
    const source = join(store.captureDirectory, "dashboard-fixture-" + basename(root));
    const published = publishedCargoArtifactDirectoryV1(store.root, manifest, selected);
    const publish = async (bytes: string | Uint8Array): Promise<void> => {
      writeFileSync(source, bytes);
      chmodSync(source, 0o755);
      const sourcesRecord = source + ".sources.json";
      writeFileSync(sourcesRecord, JSON.stringify({ schema: "semio.cargo.binary-sources/v1", builtAtMs: Date.now(), sources: [manifest] }));
      await stageArtifacts(published, relative(process.cwd(), manifest).replaceAll("\\", "/"), new Map([[NAME, source], [installationSchema.definitions.CompiledSourceProtocol.const.record, sourcesRecord]]), { control: held, leaseDirectory: join(workspace, ".cache/b/l/m/data") });
    };
    try {
      return await withRepositoryToolingStoreV1(workspace, ctx.invocation, held, () => body(publish, { ...options, control: held }));
    } finally {
      rmSync(source, { force: true });
      rmSync(published, { recursive: true, force: true });
    }
  });
}

/** 📦️ A package root with the smallest Cargo manifest. */
function minimalPackage(root: string): string {
  const packageRoot = join(root, "p");
  mkdirSync(packageRoot);
  writeFileSync(join(packageRoot, "Cargo.toml"), '[package]\nname="dashboard-fixture"\nversion="0.0.0"\n');
  return packageRoot;
}

/** ✂️ A function declaration of a TypeScript source, transpiled so it can run with injected ports. */
function extract(file: URL, names: string[]): string {
  const tree = ts.createSourceFile(file.pathname, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const found = tree.statements.filter((node): node is ts.FunctionDeclaration => ts.isFunctionDeclaration(node) && names.includes(node.name?.text ?? ""));
  expect(found).toHaveLength(names.length);
  const compiled = ts.transpileModule(found.map((node) => node.getText(tree).replace(/^export\s+/u, "")).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022 }, reportDiagnostics: true });
  expect(compiled.diagnostics).toEqual([]);
  return compiled.outputText;
}

/** 🧪️ Runs a transpiled function with the ports it is given. */
const withPorts = (body: string, name: string, ports: Json): any => new Function(...Object.keys(ports), body + `;return ${name};`)(...Object.values(ports));

/** 🧭️ The native controls' launch rows, run through the owner's rebuild, check and spawn with injected ports. */
async function launchRows(vectors: Json): Promise<Json[]> {
  const oracle = new Ajv({ strict: true }).compile(launchSchema);
  expect(oracle(vectors.launch), JSON.stringify(oracle.errors)).toBe(true);
  expect(oracle([{ ...vectors.launch[0], installed: "yes" }])).toBe(false);
  const body = extract(LIBRARY_SOURCE, ["mayRunStale", "rebuildDashboard", "launchDashboard"]);
  const rows: Json[] = [];
  for (const row of vectors.launch) {
    const original = new AbortController();
    const control = Object.freeze({ signal: original.signal });
    const preparation = Object.freeze({ signal: AbortSignal.any([original.signal]) });
    const invocation = Object.freeze({ fixture: "received" });
    const policy = Object.freeze({ fixture: "policy" });
    const options = Object.freeze({ mode: row.mode, control, invocation, workspace: process.cwd() });
    const events: string[] = [];
    const failure = new Error(row.name);
    const packageRoot = resolve(import.meta.dir, "../../../../🎛️dashboard/📦️packages/🦀️rust");
    let leased = false, checks = 0, rebuilds = 0, launches = 0, timers = 0, retired = 0;
    const ports = {
      process: { execPath: process.execPath, env: { SEMIO_BUILD_MODE: "ambient-other-mode" } }, join, dashboardPackageRoot: packageRoot, AbortController, AbortSignal, setTimeout, clearTimeout, console: { log: () => {} },
      readBuildMode: (mode: string) => { expect(mode).toBe(row.mode); return mode; },
      compilerAdmissionBudgetV1: (value: unknown) => { expect([control, preparation]).toContain(value); return value === preparation ? row.preparationBudget : row.originalBudget; },
      startOwnedCommandTimeoutV1: (budget: number, expire: () => void) => { expect(budget).toBe(row.originalBudget); expect(typeof expire).toBe("function"); timers++; return () => { retired++; }; },
      buildPreparationBudgetMs: () => BUDGET,
      progressDeadlinePolicyV1: (kind: string, units: number, env: unknown, limits: unknown) => { expect([kind, units, env, limits]).toEqual(["native-child", 0, { SEMIO_BUILD_MODE: "ambient-other-mode" }, { maximumMilliseconds: BUDGET }]); return policy; },
      withRenewableIssuedResourceControlV1: async (value: unknown, received: unknown, units: number, run: (phase: unknown) => Promise<void>) => { expect(value).toBe(control); expect(received).toBe(policy); expect(units).toBe(0); events.push("phase"); try { await run(preparation); } finally { events.push("phase-settled"); } },
      scriptResourceProcessEnvironmentV1: (value: unknown, env: object) => { expect(value).toBe(preparation); return { ...env, preparation }; },
      dashboardInstalled: (root: string, mode: string) => { expect(root).toBe(process.cwd()); expect(mode).toBe(row.mode); events.push("exists"); return row.installed; },
      staleDashboard: async (root: string, mode: string) => { expect(root).toBe(process.cwd()); expect(mode).toBe(row.mode); checks++; events.push("stale"); await Promise.resolve(); return row.stale ?? undefined; },
      scriptInvocationEnvironment: (value: unknown, env: object) => { expect(value).toBe(invocation); return { ...env, received: invocation }; },
      compileDashboardControlPlaneV1: async (root: string, received: { control: unknown; mode: string; workspace: string }) => {
        expect(root).toBe(packageRoot); expect(received.control).toBe(preparation); expect(received.mode).toBe(row.mode); expect(received.workspace).toBe(process.cwd());
        rebuilds++; events.push("rebuild"); await Promise.resolve();
        if (row.outcome === "rebuild-cancelled") original.abort(failure);
        if (row.outcome.startsWith("rebuild-")) throw failure;
      },
      installDashboard: async (root: string, installed: string, received: { control: unknown }) => { expect([root, installed, received.control]).toEqual([packageRoot, process.cwd(), preparation]); events.push("install"); return "installed-dashboard"; },
      withInstalledDashboardV1: async (root: string, context: unknown, run: (path: string) => Promise<number>) => {
        expect(root).toBe(process.cwd()); expect(context).toBe(options); expect(events.includes("phase")).toBe(events.includes("phase-settled")); expect(row.installed || rebuilds === 1).toBe(true);
        leased = true; events.push("reader"); try { return await run("selected-immutable-dashboard"); } finally { leased = false; events.push("released"); }
      },
      spawn: (path: string, args: readonly string[], child: { cwd: string; signal: AbortSignal; env: Record<string, unknown> }) => {
        expect(path).toBe("selected-immutable-dashboard"); expect(args).toEqual(row.args); expect(child.cwd).toBe(process.cwd()); expect(leased).toBe(true);
        expect(child.env.received).toBe(invocation); expect(child.env.preparation).toBeUndefined(); expect(child.env.SEMIO_BUILD_MODE).toBe(row.mode); expect(child.signal.aborted).toBe(false);
        launches++; events.push("spawn");
        const emitter = new EventEmitter();
        queueMicrotask(() => { expect(leased).toBe(true); if (row.outcome === "launch-cancelled") { original.abort(failure); expect(child.signal.aborted).toBe(true); emitter.emit("error", child.signal.reason); } else emitter.emit("close", row.exitCode, null); });
        return emitter;
      },
    };
    const launch = withPorts(body, "launchDashboard", ports);
    const pending = launch(process.cwd(), row.args, options);
    if (row.outcome === "complete") expect(await pending, row.name).toBe(row.exitCode); else await expect(pending).rejects.toBe(failure);
    expect(events.filter((event) => event === "reader")).toHaveLength(launches);
    expect(events.filter((event) => event === "released")).toHaveLength(launches);
    if (rebuilds && launches) expect(events.indexOf("rebuild")).toBeLessThan(events.indexOf("reader"));
    expect(leased).toBe(false);
    expect([timers, retired]).toEqual([launches, launches]);
    rows.push({ name: row.name, checks, rebuilds, launches });
  }
  return rows;
}

/** 🧾️ The recorded tree of the compiled-basis vectors: sources, a built artifact and an installation of the same bytes. */
async function recordedTree(ctx: AdapterContext, vectors: Json, label: string) {
  const root = join(fixtureRoot(ctx), label);
  mkdirSync(root, { recursive: true });
  const selected = selectedMode();
  const state = join(root, STATE, selected);
  const protocol = installationSchema.definitions.ArtifactProtocol.const;
  const bytes = "fixture executable";
  const digest = sha(bytes);
  for (const [path, content] of Object.entries<string>(vectors.files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  Bun.sleepSync(5);
  const builtAtMs = Date.now();
  Bun.sleepSync(5);
  const sources = await captureDashboardSources(join(root, vectors.package), root);
  const artifactPath = `${STATE}/${selected}/${protocol.directory}/${NAME}`;
  const installedPath = `.cache/b/t/m/dashboard-cli/${selected}/${digest}/${NAME}`;
  for (const path of [artifactPath, installedPath]) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), bytes);
    chmodSync(join(root, path), 0o755);
  }
  const compiled = { builtAtMs, sources: vectors.compiled, digests: (vectors.compiled as string[]).map((path) => sha(readFileSync(join(root, path)))) };
  const artifact = { version: 5, platform: process.platform, mode: selected, path: artifactPath, sources, compiled, digest, bytes: Buffer.byteLength(bytes), permissions: statSync(join(root, artifactPath)).mode & 0o777 };
  mkdirSync(join(state, protocol.directory), { recursive: true });
  writeFileSync(join(state, protocol.directory, protocol.record), JSON.stringify(artifact));
  writeFileSync(join(state, "installed.json"), JSON.stringify({ ...artifact, path: installedPath }));
  return { root, selected, sources, artifact, protocol, packageRoot: join(root, vectors.package), artifactExecutable: join(root, artifactPath), installedExecutable: join(root, installedPath) };
}

/** ✏️ Applies one authored mutation to a fixture tree. */
function mutate(root: string, kind: string, path: string | null): void {
  if (kind === "none" || path === null) return;
  const file = join(root, path);
  if (kind === "write") appendFileSync(file, " ");
  else if (kind === "read") readFileSync(file);
  else if (kind === "remove") rmSync(file);
  else if (kind === "rewrite-same") { const swap = file + ".swap"; writeFileSync(swap, readFileSync(file)); renameSync(swap, file); }
  else if (kind === "replace-keep-times") { const before = statSync(file), swap = file + ".swap"; writeFileSync(swap, readFileSync(file, "utf8").replace("{}", "[]")); utimesSync(swap, before.atime, before.mtime); renameSync(swap, file); }
  else throw Error("Authored mutation kind required: " + kind);
}

/** 🎛️ The execution options of one fixture root under the original invocation. */
const optionsOf = (ctx: AdapterContext, root: string): DashboardExecutionOptions => ({ workspace: root, mode: selectedMode(), network: { offline: true }, control: scriptCompilerAdmissionControlV1(ctx.invocation, "dashboard:fixture", 120000), invocation: ctx.invocation });

/** 🧮️ A SQL decision, run on an in-memory database that is closed afterwards. */
function sql<T>(run: (database: Database) => T): T {
  const database = new Database(":memory:");
  try { return run(database); } finally { database.close(); }
}

/** 🔤️ A number written as the vectors write counts: `N files`. */
const count = (reason: string | undefined, pattern: RegExp): string | null => (reason === undefined ? null : pattern.test(reason) ? "changed" : reason);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "native-launch-arguments-match-the-shared-vectors": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const manifest = project as Json;
        const script = readFileSync(new URL("../../../../🎛️dashboard/🛤️task-routes/🟦️.ts", import.meta.url), "utf8");
        const order = [script.indexOf("const sources = await captureDashboardSources"), script.indexOf("await runDeclaredRustBuildV1(workspace"), script.indexOf("return await installDashboard(packageRoot")];
        return {
          projection: {
            invocations: vectors.cases.map((row: Json) => ({ args: row.args, invocation: dashboardInvocation(row.args) ?? null })),
            staleCapable: vectors.mayRunStale.map((row: Json) => ({ args: row.args, mayRunStale: mayRunStale(row.args) })),
            schedule: { binary: manifest.targets.compile.metadata.semio.rustBuildIntent.binary, installDependsOn: manifest.targets.install.dependsOn, capturesBeforeBuildBeforeInstall: order[0]! < order[1]! && order[1]! < order[2]! },
          },
        };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const accepts = new Ajv({ strict: true }).compile({ type: "array", items: { type: "object", required: ["args", "expected"], properties: { args: { type: "array", items: { type: "string" } }, expected: { type: ["array", "null"], items: { type: "string" } } } } });
        expect(accepts(vectors.cases), JSON.stringify(accepts.errors)).toBe(true);
        return { projection: { invocations: vectors.cases.map((row: Json) => ({ args: row.args, invocation: row.expected })), staleCapable: vectors.mayRunStale.map((row: Json) => ({ args: row.args, mayRunStale: row.expected })), schedule: vectors.schedule } };
      },
    },
    "dashboard-controls-install-missing-modes-once": {
      subject: async (ctx) => ({ projection: { rows: await launchRows(read(ctx, VECTORS)) } }),
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const accepts = new Ajv({ strict: true }).compile(launchSchema);
        expect(accepts(vectors.launch), JSON.stringify(accepts.errors)).toBe(true);
        return {
          projection: {
            rows: sql((database) => vectors.launch.map((row: Json) => {
              const decided = database.query("with policy as (select ?1 in ('tasks','logs','stop','kill','open') or (?1='daemon' and ?2 in ('status','stop')) allowed), decision as (select not(allowed and ?3) inspect from policy) select inspect checks, inspect and ?4 rebuilds from decision").get(row.args[0], row.args[1] ?? "", Number(row.installed), Number(row.stale !== null)) as { checks: number; rebuilds: number };
              return { name: row.name, checks: decided.checks, rebuilds: decided.rebuilds, launches: row.outcome.startsWith("rebuild-") ? 0 : 1 };
            })),
          },
        };
      },
    },
    "the-source-digest-names-the-crate-closure": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const rows: Json[] = [];
        for (const mutation of vectors.staleness.mutations) {
          const { root, packageRoot } = stalenessTree(ctx, vectors);
          try {
            const before = await captureDashboardSources(packageRoot, root);
            for (const [path, content] of Object.entries<string>(mutation.write ?? {})) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
            for (const [path, seconds] of Object.entries<number>(mutation.touch ?? {})) { const time = statSync(join(root, path)).mtimeMs / 1000 + seconds; utimesSync(join(root, path), time, time); }
            rows.push({ name: mutation.name, roots: [...before.roots], stale: (await digestDashboardSources(root, before)) !== before.digest });
          } finally { await cleanupFixtureRoot(ctx, root); }
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        return { projection: { rows: vectors.staleness.mutations.map((mutation: Json) => ({ name: mutation.name, roots: vectors.staleness.roots, stale: mutation.stale })) } };
      },
    },
    "the-source-digest-retains-each-cargo-workspace": {
      subject: async (ctx) => {
        const vectors = read(ctx, WORKSPACES);
        const accepts = new Ajv({ strict: true }).compile(installationSchema.properties.sources);
        const rows: Json[] = [];
        for (const selection of [vectors, ...vectors.selections]) for (const row of selection.mutations) {
          const root = fixtureRoot(ctx);
          try {
            for (const [path, content] of Object.entries<string>(vectors.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
            const before = await captureDashboardSources(join(root, selection.package), root);
            expect(accepts(before)).toBe(true);
            const declared = ((Bun.TOML.parse(readFileSync(join(root, selection.package, "Cargo.toml"), "utf8")) as Json).package as { workspace?: string }).workspace;
            const lock = declared ? relative(root, join(root, selection.package, declared, "Cargo.lock")).replaceAll("\\", "/") : "Cargo.lock";
            const time = statSync(join(root, row.path)).mtimeMs / 1000 + 2;
            utimesSync(join(root, row.path), time, time);
            rows.push({ package: selection.package, path: row.path, roots: [...before.roots], manifests: [...before.manifests], lockCaptured: before.manifests.includes(lock), stale: (await digestDashboardSources(root, before)) !== before.digest });
          } finally { await cleanupFixtureRoot(ctx, root); }
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, WORKSPACES);
        const rows: Json[] = [];
        for (const selection of [vectors, ...vectors.selections]) for (const row of selection.mutations) {
          const declared = (parseToml(vectors.files[`${selection.package}/Cargo.toml`]) as Json).package?.workspace as string | undefined;
          const lock = declared ? join(selection.package, declared, "Cargo.lock").replaceAll("\\", "/").replace(/^[^/]+\/\.\.\//u, "") : "Cargo.lock";
          rows.push({ package: selection.package, path: row.path, roots: selection.roots, manifests: selection.manifests, lockCaptured: (selection.manifests as string[]).includes(lock), stale: row.stale });
        }
        return { projection: { rows } };
      },
    },
    "invalid-installation-metadata-is-recovered-before-stale-capable-controls": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const selected = selectedMode();
        const rows: Json[] = [];
        for (const row of vectors.installationRecordCases) {
          const { root, packageRoot } = stalenessTree(ctx, vectors);
          try {
            const digest = "a".repeat(64);
            const record: Json = { version: 5, platform: process.platform, mode: selected, path: `.cache/b/t/m/dashboard-cli/${selected}/${digest}/${NAME}`, sources: await captureDashboardSources(packageRoot, root), compiled: { builtAtMs: Date.now() + 1, sources: ["mod/📦️packages/🦀️rust/🦀️.rs"], digests: [""] }, digest, bytes: 1, permissions: 0o755 };
            if (row.mutation === "version") record.version = 2;
            else if (row.mutation === "platform") record.platform = process.platform === "linux" ? "darwin" : "linux";
            else if (row.mutation === "mode") record.mode = selected === "prototype" ? "release" : "prototype";
            else if (row.mutation === "path") record.path = ".cache/b/t/m/other/semio";
            else if (row.mutation === "manifests") delete record.sources.manifests;
            else if (row.mutation === "unknown") record.unknown = true;
            if (row.mutation !== "absent") { const file = join(root, STATE, selected, "installed.json"); mkdirSync(dirname(file), { recursive: true }); writeFileSync(file, row.mutation === "unreadable" ? "{" : JSON.stringify(record)); }
            const installed = dashboardInstalled(root, selected);
            const reason = await staleDashboard(root, selected);
            if (installed) expect(installedDashboard(root, selected, root)).toBe(join(root, record.path)); else expect(() => installedDashboard(root, selected, root), row.name).toThrow();
            expect(mayRunStale(["tasks"])).toBe(true);
            rows.push({ name: row.name, installed, reason: reason ?? null });
          } finally { await cleanupFixtureRoot(ctx, root); }
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const selected = selectedMode();
        const validate = new Ajv({ strict: true }).compile(installationSchema);
        const digest = "a".repeat(64);
        return {
          projection: {
            rows: sql((database) => vectors.installationRecordCases.map((row: Json) => {
              const record: Json = { version: 5, platform: process.platform, mode: selected, path: `.cache/b/t/m/dashboard-cli/${selected}/${digest}/${NAME}`, sources: { roots: ["mod/📦️packages/🦀️rust"], manifests: ["Cargo.lock", "Cargo.toml"], digest: "1:" + "b".repeat(40) }, compiled: { builtAtMs: 1, sources: ["mod/📦️packages/🦀️rust/🦀️.rs"], digests: [""] }, digest, bytes: 1, permissions: 0o755 };
              if (row.mutation === "version") record.version = 2;
              else if (row.mutation === "platform") record.platform = process.platform === "linux" ? "darwin" : "linux";
              else if (row.mutation === "mode") record.mode = selected === "prototype" ? "release" : "prototype";
              else if (row.mutation === "path") record.path = ".cache/b/t/m/other/semio";
              else if (row.mutation === "manifests") delete record.sources.manifests;
              else if (row.mutation === "unknown") record.unknown = true;
              const readable = row.mutation !== "absent" && row.mutation !== "unreadable";
              const decided = database.query("select ?1 and json_extract(?2,'$.platform')=?3 and json_extract(?2,'$.mode')=?4 and json_extract(?2,'$.path')='.cache/b/t/m/dashboard-cli/'||?4||'/'||json_extract(?2,'$.digest')||'/'||?5 installed").get(Number(readable && validate(record)), JSON.stringify(record), process.platform, selected, NAME) as { installed: number };
              expect(Boolean(decided.installed), row.name).toBe(row.installed);
              return { name: row.name, installed: Boolean(decided.installed), reason: row.reason ?? null };
            })),
          },
        };
      },
    },
    "atomic-source-replacement-with-preserved-timestamps-is-stale": {
      subject: async (ctx) => {
        const vectors = read(ctx, WORKSPACES);
        const rows: Json[] = [];
        for (const row of vectors.replacements) {
          const root = fixtureRoot(ctx);
          try {
            for (const [path, content] of Object.entries<string>(vectors.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
            const path = join(root, row.path), prior = statSync(path), content = readFileSync(path, "utf8"), replacement = content.replace(row.from, row.to);
            const before = await captureDashboardSources(join(root, vectors.package), root);
            expect(replacement).not.toBe(content);
            expect(Buffer.byteLength(replacement)).toBe(Buffer.byteLength(content));
            const temporary = path + ".swap";
            writeFileSync(temporary, replacement);
            utimesSync(temporary, prior.atime, prior.mtime);
            renameSync(temporary, path);
            const after = statSync(path);
            expect([after.size, Math.trunc(after.mtimeMs)], row.path).toEqual([prior.size, Math.trunc(prior.mtimeMs)]);
            rows.push({ path: row.path, stale: (await digestDashboardSources(root, before)) !== before.digest });
          } finally { await cleanupFixtureRoot(ctx, root); }
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, WORKSPACES);
        return {
          projection: {
            rows: sql((database) => vectors.replacements.map((row: Json) => {
              const content = vectors.files[row.path] as string;
              const replacement = content.replace(row.from, row.to);
              const decided = database.query("select ?1<>?2 and (?3 in (select value from json_each(?4)) or exists(select 1 from json_each(?5) where substr(?3,1,length(value)+1)=value||'/')) stale").get(Buffer.from(content), Buffer.from(replacement), row.path, JSON.stringify(vectors.manifests), JSON.stringify(vectors.roots)) as { stale: number };
              return { path: row.path, stale: Boolean(decided.stale) };
            })),
          },
        };
      },
    },
    "installation-staleness-ignores-publication-bytes": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const { root, packageRoot } = stalenessTree(ctx, vectors);
        try {
          return await withPublishedFixture(ctx, root, packageRoot, async (publish, options) => {
            const first = await staleDashboard(root, options.mode);
            await publish("first executable");
            await installDashboard(packageRoot, root, options);
            const installed = await staleDashboard(root, options.mode);
            await publish("second executable");
            const republished = await staleDashboard(root, options.mode);
            writeFileSync(join(root, "mod/🎮️registry/🦀️.rs"), "pub fn registry(){2;}\n");
            const edited = await staleDashboard(root, options.mode);
            await installDashboard(packageRoot, root, options);
            const reinstalled = await staleDashboard(root, options.mode);
            writeFileSync(join(root, "mod/🎮️registry/🆕️.rs"), "pub fn added(){}\n");
            const added = await staleDashboard(root, options.mode);
            return { projection: { beforeInstall: first ?? null, afterInstall: installed ?? null, afterRepublishing: republished ?? null, afterEdit: count(edited, /^its sources changed since installation \(\d+ files\)$/), afterReinstall: reinstalled ?? null, afterAddingAFile: count(added, /\d+ -> \d+ files/) } };
          });
        } finally { await cleanupFixtureRoot(ctx, root); }
      },
      oracle: () => ({ projection: { beforeInstall: "it is not installed", afterInstall: null, afterRepublishing: null, afterEdit: "changed", afterReinstall: null, afterAddingAFile: "changed" } }),
    },
    "the-installation-receipt-binds-mode-bytes-and-permissions": {
      subject: async (ctx) => {
        const root = fixtureRoot(ctx), packageRoot = minimalPackage(root);
        const validate = new Ajv({ strict: true }).compile(installationSchema);
        try {
          return await withPublishedFixture(ctx, root, packageRoot, async (publish, options) => {
            await publish(options.mode);
            const path = await installDashboard(packageRoot, root, options);
            const record = JSON.parse(readFileSync(join(root, STATE, options.mode, "installed.json"), "utf8"));
            return { projection: { valid: validate(record), mode: record.mode, directory: record.path.includes(`.cache/b/t/m/dashboard-cli/${options.mode}/`), bytes: record.bytes, permissions: record.permissions, compiledSources: record.compiled.sources, executableIsTheRecordedOne: (await dashboardExecutable(packageRoot, root, options)) === path } };
          });
        } finally { await cleanupFixtureRoot(ctx, root); }
      },
      oracle: () => {
        const mode = selectedMode();
        const validate = new Ajv({ strict: true }).compile(installationSchema);
        const record = { version: 5, platform: process.platform, mode, path: `.cache/b/t/m/dashboard-cli/${mode}/${sha(mode)}/${NAME}`, sources: { roots: ["p"], manifests: ["Cargo.toml"], digest: "1:" + "b".repeat(40) }, compiled: { builtAtMs: 1, sources: ["p/Cargo.toml"], digests: [sha("")] }, digest: sha(mode), bytes: Buffer.byteLength(mode), permissions: 0o755 };
        return { projection: { valid: validate(record), mode, directory: true, bytes: Buffer.byteLength(mode), permissions: 0o755, compiledSources: ["p/Cargo.toml"], executableIsTheRecordedOne: true } };
      },
    },
    "immutable-installation-preserves-old-bytes": {
      subject: async (ctx) => {
        const root = fixtureRoot(ctx), packageRoot = minimalPackage(root);
        try {
          return await withPublishedFixture(ctx, root, packageRoot, async (publish, options) => {
            const first = Buffer.from("first executable"), second = Buffer.from("second executable");
            await publish(first);
            const a = await installDashboard(packageRoot, root, options);
            const reused = (await dashboardExecutable(packageRoot, root, options)) === a;
            await publish(second);
            const stillFirst = (await dashboardExecutable(packageRoot, root, options)) === a;
            const b = await installDashboard(packageRoot, root, options);
            return { projection: { firstAddress: basename(dirname(a)), reusedIdentical: reused, republishingDoesNotMoveTheSelection: stillFirst, secondAddress: basename(dirname(b)), oldBytesKept: readFileSync(a).toString(), newBytes: readFileSync(b).toString() } };
          });
        } finally { await cleanupFixtureRoot(ctx, root); }
      },
      oracle: () => ({ projection: { firstAddress: sha("first executable"), reusedIdentical: true, republishingDoesNotMoveTheSelection: true, secondAddress: sha("second executable"), oldBytesKept: "first executable", newBytes: "second executable" } }),
    },
    "the-installed-finite-dashboard-retains-the-original-handoff": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const root = fixtureRoot(ctx), workspace = (await repository()).root, selected = selectedMode(), authored = vectors.installedRunner.authoring;
        let staged: { source: string; directory: string; existing: boolean } | undefined;
        try {
          await withRepositoryToolingStoreV1(workspace, ctx.invocation, createIssuedResourceControlV1(ctx.invocation, "cache:entry", 0), async (tools) => {
            const control = scriptCompilerAdmissionControlV1(ctx.invocation, "dashboard:bridge-fixture", 120000);
            const source = join(tools.root, "bridge-" + basename(root)), bytes = readFileSync(process.execPath), digest = sha(bytes);
            const executable = join(tools.root, "dashboard-cli", selected, digest, NAME), directory = dirname(executable), existing = existsSync(directory);
            copyFileSync(process.execPath, source, constants.COPYFILE_FICLONE);
            chmodSync(source, 0o755);
            staged = { source, directory, existing };
            await stageArtifacts(directory, "dashboard-installation:" + selected, new Map([[NAME, source]]), { control, leaseDirectory: join(workspace, ".cache/b/l/m/data") });
            writeFileSync(join(root, "daemon"), 'import {writeFileSync} from "node:fs";writeFileSync("observed.json",JSON.stringify({arguments:process.argv.slice(2),mode:process.env.SEMIO_BUILD_MODE,envelope:JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION)}));console.log("[TRACE] finite installed dashboard original handoff");');
            const record = { version: 3, platform: process.platform, mode: selected, path: relative(workspace, executable).replaceAll("\\", "/"), sources: { roots: ["fixture"], manifests: ["Cargo.toml"], digest: `0:${"a".repeat(40)}` }, digest, bytes: bytes.length, permissions: 0o755 };
            expect(new Ajv({ strict: true }).compile(installationSchema)(record)).toBe(true);
            const file = join(root, STATE, selected, "installed.json");
            mkdirSync(dirname(file), { recursive: true });
            writeFileSync(file, JSON.stringify(record));
          });
          const capabilities = { tool: "bazel", workspaceRoot: workspace, arguments: authored.arguments, selection: authored.arguments, buildMode: selected, native: authored.native, launches: [authored.arguments] };
          const envelope = createScriptProcessEnvelope({ ...authored.policy, version: 1 }, capabilities, Date.now());
          await new Promise<void>((done) => setTimeout(done, authored.receivingDelayMilliseconds));
          await withScriptProcessEnvelope(envelope, async (invocation) => {
            const launchControl = scriptCompilerAdmissionControlV1(invocation, "dashboard:bridge-launch", 30000);
            expect(await launchDashboard(root, ["daemon", "status"], { workspace, mode: selected, network: { offline: true }, control: launchControl, invocation })).toBe(0);
          });
          const observed = JSON.parse(readFileSync(join(root, "observed.json"), "utf8"));
          const deadline = observed.envelope.deadlineEpochMilliseconds as number;
          let graph = true;
          try { statSync(buildGraphPathV1(root)); } catch { graph = false; }
          return { projection: { arguments: observed.arguments, mode: observed.mode, policy: observed.envelope.policy, capabilities: observed.envelope.capabilities.arguments, deadlineNotExtended: deadline <= envelope.deadlineEpochMilliseconds! && deadline > envelope.deadlineEpochMilliseconds! - 100, buildGraphPresent: graph } };
        } finally {
          if (staged) { rmSync(staged.source, { force: true }); if (!staged.existing) rmSync(staged.directory, { recursive: true, force: true }); }
          await cleanupFixtureRoot(ctx, root);
        }
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        return { projection: { arguments: vectors.installedRunner.expected.arguments, mode: selectedMode(), policy: vectors.installedRunner.authoring.policy, capabilities: vectors.installedRunner.authoring.arguments, deadlineNotExtended: true, buildGraphPresent: false } };
      },
    },
    "authored-build-requests-close-before-original-birth": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const accepts = new Ajv({ strict: true });
        expect(accepts.compile(launchSchema.definitions.BootstrapCases)(vectors.bootstrap)).toBe(true);
        const body = extract(CALLER_SOURCE, ["readOwnedBuildInvocationV1"]);
        const rows: Json[] = [];
        for (const row of vectors.bootstrap) {
          const direct = dashboardBuildDescendantsV1(row.args);
          let launches: unknown;
          for (const tool of ["nx", "bazel"] as const) for (const mode of ["prototype", "release"] as const) {
            const environment = { SEMIO_BUILD_TOOL: tool, SEMIO_BUILD_MODE: mode, CARGO_NET_OFFLINE: "true" };
            const initial = createNativeBuildCallerCapabilitiesV1(process.cwd(), row.args, tool, environment);
            const grant = (await createBuildBootstrapCapabilitiesV1(process.cwd(), ["repo", ...row.args], environment)) as NativeBuildCallerCapabilitiesV1;
            expect(grant.arguments).toEqual(initial.arguments); expect(grant.selection).toEqual(initial.selection); expect(grant.native).toEqual(initial.native); expect([grant.tool, grant.buildMode]).toEqual([tool, mode]);
            const token = Object.freeze({ fixture: "received" });
            const read = withPorts(body, "readOwnedBuildInvocationV1", { schema: callerSchema, resolve, declaredCapabilitiesV1, buildOperationArgumentsV1, readIssuedScriptProcessEnvelopeV1: (value: unknown) => { expect(value).toBe(token); return { capabilities: grant }; }, validateJsonSchemaSubset: (schema: object, value: unknown) => (accepts.compile(schema)(value) ? [] : ["refused"]) });
            for (const request of row.descendants) expect(read(process.cwd(), token, request)).toBe(grant);
            expect(() => read(process.cwd(), token, ["run", "@semio-tech/repo-dashboard-rs:unowned"])).toThrow("Undeclared original Repo build selection");
            expect(() => read(process.cwd(), token, ["run", "@semio-tech/repo-dashboard-rs:build", "--unexpected"])).toThrow("Undeclared original Repo build selection");
            const seen = grant.launches.filter((request) => request[0] === "repo");
            if (launches !== undefined) expect(seen).toEqual(launches as string[][]);
            launches = seen;
          }
          rows.push({ name: row.name, direct, launches });
        }
        return { projection: { rows, workflowRefused: dashboardInvocation(["run", "@semio-tech/repo-dashboard-rs:workflow"]) ?? null, graphRefused: dashboardInvocation(["run", "@semio-tech/repo-dashboard-rs:run", "--graph=stdout"]) ?? null, forwarded: dashboardInvocation(["run", "@semio-tech/repo-dashboard-rs:run", "--", "workflow", "status"]) ?? null } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const owner = JSON.parse(readFileSync(new URL("../../../../🎛️dashboard/📦️packages/🦀️rust/📋️project.json", import.meta.url), "utf8"));
        return {
          projection: {
            rows: sql((database) => vectors.bootstrap.map((row: Json) => {
              const found = database.query("with recursive edges(parent,child) as (select ?1||':'||target.key, json_extract(child.value,'$.project')||':'||json_extract(child.value,'$.target') from json_each(?2,'$.targets') target join json_each(target.value,'$.metadata.semio.execution.children') child), reachable(child,depth) as (select ?3,0 union all select edges.child,depth+1 from reachable join edges on edges.parent=reachable.child where depth<64) select json_group_array(json_array('run',child)) descendants from (select child from reachable where depth>0 order by depth,child)").get(owner.name, JSON.stringify(owner), row.args[1]) as { descendants: string };
              const descendants = JSON.parse(found.descendants) as string[][];
              expect(descendants, row.name).toEqual(row.descendants);
              return { name: row.name, direct: row.direct, launches: [["repo", ...row.args], ...descendants.map((request) => ["repo", ...request])] };
            })),
            workflowRefused: null,
            graphRefused: null,
            forwarded: ["workflow", "status"],
          },
        };
      },
    },
    "malformed-or-unowned-child-declarations-are-refused": {
      subject: () => {
        const body = extract(LIBRARY_SOURCE, ["dashboardBuildDescendantsV1"]);
        const original = JSON.parse(readFileSync(join(dashboardPackageRoot, "📋️project.json"), "utf8"));
        const rows: Json[] = [];
        for (const mutation of ["owner", "foreign-child", "missing-child", "extra-key", "missing-children"]) {
          const owner = structuredClone(original), declaration = owner.targets.run.metadata.semio.execution;
          if (mutation === "owner") owner.name = "another-owner";
          if (mutation === "foreign-child") declaration.children[0].project = "another-owner";
          if (mutation === "missing-child") declaration.children[0].target = "unowned";
          if (mutation === "extra-key") declaration.unowned = true;
          if (mutation === "missing-children") delete declaration.children;
          const descendants = withPorts(body, "dashboardBuildDescendantsV1", { join, dashboardPackageRoot, lstatSync, orchestrationSchema, validateJsonSchemaSubset, readFileSync: (path: string) => { expect(path).toBe(join(dashboardPackageRoot, "📋️project.json")); return JSON.stringify(owner); } });
          let refused = false;
          try { descendants(["run", "@semio-tech/repo-dashboard-rs:run"]); } catch (error) { refused = /dashboard bootstrap/.test(String((error as Error).message)); }
          rows.push({ mutation, refused });
        }
        return { projection: { rows } };
      },
      oracle: () => {
        const original = JSON.parse(readFileSync(new URL("../../../../🎛️dashboard/📦️packages/🦀️rust/📋️project.json", import.meta.url), "utf8"));
        const schema = new Ajv({ strict: true }).compile(orchestrationSchema);
        const rows = ["owner", "foreign-child", "missing-child", "extra-key", "missing-children"].map((mutation) => {
          const owner = structuredClone(original), declaration = owner.targets.run.metadata.semio.execution;
          if (mutation === "owner") owner.name = "another-owner";
          if (mutation === "foreign-child") declaration.children[0].project = "another-owner";
          if (mutation === "missing-child") declaration.children[0].target = "unowned";
          if (mutation === "extra-key") declaration.unowned = true;
          if (mutation === "missing-children") delete declaration.children;
          const owned = (declaration.children ?? []).every((child: Json) => child.project === owner.name && child.project === original.name && child.target in owner.targets) && owner.name === original.name;
          return { mutation, refused: !schema(declaration) || !owned };
        });
        return { projection: { rows } };
      },
    },
    "closed-source-and-native-leaves-carry-no-child-authority": {
      subject: () => {
        const vectors = JSON.parse(readFileSync(new URL("../🧫️fixtures/🧊️dashboard-execution/🔣️.json", import.meta.url), "utf8")) as Json;
        const body = extract(LIBRARY_SOURCE, ["dashboardBuildDescendantsV1"]);
        const original = JSON.parse(readFileSync(join(dashboardPackageRoot, "📋️project.json"), "utf8"));
        const rows = vectors.bootstrapLeaves.map((row: Json, index: number) => {
          const owner = structuredClone(original);
          owner.targets.run.metadata.semio.execution = row.declaration;
          const read = withPorts(body, "dashboardBuildDescendantsV1", { join, dashboardPackageRoot, lstatSync, orchestrationSchema, executionSchema, validateJsonSchemaSubset, readFileSync: () => JSON.stringify(owner) });
          let accepted = true, descendants: unknown = null;
          try { descendants = read(["run", "@semio-tech/repo-dashboard-rs:run"]); } catch (error) { accepted = !/Closed dashboard bootstrap declaration required/.test(String((error as Error).message)); }
          return { index, accepted, descendants };
        });
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const schema = new Ajv({ strict: true }).compile(executionSchema);
        return { projection: { rows: vectors.bootstrapLeaves.map((row: Json, index: number) => ({ index, accepted: schema(row.declaration), descendants: row.accepted ? [] : null })) } };
      },
    },
    "the-package-root-resolves-the-physical-authored-owner": {
      subject: () => {
        const file = join(dashboardPackageRoot, "📋️project.json"), facts = lstatSync(file), owner = JSON.parse(readFileSync(file, "utf8"));
        return { projection: { packageRoot: relative(process.cwd(), dashboardPackageRoot).replaceAll("\\", "/"), plainFile: facts.isFile() && !facts.isSymbolicLink(), project: owner.name, schemaAccepts: new Ajv({ strict: true }).validate(installationSchema.definitions.PackageOwner, { project: owner.name, workspaceRelative: relative(process.cwd(), dashboardPackageRoot).replaceAll("\\", "/"), installationRelative: relative(dirname(process.cwd()), dashboardPackageRoot).replaceAll("\\", "/") }) } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, VECTORS);
        const accepts = new Ajv({ strict: true }).validate(installationSchema.definitions.PackageOwner, vectors.packageOwner);
        const named = sql((database) => (database.query("select json_extract(?1,'$.project') owner").get(JSON.stringify(vectors.packageOwner)) as { owner: string }).owner);
        return { projection: { packageRoot: vectors.packageOwner.workspaceRelative, plainFile: true, project: named, schemaAccepts: accepts } };
      },
    },
    "a-moved-freshness-basis-is-never-exported": {
      subject: async (ctx) => {
        const vectors = read(ctx, COMPILED);
        const tree = await recordedTree(ctx, vectors, "mv");
        const path = vectors.compiled[0] as string;
        const poisoned = { ...tree.artifact.compiled, digests: tree.artifact.compiled.digests.map((digest: string, index: number) => (index === 0 ? "" : digest)) };
        const clean = movedDashboardSourceV1(tree.artifact.compiled) ?? null;
        const moved = movedDashboardSourceV1(poisoned) ?? null;
        writeFileSync(join(tree.root, STATE, tree.selected, tree.protocol.directory, tree.protocol.record), JSON.stringify({ ...tree.artifact, compiled: poisoned }));
        mutate(tree.root, "rewrite-same", path);
        const changed = changedDashboardSourceV1(tree.root, poisoned) ?? null;
        const current = currentDashboardArtifactV1(tree.root, tree.selected) === undefined;
        const source = readFileSync(LIBRARY_SOURCE, "utf8");
        const body = source.slice(source.indexOf("export async function exportDashboardArtifactV1"), source.indexOf("export async function installDashboardArtifactV1"));
        const refusal = body.indexOf('refuseBootstrapV1("stale","dashboard.artifact-sources-moved"');
        return { projection: { clean, moved, changed, notCurrent: current, refusesBeforeWriting: refusal > 0 && body.indexOf("moved=movedDashboardSourceV1(compiled)") > 0 && refusal < body.indexOf("mkdirSync(directory") && refusal < body.indexOf("writeRecord(") } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, COMPILED);
        return { projection: { clean: null, moved: vectors.compiled[0], changed: vectors.compiled[0], notCurrent: true, refusesBeforeWriting: true } };
      },
    },
    "compiled-files-change-exactly-when-missing-or-touched-with-other-bytes": {
      subject: async (ctx) => {
        const vectors = read(ctx, COMPILED);
        const rows: Json[] = [];
        for (const [index, row] of vectors.mutations.entries()) {
          const tree = await recordedTree(ctx, vectors, "m" + index);
          expect([...tree.sources.roots]).toEqual(vectors.roots);
          mutate(tree.root, row.kind, row.path);
          const reason = await staleDashboard(tree.root, tree.selected);
          if (row.compiled && !row.digest) expect(reason, row.name).toBe(`its compiled source ${row.path} changed after the build that produced it`);
          rows.push({ name: row.name, compiledChanged: changedDashboardSourceV1(tree.root, tree.artifact.compiled) !== undefined, digestChanged: (await digestDashboardSources(tree.root, tree.sources)) !== tree.sources.digest, stale: reason !== undefined, artifactCurrent: currentDashboardArtifactV1(tree.root, tree.selected) !== undefined });
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, COMPILED);
        return {
          projection: {
            rows: sql((database) => vectors.mutations.map((row: Json, index: number) => {
              const root = join(ctx.workDir, "o" + index);
              rmSync(root, { recursive: true, force: true });
              for (const [path, content] of Object.entries<string>(vectors.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
              Bun.sleepSync(5);
              const builtAt = Date.now();
              Bun.sleepSync(5);
              const then = (vectors.compiled as string[]).map((path) => sha(readFileSync(join(root, path))));
              mutate(root, row.kind, row.path);
              const facts = (vectors.compiled as string[]).map((path, position) => { try { const stat = statSync(join(root, path)); return { missing: 0, mtime: stat.mtimeMs, ctime: stat.ctimeMs, now: sha(readFileSync(join(root, path))), then: then[position] }; } catch { return { missing: 1, mtime: 0, ctime: 0, now: "", then: "" }; } });
              const decided = database.query("select count(*) changed from json_each(?1) where json_extract(value,'$.missing')=1 or (max(json_extract(value,'$.mtime'),json_extract(value,'$.ctime'))>=?2 and json_extract(value,'$.now')<>json_extract(value,'$.then'))").get(JSON.stringify(facts), builtAt) as { changed: number };
              expect(Boolean(decided.changed), row.name).toBe(row.compiled);
              return { name: row.name, compiledChanged: row.compiled, digestChanged: row.digest, stale: row.digest || row.compiled, artifactCurrent: !row.compiled };
            })),
          },
        };
      },
    },
    "a-current-artifact-answers-only-while-its-bytes-and-permissions-hold": {
      subject: async (ctx) => {
        const vectors = read(ctx, COMPILED);
        const rows: Json[] = [];
        for (const [index, row] of vectors.executables.entries()) {
          const tree = await recordedTree(ctx, vectors, "e" + index);
          if (row.kind === "remove") rmSync(tree.artifactExecutable); else if (row.kind === "append") appendFileSync(tree.artifactExecutable, "!"); else if (row.kind === "chmod") chmodSync(tree.artifactExecutable, 0o444);
          const answer = currentDashboardArtifactV1(tree.root, tree.selected);
          rows.push({ name: row.name, current: answer?.executable === tree.artifactExecutable, compiledFiles: answer ? answer.compiled : null });
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const vectors = read(ctx, COMPILED);
        return { projection: { rows: vectors.executables.map((row: Json) => ({ name: row.name, current: row.current, compiledFiles: row.current ? vectors.compiled.length : null })) } };
      },
    },
    "build-is-a-cacheable-artifact-producer-with-one-record-schema": {
      subject: () => {
        const manifest = project as Json;
        const protocol = installationSchema.definitions.ArtifactProtocol.const;
        const validate = new Ajv({ strict: true }).compile(installationSchema);
        const record: Json = { version: 5, platform: "darwin", mode: "prototype", path: `.cache/b/t/m/dashboard-cli/prototype/${"c".repeat(64)}/semio`, sources: { roots: ["app"], manifests: ["Cargo.lock"], digest: "1:" + "d".repeat(40) }, compiled: { builtAtMs: 1, sources: ["app/🦀️.rs", "Cargo.lock"], digests: ["e".repeat(64), ""] }, digest: "c".repeat(64), bytes: 1, permissions: 0o755 };
        const without = Object.fromEntries(Object.entries(record).filter(([key]) => key !== "compiled"));
        return {
          projection: {
            sourcesRecord: manifest.targets.compile.metadata.semio.rustBuildIntent.sourcesRecord === installationSchema.definitions.CompiledSourceProtocol.const.record,
            build: [manifest.targets.build.cache, manifest.targets.build.metadata.semio.cache, manifest.targets.build.metadata.semio.execution.kind],
            buildOutputs: manifest.targets.build.outputs.map((output: string) => output.replace(protocol.directory, "<artifact-directory>")),
            install: [manifest.targets.install.cache, manifest.targets.install.dependsOn, manifest.targets.install.metadata.semio.cache.class],
            records: { valid: validate(record), artifactPathValid: validate({ ...record, path: `${STATE}/prototype/${protocol.directory}/semio` }), withoutBasis: validate(without), basisWithoutDigests: validate({ ...record, compiled: { builtAtMs: 1, sources: ["app/🦀️.rs"] } }), shortDigest: validate({ ...record, compiled: { ...record.compiled, digests: ["short", ""] } }), oldVersion: validate({ ...record, version: 4 }) },
          },
        };
      },
      oracle: () => ({
        projection: {
          sourcesRecord: true,
          build: [true, { version: 1, class: "deterministic", reason: "pure-function-of-inputs" }, "orchestration"],
          buildOutputs: ["{workspaceRoot}/.🧬semio/🦑️repo/⚡️cache/🎛️dashboard/{options.env.SEMIO_BUILD_MODE}/<artifact-directory>"],
          install: [false, ["build"], "side-effecting"],
          records: { valid: true, artifactPathValid: true, withoutBasis: false, basisWithoutDigests: false, shortDigest: false, oldVersion: false },
        },
      }),
    },
    "installing-a-named-artifact-answers-without-the-tools-store": {
      subject: async (ctx) => {
        const vectors = read(ctx, COMPILED);
        const tree = await recordedTree(ctx, vectors, "i0");
        mutate(tree.root, "rewrite-same", "app/🎮️registry/🦀️.rs");
        const before = await staleDashboard(tree.root, tree.selected);
        const answered = (await installDashboardArtifactV1(tree.packageRoot, tree.root, optionsOf(ctx, tree.root))) === tree.installedExecutable;
        const store = existsSync(join(tree.root, ".cache/b/l"));
        const after = await staleDashboard(tree.root, tree.selected);
        const refusal = async (tree2: Awaited<ReturnType<typeof recordedTree>>): Promise<string> => { try { await installDashboardArtifactV1(tree2.packageRoot, tree2.root, optionsOf(ctx, tree2.root)); return "installed"; } catch (error) { return /dashboard\.artifact-[a-z-]+/.exec(String((error as Error).message))?.[0] ?? "other"; } };
        const stale = await recordedTree(ctx, vectors, "i1");
        mutate(stale.root, "write", "schema/🔣️.json");
        const foreign = await recordedTree(ctx, vectors, "i2");
        writeFileSync(join(foreign.root, STATE, foreign.selected, foreign.protocol.directory, foreign.protocol.record), JSON.stringify({ ...foreign.artifact, platform: process.platform === "linux" ? "darwin" : "linux" }));
        const missing = await recordedTree(ctx, vectors, "i3");
        rmSync(missing.artifactExecutable);
        return { projection: { staleBefore: count(before, /^its sources changed since installation/), answeredWithTheInstalledExecutable: answered, toolsStoreOpened: store, staleAfter: after ?? null, stale: await refusal(stale), foreign: await refusal(foreign), missing: await refusal(missing) } };
      },
      oracle: () => ({ projection: { staleBefore: "changed", answeredWithTheInstalledExecutable: true, toolsStoreOpened: false, staleAfter: null, stale: "dashboard.artifact-behind-sources", foreign: "dashboard.artifact-required", missing: "dashboard.artifact-required" } }),
    },
    "a-build-of-a-current-artifact-runs-no-nested-compile": {
      subject: async (ctx) => {
        const vectors = read(ctx, COMPILED);
        const current = await recordedTree(ctx, vectors, "b0"), stale = await recordedTree(ctx, vectors, "b1");
        mutate(current.root, "rewrite-same", "schema/🔣️.json");
        mutate(stale.root, "write", "schema/🔣️.json");
        const lines: string[] = [], write = process.stderr.write;
        process.stderr.write = ((chunk: string | Uint8Array) => { lines.push(String(chunk)); return true; }) as typeof process.stderr.write;
        let answered = false;
        try { answered = (await buildDashboardArtifactV1(current.packageRoot, current.root, optionsOf(ctx, current.root))) === current.artifactExecutable; } finally { process.stderr.write = write; }
        const said = lines.filter((line) => line.startsWith(`[dashboard] ${current.selected} `));
        let goesOn = "";
        try { await buildDashboardArtifactV1(stale.packageRoot, stale.root, optionsOf(ctx, stale.root)); goesOn = "built"; } catch (error) { goesOn = String((error as Error).message).includes("📋️project.json") ? "went-on-to-build" : "other"; }
        return { projection: { answeredTheExecutable: answered, lines: said.length, namesTheSourceDigest: said[0]?.includes(String(Number.parseInt(current.sources.digest))) ?? false, namesTheCompiledFiles: said[0]?.includes(String(vectors.compiled.length)) ?? false, staleOne: goesOn } };
      },
      oracle: () => ({ projection: { answeredTheExecutable: true, lines: 1, namesTheSourceDigest: true, namesTheCompiledFiles: true, staleOne: "went-on-to-build" } }),
    },
    "a-cold-launch-is-decided-by-installation-and-source-state": {
      subject: async (ctx) => {
        const vectors = read(ctx, VECTORS);
        const cold = read(ctx, COLD);
        expect(new Ajv({ strict: true }).compile(coldSchema as object)(cold)).toBe(true);
        const selected = selectedMode();
        const rows: Json[] = [];
        for (const row of cold.cases) {
          const { root, packageRoot } = stalenessTree(ctx, vectors);
          try {
            if (row.valid || row.installed) {
              const digest = "a".repeat(64);
              const record: Json = { version: 5, platform: process.platform, mode: selected, path: `.cache/b/t/m/dashboard-cli/${selected}/${digest}/${NAME}`, sources: await captureDashboardSources(packageRoot, root), compiled: { builtAtMs: Date.now() + 1, sources: ["mod/📦️packages/🦀️rust/🦀️.rs"], digests: [""] }, digest, bytes: 1, permissions: 0o755 };
              if (!row.valid) record.unknown = true;
              const file = join(root, STATE, selected, "installed.json");
              mkdirSync(dirname(file), { recursive: true });
              writeFileSync(file, JSON.stringify(record));
              if (row.valid && row.recorded !== row.current) writeFileSync(join(root, "mod/🎮️registry/🦀️.rs"), "pub fn registry() { 9; }\n");
            }
            rows.push({ id: row.id, installedAndValid: dashboardInstalled(root, selected), cold: (await staleDashboard(root, selected)) !== undefined });
          } finally { await cleanupFixtureRoot(ctx, root); }
        }
        return { projection: { rows } };
      },
      oracle: (ctx) => {
        const cold = read(ctx, COLD);
        expect(new Ajv({ strict: true }).compile(coldSchema as object)(cold)).toBe(true);
        return {
          projection: {
            rows: sql((database) => cold.cases.map((row: Json) => {
              const decided = database.query("SELECT NOT ?1 OR NOT ?2 OR ?3 IS NOT ?4 cold").get(Number(row.installed), Number(row.valid), row.recorded, row.current) as { cold: number };
              expect(Boolean(decided.cold), row.id).toBe(row.cold);
              return { id: row.id, installedAndValid: row.valid, cold: Boolean(decided.cold) };
            })),
          },
        };
      },
    },
  },
});
