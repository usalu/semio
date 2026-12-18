import {repositoryTestArtifactEnvironmentV1} from "../../💾️storage/🟦️.ts";
import { testLevelBudgetMs } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { REPO_TEST_DOMAIN_REL, REPO_TEST_RUST_PACKAGE_REL, REPO_TEST_PYTHON_HOST_REL, REPO_TEST_DOTNET_PACKAGE_REL, type MaterializedHost } from "../../🧱️contract/🟦️.ts";
import { type Implementation, type TestRole } from "@semio-tech/framework/test/adapter";
import { type DiscoveredCase, type OracleHostPackage, agentCacheRoot, loadOracleRegistry, markOutputDir, markRunComplete, oracleHostModule, oracleHostPackagesFor, subjectHostPackagesFor, testCacheDir, testTaxonomy } from "../../📦️packages/🟦️typescript/🟦️.ts";
import { provisionedPythonV1, pythonEnvironmentMissingV1, pythonOracleEnvironmentV1, toolchainRootsV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import { runProbe } from "@semio-tech/repo-lib/process";
import { writeCanonicalGoWorkspaceOverlay } from "@semio-tech/repo-lib/testing";
import { cargoLibraryIdentifier, rustIdentifiersOf, rustPackageReferenced, rustSubjectPackage } from "../../🕸️dependencies/🟨️.mjs";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { delimiter, dirname, join, relative, sep } from "node:path";
import { createRequire } from "node:module";
import { runtimeCommandNameV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";

/** 🦀️ Reads Cargo's machine output instead of assuming a target triple, profile directory or executable suffix. */
export function rustHostExecutableFromCargo(stdout: string): string | null {
  let executable: string | null = null;
  for (const line of stdout.split(/\r?\n/)) {
    if (line.trim() === "") continue;
    try {
      const message = JSON.parse(line) as { reason?: string; executable?: unknown; target?: { kind?: unknown; name?: unknown } };
      if (message.reason === "compiler-artifact" && message.target?.name === "host" && Array.isArray(message.target.kind) && message.target.kind.includes("bin") && typeof message.executable === "string") executable = message.executable;
    } catch {}
  }
  return executable;
}

export function hostDirFor(repoRoot: string, discovered: DiscoveredCase, role: TestRole, implementation: Implementation): string {
  const dir = join(testCacheDir(repoRoot, "hosts"), `${discovered.projectName}-${role}-${implementation}`);
  markOutputDir(repoRoot, dir, { testId: `${discovered.owner}::${discovered.case}`, cacheKey: `${role}:${implementation}` });
  markRunComplete(dir);
  return dir;
}

/**
 * 🔬️ Whether this repository actually SHIPS an implementation of the case's owner in
 * `implementation`'s language — the owner root, or the nearest ancestor of it up to its product or
 * plugin root (`testSubjectBoundaryOwnerKinds`), carrying a package directory for that language. A
 * package of an enclosing framework never implements a product or plugin nested inside it.
 *
 * The subject role means "this repository's own implementation, on the same inputs". An adapter file
 * in a language the owner ships no package in exists to HOST a reference library (that is what every
 * `🐍️component.py` in this repository is), so there is no subject there to dispatch — and asking for
 * one produces an `adapter has no subject registration` error for every scenario of the case, which
 * then enters the parity ratio as a null projection and drags a fully-passing case to zero. That is
 * not evidence of anything; it is the coordinator asking a question the taxonomy already answers.
 *
 * This is deliberately NOT "skip an implementation whose adapter registers no subject handlers":
 * an owner that ships a package in a language and whose adapter then forgets a subject registration
 * must still fail, loudly, per scenario. The language dir names come from the taxonomy's own
 * `testImplementationIds`, so no language is named here.
 */
export function ownerShipsImplementation(repoRoot: string, discovered: DiscoveredCase, implementation: Implementation): boolean {
  const taxonomy = testTaxonomy(repoRoot);
  const languageDir = Object.entries(taxonomy.testImplementationIds).find(([, id]) => id === implementation)?.[0];
  if (languageDir === undefined) return false;
  const segments = discovered.owner.split("/");
  for (let length = segments.length; length > 0; length -= 1) {
    if (existsSync(join(repoRoot, ...segments.slice(0, length), "📦️packages", languageDir))) return true;
    if (length >= 2 && taxonomy.testSubjectBoundaryOwnerKinds.includes(segments[length - 2]!)) return false;
  }
  return false;
}

/**
 * 🧩️ The native oracle packages this case's OWNER contributes, resolved from the discovered
 * contribution manifests. The framework links whatever an owner declares; it never names a package,
 * a plugin or a format, so a new artifact family needs no edit here.
 */
export function contributedOraclePackages(repoRoot: string, discovered: DiscoveredCase, implementation: Implementation): OracleHostPackage[] {
  return oracleHostPackagesFor(loadOracleRegistry(repoRoot), discovered.owner, implementation);
}

/**
 * 🔗️ Every Rust source below one case directory, so the host links only the packages the case itself names.
 * @see https://doc.rust-lang.org/cargo/reference/features.html#optional-dependencies
 */
export function rustSourcesBelow(directory: string): string[] {
  if (!existsSync(directory)) return [];
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return rustSourcesBelow(path);
    return entry.isFile() && entry.name.endsWith(".rs") ? [readFileSync(path, "utf8")] : [];
  });
}

/**
 * 🌱️ Seeds the lock of a generated Rust host from the `Cargo.lock` of the nearest workspace of its first path crate that has one, whenever the host manifest is new or changed, so the offline refresh keeps every pinned version (even a yanked one, which a fresh resolution never selects) and only prunes what the host does not use.
 * @see https://doc.rust-lang.org/cargo/commands/cargo-generate-lockfile.html
 */
export function seedRustHostLockV1(repoRoot: string, dir: string, manifest: string, crates: readonly (string | undefined)[]): boolean {
  const lock = join(dir, "Cargo.lock");
  if (existsSync(lock) && existsSync(join(dir, "Cargo.toml")) && readFileSync(join(dir, "Cargo.toml"), "utf8") === manifest) return false;
  for (const crate of crates) {
    if (crate === undefined) continue;
    for (let directory = join(repoRoot, crate); directory.startsWith(repoRoot) && directory !== repoRoot; directory = dirname(directory)) {
      const source = join(directory, "Cargo.lock");
      if (existsSync(source)) { copyFileSync(source, lock); return true; }
    }
  }
  const root = join(repoRoot, "Cargo.lock");
  if (!existsSync(root)) return false;
  copyFileSync(root, lock);
  return true;
}

/** 🖥️ Materializes a standalone cache-local integration crate that links the adapter and the host support crate by path. */
export function materializeRustHost(repoRoot: string, discovered: DiscoveredCase, role: TestRole, planPath: string, outPath: string): MaterializedHost {
  const dir = hostDirFor(repoRoot, discovered, role, "rust");
  const name = `semio-test-host-${discovered.case.replace(/[^a-z0-9]+/g, "-")}`;
  const adapterAbs = join(repoRoot, discovered.adapters.rust!);
  const referenced = rustIdentifiersOf(rustSourcesBelow(join(repoRoot, discovered.caseDir)));
  const ownerSut = rustSubjectPackage(repoRoot, discovered.owner);
  const sut = ownerSut !== null && rustPackageReferenced(cargoLibraryIdentifier(repoRoot, ownerSut.path, ownerSut.name), referenced) ? ownerSut : null;
  const subjectPackages = ownerSut === null ? [] : subjectHostPackagesFor(loadOracleRegistry(repoRoot), discovered.owner, "rust").filter((entry) => entry.package !== ownerSut.name && rustPackageReferenced(cargoLibraryIdentifier(repoRoot, entry.path, entry.package), referenced));
  const linkedSubject = [...(sut === null ? [] : [sut.name]), ...subjectPackages.map((entry) => entry.package)];
  const declared = contributedOraclePackages(repoRoot, discovered, "rust");
  const merged = new Map<string, OracleHostPackage>();
  const problems = declared.filter((entry) => entry.path === undefined).map((entry) => `${discovered.caseDir}: rust oracle host package ${entry.package} declares no path — a Rust host links contributed crates by path`);
  for (const entry of declared.filter((candidate) => candidate.path !== undefined)) {
    const previous = merged.get(entry.package);
    if (previous === undefined) merged.set(entry.package, entry);
    else if (previous.path !== entry.path) problems.push(`${discovered.caseDir}: rust oracle host package ${entry.package} is contributed from two paths (${previous.path} and ${entry.path})`);
  }
  const oraclePackages = [...merged.values()];
  for (const entry of subjectPackages) if (merged.has(entry.package)) problems.push(`${discovered.caseDir}: rust subject host package ${entry.package} is also contributed as an oracle package`);
  mkdirSync(join(dir, "src"), { recursive: true });
  const manifest = [
      "# 🤖️ Generated by `repo ./📜️script.ts <phase>` — safe to delete, never commit.",
      'cargo-features = ["trim-paths"]',
      "",
      "[workspace]",
      "",
      "[package]",
      `name = "${name}"`,
      'version = "0.0.0"',
      'edition = "2021"',
      "",
      "[[bin]]",
      'name = "host"',
      'path = "src/main.rs"',
      "",
      ...(ownerSut === null ? [] : ["[features]", `sut = [${[...linkedSubject.map((name) => `dep:${name}`), ...subjectPackages.flatMap((entry) => (entry.features ?? []).map((feature) => `${entry.package}/${feature}`))].map((name) => JSON.stringify(name)).join(", ")}]`, ""]),
      "[dependencies]",
      `semio-repo-test-host = { path = ${JSON.stringify(join(repoRoot, REPO_TEST_RUST_PACKAGE_REL))} }`,
      ...oraclePackages.map(
        (entry) => `${entry.package} = { path = ${JSON.stringify(join(repoRoot, entry.path!))} }`,
      ),
      ...(sut === null ? [] : [`${sut.name} = { path = ${JSON.stringify(join(repoRoot, sut.path))}, optional = true }`]),
      ...subjectPackages.map((entry) => `${entry.package} = { path = ${JSON.stringify(join(repoRoot, entry.path))}, optional = true }`),
      "",
    ].join("\n");
  seedRustHostLockV1(repoRoot, dir, manifest, [ownerSut?.path, ...subjectPackages.map((entry) => entry.path), ...oraclePackages.map((entry) => entry.path!), REPO_TEST_RUST_PACKAGE_REL]);
  writeFileSync(join(dir, "Cargo.toml"), manifest);
  writeFileSync(
    join(dir, "src", "main.rs"),
    [
      "// 🤖️ Generated native entrypoint. The adapter below is the committed, taxonomy-named source.",
      `#[path = ${JSON.stringify(adapterAbs)}]`,
      "mod adapter;",
      "",
      "fn main() -> std::process::ExitCode {",
      "    semio_repo_test_host::run_main(adapter::adapter())",
      "}",
      "",
    ].join("\n"),
  );
  return {
    command: "",
    args: ["--plan", planPath, "--out", outPath],
    cwd: repoRoot,
    env: repositoryTestArtifactEnvironmentV1(repoRoot),
    hostDir: dir,
    problems,
    preparation: {
      args: ["build", "--quiet", "--manifest-path", join(dir, "Cargo.toml"), "-p", name, "--bin", "host", "--message-format", "json-render-diagnostics", ...(ownerSut !== null && role === "subject" ? ["--features", "sut"] : [])],
      executableFromStdout: rustHostExecutableFromCargo,
    },
  };
}

/**
 * 🐹️ The repository's Go workspace (`go.work`) as `go work edit -json` reads it: every module path
 * absolute, so a generated host resolves each repository module from disk and never from a proxy.
 * @see https://go.dev/ref/mod#workspaces
 */
export function repositoryGoWorkspace(repoRoot: string): { go: string; uses: string[] } {
  const probe = runProbe("go", ["work", "edit", "-json", join(repoRoot, "go.work")], { cwd: repoRoot, env: repositoryTestArtifactEnvironmentV1(repoRoot), budgetMs: testLevelBudgetMs("quick") });
  if (probe.status !== 0) throw new Error(`go work edit -json failed: ${probe.stderr}`);
  const workspace = JSON.parse(probe.stdout) as { Go: string; Use?: { DiskPath: string }[] };
  return { go: workspace.Go, uses: (workspace.Use ?? []).map((use) => join(repoRoot, use.DiskPath)) };
}

/**
 * ☁️ Materializes a cache-local Go module whose generated entrypoint delegates to the committed adapter.
 * The host joins a generated workspace that uses the repository's own workspace modules, so the
 * adapter's `github.com/usalu/semio/…` and `semio.tech/repo/test` imports resolve locally.
 */
export function materializeGoHost(repoRoot: string, discovered: DiscoveredCase, role: TestRole, planPath: string, outPath: string): MaterializedHost {
  const dir = hostDirFor(repoRoot, discovered, role, "go");
  const adapterAbs = join(repoRoot, discovered.adapters.go!);
  const workspace = repositoryGoWorkspace(repoRoot);
  writeFileSync(join(dir, "go.mod"), ["// 🤖️ Generated — safe to delete, never commit.", "module semio.test/host", "", `go ${workspace.go}`, ""].join("\n"));
  writeFileSync(
    join(dir, "go.work"),
    ["// 🤖️ Generated — safe to delete, never commit.", `go ${workspace.go}`, "", "use (", "\t.", ...workspace.uses.map((use) => `\t${JSON.stringify(use)}`), ")", ""].join("\n"),
  );
  if (existsSync(join(repoRoot, "go.work.sum"))) writeFileSync(join(dir, "go.work.sum"), readFileSync(join(repoRoot, "go.work.sum")));
  writeFileSync(join(dir, "adapter.go"), readFileSync(adapterAbs, "utf8").replace(/^package\s+\w+/m, "package main"));
  writeFileSync(join(dir, "main.go"), ["// 🤖️ Generated native entrypoint.", "package main", "", 'import host "semio.tech/repo/test"', "", "func main() {", "\thost.RunMain(Adapter())", "}", ""].join("\n"));
  const overlay = writeCanonicalGoWorkspaceOverlay(join(dir, "go-overlay.json"), workspace.uses);
  return { command: "go", args: ["run", `-overlay=${overlay}`, ".", "--plan", planPath, "--out", outPath], cwd: dir, env: repositoryTestArtifactEnvironmentV1(repoRoot,{ ...process.env, GOWORK: join(dir, "go.work"), GOFLAGS: "" }), hostDir: dir, problems: [] };
}

/** 🐍️ The interpreter oracle hosts are provisioned from: `SEMIO_PYTHON`, else the interpreter of the locked workspace
 * environment `repo dependencies ensure` synchronizes (the only one guaranteed to satisfy `pyproject.toml`'s
 * `requires-python` and the locked oracle libraries). A checkout that declares that environment but has not synchronized it
 * since its manifest or lock changed has NO oracle interpreter: falling back to the system `python3` would silently drop every oracle
 * result, so it throws; only a checkout without a locked environment uses the `python3` on `PATH`. */
export function oracleHostPython(repoRoot: string): string {
  const interpreter = process.env.SEMIO_PYTHON || provisionedPythonV1(repoRoot, "workspace", false);
  if (interpreter) return interpreter;
  if (pythonEnvironmentMissingV1(repoRoot)) throw new Error("the locked Python environment of pyproject.toml and uv.lock is not synchronized: run `repo dependencies ensure` (or set SEMIO_PYTHON) so the oracle host uses the locked libraries instead of the system python3");
  return "python3";
}

/**
 * 📍️ The site directories an interpreter imports its installed distributions from (`purelib`, then
 * `platlib` when it differs), as the interpreter itself reports them, or `null` when it cannot say.
 * @see https://docs.python.org/3/library/sysconfig.html#installation-paths
 */
export function pythonSiteDirectories(repoRoot: string, interpreter: string): string[] | null {
  const probe = runProbe(interpreter, ["-c", "import json, sysconfig; paths = sysconfig.get_paths(); print(json.dumps(list(dict.fromkeys([paths['purelib'], paths['platlib']]))))"], { cwd: repoRoot, env: repositoryTestArtifactEnvironmentV1(repoRoot), budgetMs: testLevelBudgetMs("quick") });
  if ((probe.status ?? 1) !== 0) return null;
  const sites = JSON.parse(probe.stdout.trim()) as unknown;
  return Array.isArray(sites) && sites.length > 0 && sites.every((site) => typeof site === "string") ? (sites as string[]) : null;
}

/**
 * 🧮️ The one pip invocation that installs every missing requirement together, with every declared requirement as a
 * constraint: the resolver reconciles exact pins with the transitive needs of the others in a single pass, and a
 * dependency pulled in for one package can never replace the pinned release of another (installing them one by one
 * left two releases of the same distribution in one environment).
 * @see https://pip.pypa.io/en/stable/user_guide/#constraints-files
 */
export function pythonInstallPlan(missing: readonly string[], declared: readonly string[], constraintsPath: string): { arguments: string[]; constraints: string } {
  return {
    arguments: ["-m", "pip", "install", "--disable-pip-version-check", "--ignore-installed", "--constraint", constraintsPath, ...missing],
    constraints: `${[...declared].sort().join("\n")}\n`,
  };
}

/** 🔖️ The pip requirement one declared distribution installs as: a bare version is an exact pin, a range stays a range. */
export function pythonRequirement(entry: Pick<OracleHostPackage, "package" | "version">): string {
  return entry.version === undefined ? entry.package : `${entry.package}${/^\d/.test(entry.version) ? "==" : ""}${entry.version}`;
}

/** 🔢️ Whether an installed release satisfies a declared pin: exact string equality for a bare version, numeric segment order for `>=`, `>`, `<=`, `<`, `==`, `~=` and `!=`. */
export function pythonVersionSatisfies(actual: string, pin: string | undefined): boolean {
  if (pin === undefined) return true;
  if (/^\d/.test(pin)) return actual === pin;
  const [, operator, wanted] = /^([<>=!~]=?)\s*(.+)$/.exec(pin) ?? [];
  if (operator === undefined || wanted === undefined) return true;
  const segments = (version: string): number[] => version.split(".").map((part) => Number.parseInt(part, 10)).filter((part) => !Number.isNaN(part));
  const left = segments(actual);
  const right = segments(wanted);
  const order = (() => {
    for (let index = 0; index < Math.max(left.length, right.length); index += 1) {
      const difference = (left[index] ?? 0) - (right[index] ?? 0);
      if (difference !== 0) return Math.sign(difference);
    }
    return 0;
  })();
  switch (operator) {
    case ">=": return order >= 0;
    case ">": return order > 0;
    case "<=": return order <= 0;
    case "<": return order < 0;
    case "==": return order === 0;
    case "!=": return order !== 0;
    case "~=": return order >= 0 && right.slice(0, -1).every((part, index) => left[index] === part);
    default: return true;
  }
}

/**
 * 🔒️ Takes an exclusive, cross-process build lock as a directory that records its owner process, waiting for a live
 * owner and reclaiming the lock of a dead one, and returns the release. Directory creation is atomic on every platform.
 * @see https://nodejs.org/api/fs.html#fsmkdirsyncpath-options
 */
export function lockDirectory(lock: string, waitMs = 1_800_000): () => void {
  const pause = new Int32Array(new SharedArrayBuffer(4));
  const alive = (pid: number): boolean => { try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; } };
  mkdirSync(join(lock, ".."), { recursive: true });
  for (const deadline = Date.now() + waitMs; ; Atomics.wait(pause, 0, 0, 200)) {
    try {
      mkdirSync(lock);
      writeFileSync(join(lock, "pid"), String(process.pid));
      return () => rmSync(lock, { recursive: true, force: true });
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
    const owner = Number.parseInt(((): string => { try { return readFileSync(join(lock, "pid"), "utf8"); } catch { return ""; } })(), 10);
    const orphaned = !Number.isInteger(owner) && Date.now() - (((): number => { try { return statSync(lock).mtimeMs; } catch { return Date.now(); } })()) > 60_000;
    if ((Number.isInteger(owner) && !alive(owner)) || orphaned) rmSync(lock, { recursive: true, force: true });
    else if (Date.now() > deadline) throw new Error(`timed out waiting for the build lock ${lock} held by pid ${owner}`);
  }
}

/**
 * 🫙️ The cache-local interpreter the Python host runs under, carrying exactly the external
 * distributions the owners' registered oracles declare (plus any explicit host-only package).
 *
 * A virtual environment, never the system interpreter: a test host may not mutate the machine it
 * runs on. Every distribution the base interpreter already provides is REUSED rather than
 * downloaded, which is what keeps a zero-touch checkout working offline: the environment's own site
 * directory carries `semio-base-interpreter.pth`, which adds the base interpreter's site directories
 * (with their own `.pth` files) behind the environment's. `--system-site-packages` cannot do this —
 * when the base is itself a virtual environment (the locked workspace environment) it exposes the base's
 * BASE installation and hides every package of that environment. Anything still missing — or provided by
 * the base but not importable at the declared version, like a platform-less wheel — is installed INTO
 * the environment with `--ignore-installed` (so the base's copy cannot satisfy pip's own check),
 * where it stays isolated and shadows the base. The environment is content-addressed by the base and
 * the declared package set and lives in the dependencies partition beside the locked environments,
 * with one pip cache shared by every build (`pythonOracleEnvironmentV1`): it is built once under an
 * exclusive build lock and reused by every run, agent and case that declares the same set, and a
 * changed declaration addresses a new environment. A run's own evidence never holds either.
 * @see https://docs.python.org/3/library/site.html
 */
export function provisionPythonInterpreter(repoRoot: string, base: string, declared: readonly OracleHostPackage[]): { interpreter: string; problems: string[] } {
  const external = declared.filter((entry) => entry.path === undefined);
  if (external.length === 0) return { interpreter: base, problems: [] };
  const specs = [...external]
    .map((entry) => ({ spec: pythonRequirement(entry), module: oracleHostModule(entry), package: entry.package, version: entry.version }))
    .sort((a, b) => a.spec.localeCompare(b.spec));
  const signature = specs.map((entry) => entry.spec).join(" ");
  const plan = pythonOracleEnvironmentV1(toolchainRootsV1(repoRoot), base, specs.map((entry) => entry.spec));
  const dir = plan.directory;
  const environment = (): NodeJS.ProcessEnv => ({ ...repositoryTestArtifactEnvironmentV1(repoRoot), PIP_CACHE_DIR: plan.cache });
  const interpreter = join(dir, process.platform === "win32" ? "Scripts" : "bin", process.platform === "win32" ? "python.exe" : "python3");
  const stampPath = join(dir, "🧾️packages.json");
  const stamp = existsSync(stampPath) ? (JSON.parse(readFileSync(stampPath, "utf8")) as { signature?: string; baseSites?: string[] }) : null;
  if (stamp?.signature === signature && Array.isArray(stamp.baseSites) && existsSync(interpreter)) return { interpreter, problems: [] };

  const problems: string[] = [];
  mkdirSync(plan.cache, { recursive: true });
  const unlock = lockDirectory(`${dir}.lock`);
  try {
  const built = existsSync(stampPath) ? (JSON.parse(readFileSync(stampPath, "utf8")) as { signature?: string; baseSites?: string[] }) : null;
  if (built?.signature === signature && Array.isArray(built.baseSites) && existsSync(interpreter)) return { interpreter, problems };
  const shown = relative(repoRoot, dir).split(sep).join("/");
  rmSync(dir, { recursive: true, force: true });
  {
    const created = runProbe(base, ["-m", "venv", dir], { cwd: repoRoot, env: environment(), budgetMs: testLevelBudgetMs("long") });
    if ((created.status ?? 1) !== 0 || !existsSync(interpreter)) {
      problems.push(`python oracle host: cannot create the cache-local environment at ${shown} with \`${base} -m venv\` — ${created.stderr.trim() || `exit ${created.status}`}`);
      return { interpreter: base, problems };
    }
  }
  const baseSites = pythonSiteDirectories(repoRoot, base);
  const ownSites = pythonSiteDirectories(repoRoot, interpreter);
  if (baseSites === null || ownSites === null) {
    problems.push(`python oracle host: cannot read the site directories of ${baseSites === null ? `the base interpreter ${base}` : `the cache-local environment at ${shown}`}`);
    return { interpreter: base, problems };
  }
  writeFileSync(join(ownSites[0]!, "semio-base-interpreter.pth"), baseSites.map((site) => `import site; site.addsitedir(${JSON.stringify(site)})\n`).join(""));
  const present = (entry: { spec: string; module: string; package: string; version?: string }): boolean => {
    const probe = runProbe(interpreter, ["-c", `import ${entry.module}, importlib.metadata as meta; print(meta.version(${JSON.stringify(entry.package)}))`], { cwd: repoRoot, env: environment(), budgetMs: testLevelBudgetMs("quick") });
    return (probe.status ?? 1) === 0 && pythonVersionSatisfies(probe.stdout.trim(), entry.version);
  };
  const missing = specs.filter((entry) => !present(entry));
  if (missing.length > 0) {
    const constraints = join(dir, "🧾️constraints.txt");
    const plan = pythonInstallPlan(missing.map((entry) => entry.spec), specs.map((entry) => entry.spec), constraints);
    writeFileSync(constraints, plan.constraints);
    const installed = runProbe(interpreter, plan.arguments, { cwd: repoRoot, env: environment(), budgetMs: testLevelBudgetMs("exhaustive") });
    if ((installed.status ?? 1) !== 0) problems.push(`python oracle host: ${missing.map((entry) => entry.spec).join(" ")} are neither importable nor installable into ${shown} — ${installed.stderr.trim().split("\n").slice(-3).join(" ") || `pip exited ${installed.status}`}`);
    else for (const entry of missing) if (!present(entry)) problems.push(`python oracle host: ${entry.spec} installed but \`import ${entry.module}\` at that version still fails — declare the import name with "module" if it differs from the distribution name`);
  }
  if (problems.length === 0) {
    writeFileSync(stampPath, `${JSON.stringify({ interpreter: base, signature, baseSites, packages: specs }, null, 2)}\n`);
  }
  return { interpreter, problems };
  } finally {
    unlock();
  }
}

/** 🧭️ Projects the explicit Python host protocol, preserving manifest order for local source roots. */
export function pythonHostArguments(hostPath: string, planPath: string, outPath: string, adapterPath: string, localPaths: readonly string[]): string[] {
  return [hostPath, ...localPaths.flatMap((path) => ["--local-source", path]), "--plan", planPath, "--out", outPath, "--adapter", adapterPath];
}

/** ▶️ Runs the committed adapter through the owned Python host — never through the compose-scoped root discovery config. */
export function materializePythonHost(repoRoot: string, discovered: DiscoveredCase, role: TestRole, planPath: string, outPath: string): MaterializedHost {
  const dir = hostDirFor(repoRoot, discovered, role, "python");
  const declared = contributedOraclePackages(repoRoot, discovered, "python");
  const base = ((): string | Error => { try { return oracleHostPython(repoRoot); } catch (error) { return error as Error; } })();
  const { interpreter, problems } = base instanceof Error ? { interpreter: "python3", problems: [`python oracle host: ${base.message}`] } : provisionPythonInterpreter(repoRoot, base, declared);
  const localPaths = declared.filter((entry) => entry.path !== undefined).map((entry) => join(repoRoot, entry.path!));
  return {
    command: interpreter,
    args: pythonHostArguments(join(repoRoot, REPO_TEST_PYTHON_HOST_REL, "🐍️.py"), planPath, outPath, join(repoRoot, discovered.adapters.python!), localPaths),
    cwd: repoRoot,
    env: {
      ...process.env,
      PYTHONDONTWRITEBYTECODE: "1",
      PYTHONPYCACHEPREFIX: join(agentCacheRoot(repoRoot), "pycache"),
      ...(localPaths.length > 0 ? { PYTHONPATH: [...localPaths, process.env.PYTHONPATH ?? ""].filter((value) => value !== "").join(delimiter) } : {}),
    },
    hostDir: dir,
    problems,
  };
}

/**
 * 🟦️ Runs the committed adapter through the owned TypeScript host. Nothing is generated: bun resolves
 * a bare specifier by walking up from the repository root, so a declared npm package is RESOLVED
 * from the checkout's existing `node_modules` rather than installed into a private tree — one
 * install, one lockfile, one version of every library in the repository. What this does add is the
 * check that the declaration is true: an unresolvable package is reported here instead of surfacing
 * as an adapter import error with no mention of the manifest that promised it.
 */
export function materializeTypescriptHost(repoRoot: string, discovered: DiscoveredCase, planPath: string, outPath: string): MaterializedHost {
  const problems = contributedOraclePackages(repoRoot, discovered, "typescript")
    .filter((entry) => entry.path === undefined && !resolvesFromRepoRoot(repoRoot, entry.package))
    .map((entry) => `${discovered.caseDir}: declared typescript oracle package ${entry.package} does not resolve from the repository's node_modules — add it to the root manifest and install it`);
  return {
    command: runtimeCommandNameV1(),
    args: [join(repoRoot, REPO_TEST_DOMAIN_REL, "🖥️host", "🟦️.ts"), "--plan", planPath, "--out", outPath, "--adapter", join(repoRoot, discovered.adapters.typescript!)],
    cwd: repoRoot,
    env: repositoryTestArtifactEnvironmentV1(repoRoot),
    hostDir: null,
    problems,
  };
}

/** 🦑️ Whether a bare specifier resolves from the repository root — the same lookup the host will do. */
export function resolvesFromRepoRoot(repoRoot: string, specifier: string): boolean {
  try {
    createRequire(join(repoRoot, "package.json")).resolve(specifier);
    return true;
  } catch {
    return existsSync(join(repoRoot, "node_modules", ...specifier.split("/"), "package.json"));
  }
}

/** 🔷️ Materializes a cache-local .NET test project that links the committed adapter and the host support project. */
export function materializeDotnetHost(repoRoot: string, discovered: DiscoveredCase, role: TestRole, planPath: string, outPath: string): MaterializedHost {
  const dir = hostDirFor(repoRoot, discovered, role, "dotnet");
  const adapterAbs = join(repoRoot, discovered.adapters.dotnet!);
  writeFileSync(
    join(dir, "host.csproj"),
    [
      "<!-- 🤖️ Generated — safe to delete, never commit. -->",
      '<Project Sdk="Microsoft.NET.Sdk">',
      "  <PropertyGroup>",
      "    <OutputType>Exe</OutputType>",
      "    <TargetFramework>net8.0</TargetFramework>",
      "    <Nullable>enable</Nullable>",
      "    <ImplicitUsings>enable</ImplicitUsings>",
      "    <LangVersion>latest</LangVersion>",
      "    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>",
      "    <AssemblyName>host</AssemblyName>",
      "    <RootNamespace>Semio.Repo.Test.Host</RootNamespace>",
      "  </PropertyGroup>",
      "  <ItemGroup>",
      `    <Compile Include="${adapterAbs}" />`,
      '    <Compile Include="Program.cs" />',
      `    <ProjectReference Include="${join(repoRoot, REPO_TEST_DOTNET_PACKAGE_REL, "🧪️Semio.Repo.Test.csproj")}" />`,
      "  </ItemGroup>",
      "</Project>",
      "",
    ].join("\n"),
  );
  writeFileSync(
    join(dir, "Program.cs"),
    ["// 🤖️ Generated native entrypoint.", "using Semio.Repo.Test;", "", "internal static class GeneratedHost", "{", "    private static int Main(string[] args) => TestHost.RunMain(Adapter.Create(), args);", "}", ""].join("\n"),
  );
  return {
    command: "dotnet",
    args: ["run", "--project", join(dir, "host.csproj"), "--", "--plan", planPath, "--out", outPath],
    cwd: dir,
    env: repositoryTestArtifactEnvironmentV1(repoRoot,{ ...process.env, DOTNET_CLI_TELEMETRY_OPTOUT: "1", DOTNET_NOLOGO: "1" }),
    hostDir: dir,
    problems: [],
  };
}

/** 🏗️ Resolves the launch recipe for one implementation, materializing a cache-local entrypoint when the native framework needs one. */
export function materializeHost(repoRoot: string, discovered: DiscoveredCase, role: TestRole, implementation: Implementation, planPath: string, outPath: string): MaterializedHost {
  switch (implementation) {
    case "typescript":
      return materializeTypescriptHost(repoRoot, discovered, planPath, outPath);
    case "rust":
      return materializeRustHost(repoRoot, discovered, role, planPath, outPath);
    case "go":
      return materializeGoHost(repoRoot, discovered, role, planPath, outPath);
    case "python":
      return materializePythonHost(repoRoot, discovered, role, planPath, outPath);
    case "dotnet":
      return materializeDotnetHost(repoRoot, discovered, role, planPath, outPath);
  }
}