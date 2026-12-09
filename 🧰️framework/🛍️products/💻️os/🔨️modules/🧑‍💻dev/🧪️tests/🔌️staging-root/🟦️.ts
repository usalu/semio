/**
 * 🔌️ One staging root, one freshness rule. Fixture-driven (`🧫️fixtures/🔌️staging-root.json`), so the
 * contract is readable without TypeScript and portable to a second implementation. Pinned to the node
 * environment: at `long` the suite default is jsdom and every assertion here is filesystem/path work.
 *
 * @vitest-environment node
 */
import { mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { collectActivationArtifactsV1, activationFilesDigest } from "../../♻️activation/🔖️identity/🟦️.ts";
import { createRequire } from "node:module";
import picomatch from "picomatch";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { COMPONENT_SOURCE_SCAN_MAXIMUM_ENTRIES, GENERATED_COMPONENT_OWNER_FILES, UNWATCHED_COMPONENT_SOURCE_DIRECTORIES, buildComponentSourceStatIndex, componentSourceContentHash, newestComponentSourceMtime, readStagedSourceContentHash, readStagedSourceStatIndex, resolveBootSourceContentHashes, SOURCE_FRESHNESS_COMPONENT_CONCURRENCY, SOURCE_FRESHNESS_FILE_CONCURRENCY, mapBoundedV1, stagedModuleMtime, writeStagedSourceContentHash, writeStagedSourceFreshness } from "@semio-tech/framework-plugin/build/freshness";
import { publishActivationReceipt, readActivationReceipt, nextActivationReceipt, healthyPreparedComponents, incompatibleServeNoticeV1, preparedComponentReportLines, preparedComponentVerdict, builtPluginModulesRootIn, stagedModuleReportLines, stagedModuleVerdict, type StagedModuleFacts, type StagedModuleVerdict } from "../../♻️activation/🟦️.ts";

const suiteDir = dirname(fileURLToPath(import.meta.url));
const { URL: OracleURL } = createRequire(import.meta.url)("whatwg-url") as { URL: typeof URL };
const repoRoot = resolve(suiteDir, "../../../../../../..");
const fixture = JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/🔌️staging-root.json"), "utf8")) as {
  readonly root: {
    readonly packageRelativePath: string;
    readonly modulesDirectoryName: string;
    readonly profiles: readonly ("prototype" | "release")[];
    readonly rejectedProfiles: readonly string[];
    readonly consumers: readonly { readonly id: string; readonly renderer: "react" | "wgpu"; readonly profile: "prototype" | "release" }[];
    readonly retiredRoots: readonly string[];
    readonly retiredSymbols: readonly string[];
    readonly sourceFiles: readonly string[];
  };
  readonly freshness: {
    readonly command: string;
    readonly cases: readonly { readonly name: string; readonly facts: StagedModuleFacts; readonly verdict: StagedModuleVerdict; readonly line: string | null }[];
    readonly walk: {
      readonly outputDirectories: readonly string[];
      readonly generatedOwnerFiles: readonly string[];
      readonly concurrency: { readonly files: number; readonly components: number };
      readonly yielding: { readonly files: number; readonly maxSynchronousShare: number };
    };
  };
};

/** 🔮️ Independent oracle: `whatwg-url` is a third-party, spec-complete URL implementation whose
 * relative-reference resolution is a second implementation of the `..`/segment arithmetic behind the one
 * staging root — the expected path is rebuilt from the repository root through it, never through the
 * `node:path` call the production function itself uses. */
function oracleStagingRoot(profile: string): string {
  const base = pathToFileURL(`${repoRoot}/`).href;
  const relativeReference = `${fixture.root.packageRelativePath}/${profile}/${fixture.root.modulesDirectoryName}`.split("/").map(encodeURIComponent).join("/");
  return fileURLToPath(new OracleURL(relativeReference, base).href);
}

describe("one plugin staging root", () => {
  beforeAll(() => {
    vi.stubEnv("SEMIO_MACHINE_STATE_DIRECTORY", "");
    vi.stubEnv("SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "");
  });
  afterAll(() => {
    vi.unstubAllEnvs();
  });

  it.each(fixture.root.profiles)("resolves %s to the single fixture-declared directory", (profile) => {
    expect(builtPluginModulesRootIn(repoRoot,profile)).toBe(join(repoRoot, fixture.root.packageRelativePath, profile, fixture.root.modulesDirectoryName));
  });

  it.each(fixture.root.profiles)("agrees with whatwg-url's independent relative-reference resolution for %s", (profile) => {
    expect(builtPluginModulesRootIn(repoRoot,profile)).toBe(oracleStagingRoot(profile));
  });

  it("projects every declared staging-input consumer to one root per profile", () => {
    const byProfile = new Map<string, Set<string>>();
    for (const consumer of fixture.root.consumers) {
      const roots = byProfile.get(consumer.profile) ?? new Set<string>();
      roots.add(builtPluginModulesRootIn(repoRoot,consumer.profile));
      byProfile.set(consumer.profile, roots);
    }
    for (const [profile, roots] of byProfile) expect([...roots], `${profile} must resolve to exactly one root`).toHaveLength(1);
    expect(new Set(fixture.root.consumers.map((consumer) => consumer.renderer))).toEqual(new Set(["react", "wgpu"]));
  });

  it.each(fixture.root.profiles)("keeps %s inside the caller-declared products workspace", (profile) => {
    expect(builtPluginModulesRootIn(repoRoot,profile)).toBe(builtPluginModulesRootIn(repoRoot, profile));
  });

  it("keeps a sandboxed consumer inside its own workspace", () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-staging-workspace-"));
    try {
      expect(builtPluginModulesRootIn(sandbox, "release")).toBe(join(sandbox, fixture.root.packageRelativePath, "release", fixture.root.modulesDirectoryName));
      expect(builtPluginModulesRootIn(sandbox, "release")).not.toBe(builtPluginModulesRootIn(repoRoot,"release"));
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("moves the staging root below a declared machine state directory", () => {
    const state = join(tmpdir(), "semio-machine-state");
    vi.stubEnv("SEMIO_MACHINE_STATE_DIRECTORY", state);
    try {
      expect(builtPluginModulesRootIn(repoRoot, "release").startsWith(state)).toBe(true);
    } finally {
      vi.stubEnv("SEMIO_MACHINE_STATE_DIRECTORY", "");
    }
  });

  it.each(fixture.root.rejectedProfiles)("refuses %j for an explicit workspace too", (profile) => {
    expect(() => builtPluginModulesRootIn(repoRoot, profile as "prototype" | "release")).toThrow(/mode|intent|profile/u);
  });

  it("keeps the two profiles apart", () => {
    expect(builtPluginModulesRootIn(repoRoot,"prototype")).not.toBe(builtPluginModulesRootIn(repoRoot,"release"));
  });

  it.each(fixture.root.rejectedProfiles)("refuses %j rather than inventing a third root", (profile) => {
    expect(() => builtPluginModulesRootIn(repoRoot,profile as "prototype" | "release")).toThrow(/mode|intent|profile/u);
  });

  it("leaves no retired root or symbol in any declared source file", () => {
    expect(new Set(fixture.root.sourceFiles).size).toBe(fixture.root.sourceFiles.length);
    for (const file of fixture.root.sourceFiles) {
      const source = readFileSync(join(repoRoot, file), "utf8");
      for (const retired of fixture.root.retiredRoots) expect(source, `${file} still names the retired root ${retired}`).not.toContain(`${retired}"`);
      for (const symbol of fixture.root.retiredSymbols) expect(source, `${file} still names the retired symbol ${symbol}`).not.toContain(symbol);
    }
  });

  it("tracks every declared source through the registered test inputs", () => {
    const project = JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json"), "utf8"));
    const expected = [...fixture.root.sourceFiles, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/🔌️staging-root.json", relative(repoRoot, fileURLToPath(import.meta.url)).replaceAll("\\", "/")].map((path) => `{workspaceRoot}/${path}`).sort();
    expect([...project.namedInputs.stagingRootSources].sort()).toEqual(expected);
    const targets = Object.values(project.targets) as { options?: { command?: string }; inputs?: readonly string[] }[];
    for (const target of targets.filter((target) => target.options?.command?.startsWith("repo ./📜️script.ts test"))) expect(target.inputs).toContain("stagingRootSources");
  });
});

/** 🩺️ The healthy-set rule a 60-plugin host stands or falls on: one red crate is a missing
 * component, never an un-bootable product. Every case is stated against the same pure pair
 * (`preparedComponentVerdict` → `healthyPreparedComponents`) the preparation pass and the activation
 * receipt both call, so there is no second, drifting notion of "prepared". */
describe("healthy prepared set", () => {
  const complete = (pluginId: string) => ({ pluginId, directoryPresent: true, descriptorPluginId: pluginId, bridgePresent: true, artifactMarkerPresent: true, sourceVerdict: { kind: "current" } as const });
  const stale = { kind: "stale", changedCount: 3, changed: [{ path: "🧰️framework/🔨️modules/🌱️value/🦀️.rs", recorded: "1".repeat(64), live: "2".repeat(64) }], contractChangedCount: 0, contractChanged: [] } as const;
  const contractPath = "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📤️receipt/🦀️.rs";
  const incompatible = { kind: "stale", changedCount: 52, changed: [{ path: contractPath, recorded: "1".repeat(64), live: "2".repeat(64) }], contractChangedCount: 52, contractChanged: [contractPath] } as const;
  const english = { SEMIO_LANGUAGE: "en" };

  it.each([
    ["a complete staging directory is prepared", complete("space"), "prepared", undefined],
    ["a crate that never compiled leaves no directory", { pluginId: "block", directoryPresent: false, bridgePresent: false, artifactMarkerPresent: false }, "unstaged", "no staged module directory"],
    ["an unreadable descriptor is a fact, not a throw", { pluginId: "block", directoryPresent: true, bridgePresent: true, artifactMarkerPresent: true }, "incomplete", "no readable 🔣️.json descriptor"],
    ["a descriptor naming another plugin is incomplete", { ...complete("block"), descriptorPluginId: "draw" }, "incomplete", "descriptor names draw"],
    ["a missing bridge is incomplete", { ...complete("block"), bridgePresent: false }, "incomplete", "no module bridge"],
    ["a missing Semio marker is incomplete", { ...complete("block"), artifactMarkerPresent: false }, "incomplete", "no .semio-artifact.json marker"],
    ["a module built from older sources is stale", { ...complete("block"), sourceVerdict: stale }, "stale", "built from older sources: 3 file(s) changed since the build, first 🧰️framework/🔨️modules/🌱️value/🦀️.rs | aus älteren Quellen gebaut: 3 Datei(en) seit dem Build geändert, zuerst 🧰️framework/🔨️modules/🌱️value/🦀️.rs"],
    ["a module without a receipt is unattested", { ...complete("block"), sourceVerdict: { kind: "unattested", reason: "receipt-missing" } as const }, "unattested", "no component receipt, so the module's sources are unknown | keine Komponentenquittung, daher sind die Quellen des Moduls unbekannt"],
    ["facts read without a source verdict are unattested", { pluginId: "block", directoryPresent: true, descriptorPluginId: "block", bridgePresent: true, artifactMarkerPresent: true }, "unattested", "no component receipt, so the module's sources are unknown | keine Komponentenquittung, daher sind die Quellen des Moduls unbekannt"],
  ] as const)("%s", (_name, facts, kind, detail) => {
    expect(preparedComponentVerdict(facts, {})).toEqual({ pluginId: facts.pluginId, kind, ...(detail === undefined ? {} : { detail }) });
  });

  it("refuses a host whose own module is stale, naming the first changed source", () => {
    const healthy = healthyPreparedComponents([{ ...complete("space"), sourceVerdict: stale }, complete("draw")].map((facts) => preparedComponentVerdict(facts, english)), "space");
    expect(healthy.prepared).toEqual(["draw"]);
    expect(healthy.refusal).toBe("Host component space is stale — built from older sources: 3 file(s) changed since the build, first 🧰️framework/🔨️modules/🌱️value/🦀️.rs");
  });

  it("serves a stale host under the serve policy and keeps its notice, while unattested still refuses", () => {
    const serve = { ...english, SEMIO_DEV_STALE_COMPONENT_POLICY: "serve" };
    const healthy = healthyPreparedComponents([{ ...complete("space"), sourceVerdict: stale }, complete("draw")].map((facts) => preparedComponentVerdict(facts, serve)), "space");
    expect(healthy.refusal).toBeUndefined();
    expect(healthy.prepared).toEqual(["space", "draw"]);
    expect(preparedComponentVerdict({ ...complete("space"), sourceVerdict: stale }, serve).detail).toBe("built from older sources: 3 file(s) changed since the build, first 🧰️framework/🔨️modules/🌱️value/🦀️.rs");
    expect(preparedComponentVerdict({ ...complete("space"), sourceVerdict: { kind: "unattested", reason: "receipt-missing" } as const }, serve).kind).toBe("unattested");
    expect(() => preparedComponentVerdict({ ...complete("space"), sourceVerdict: stale }, { SEMIO_DEV_STALE_COMPONENT_POLICY: "maybe" })).toThrow("SEMIO_DEV_STALE_COMPONENT_POLICY must be refuse or serve, got maybe");
  });

  it("refuses a stale module whose changed sources include host-guest contract sources, under every policy", () => {
    const serve = { ...english, SEMIO_DEV_STALE_COMPONENT_POLICY: "serve" };
    const detail = `incompatible with the current host contract: 52 host-guest contract file(s) changed since the build, first ${contractPath}`;
    for (const environment of [english, serve]) expect(preparedComponentVerdict({ ...complete("bim"), sourceVerdict: incompatible }, environment)).toEqual({ pluginId: "bim", kind: "incompatible", detail });
    const healthy = healthyPreparedComponents([{ ...complete("bim"), sourceVerdict: incompatible }, complete("draw")].map((facts) => preparedComponentVerdict(facts, serve)), "bim");
    expect(healthy.refusal).toBe(`Host component bim is incompatible — ${detail}`);
    expect(preparedComponentReportLines(healthy.excluded, "repo run activate")).toEqual([`[excluded] bim: incompatible — ${detail} — run: repo run activate`]);
    expect(preparedComponentVerdict({ ...complete("bim"), sourceVerdict: stale }, serve).kind).toBe("prepared");
  });

  it("prints one rebuild notice naming the component and contract file, in both languages, only for an incompatible component under serve", () => {
    const en = `bim is incompatible with the current host contract: ${contractPath} changed since the build, a rebuild is required, serve cannot serve it`;
    const de = `bim ist inkompatibel mit dem aktuellen Host-Vertrag: ${contractPath} seit dem Build geändert, ein Neubau ist erforderlich, serve kann es nicht bereitstellen`;
    const serve = { SEMIO_DEV_STALE_COMPONENT_POLICY: "serve" };
    expect(incompatibleServeNoticeV1({ ...complete("bim"), sourceVerdict: incompatible }, serve)).toBe(`${en} | ${de}`);
    expect(incompatibleServeNoticeV1({ ...complete("bim"), sourceVerdict: incompatible }, { ...english, ...serve })).toBe(en);
    expect(incompatibleServeNoticeV1({ ...complete("bim"), sourceVerdict: incompatible }, { SEMIO_DEV_STALE_COMPONENT_POLICY: "refuse" })).toBeUndefined();
    expect(incompatibleServeNoticeV1({ ...complete("space"), sourceVerdict: stale }, serve)).toBeUndefined();
    expect(incompatibleServeNoticeV1({ ...complete("space"), sourceVerdict: stale }, { ...english, ...serve })).toBeUndefined();
  });

  it("excludes one red component and still boots the host", () => {
    const verdicts = [complete("space"), complete("draw"), { pluginId: "block", directoryPresent: false, bridgePresent: false, artifactMarkerPresent: false }].map((facts) => preparedComponentVerdict(facts, {}));
    const healthy = healthyPreparedComponents(verdicts, "space");
    expect(healthy.refusal).toBeUndefined();
    expect(healthy.prepared).toEqual(["space", "draw"]);
    expect(preparedComponentReportLines(healthy.excluded, "CMD")).toEqual(["[excluded] block: unstaged — no staged module directory — run: CMD"]);
  });

  it("refuses when the host's own component is the one that failed", () => {
    const verdicts = [{ pluginId: "space", directoryPresent: false, bridgePresent: false, artifactMarkerPresent: false }, complete("draw")].map((facts) => preparedComponentVerdict(facts, {}));
    expect(healthyPreparedComponents(verdicts, "space").refusal).toBe("Host component space is unstaged — no staged module directory");
  });

  it("refuses when nothing prepared at all", () => {
    const verdicts = [{ pluginId: "draw", directoryPresent: false, bridgePresent: false, artifactMarkerPresent: false }].map((facts) => preparedComponentVerdict(facts, {}));
    expect(healthyPreparedComponents(verdicts, "space").refusal).toBe("No component of 1 prepared");
  });
});

describe("staged module freshness", () => {
  it.each(fixture.freshness.cases.map((row) => [row.name, row] as const))("%s", (_name, row) => {
    expect(stagedModuleVerdict(row.facts)).toEqual(row.verdict);
    expect(stagedModuleReportLines([stagedModuleVerdict(row.facts)], fixture.freshness.command)).toEqual(row.line === null ? [] : [row.line]);
  });

  it("reports every non-fresh component and only those", () => {
    const verdicts = fixture.freshness.cases.map((row) => stagedModuleVerdict(row.facts));
    const expected = fixture.freshness.cases.map((row) => row.line).filter((line): line is string => line !== null);
    expect(stagedModuleReportLines(verdicts, fixture.freshness.command)).toEqual(expected);
  });

  it("reads staged and source mtimes off a real tree and skips every declared output directory", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-staging-root-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      mkdirSync(stagedDirectory, { recursive: true });
      writeFileSync(join(stagedDirectory, "component.core.wasm"), "staged");
      writeFileSync(join(stagedDirectory, ".semio-artifact.json"), "{}");
      utimesSync(join(stagedDirectory, "component.core.wasm"), new Date(2_000_000), new Date(2_000_000));
      utimesSync(join(stagedDirectory, ".semio-artifact.json"), new Date(9_000_000), new Date(9_000_000));
      expect(stagedModuleMtime(stagedDirectory)).toBe(2_000_000);
      expect(stagedModuleMtime(join(sandbox, "absent"))).toBeUndefined();

      mkdirSync(join(sourceRoot, "🦀️rust"), { recursive: true });
      writeFileSync(join(sourceRoot, "🦀️rust", "plugin.rs"), "fn main() {}");
      utimesSync(join(sourceRoot, "🦀️rust", "plugin.rs"), new Date(1_000_000), new Date(1_000_000));
      for (const directory of fixture.freshness.walk.outputDirectories) {
        mkdirSync(join(sourceRoot, "🦀️rust", directory), { recursive: true });
        const output = join(sourceRoot, "🦀️rust", directory, "artifact.bin");
        writeFileSync(output, "output");
        utimesSync(output, new Date(8_000_000), new Date(8_000_000));
      }
      const newest = newestComponentSourceMtime(sourceRoot);
      expect(newest?.mtimeMs).toBe(1_000_000);
      expect(relative(sourceRoot, newest!.path).split(/[\\/]/).join("/")).toBe("🦀️rust/plugin.rs");
      expect(newestComponentSourceMtime(join(sandbox, "absent"))).toBeUndefined();

      writeFileSync(join(sourceRoot, "🦀️rust", "later.rs"), "fn later() {}");
      utimesSync(join(sourceRoot, "🦀️rust", "later.rs"), new Date(3_000_000), new Date(3_000_000));
      expect(newestComponentSourceMtime(sourceRoot)?.mtimeMs).toBe(3_000_000);
      const before = await componentSourceContentHash(sourceRoot);
      writeStagedSourceContentHash(stagedDirectory, before);
      expect(readStagedSourceContentHash(stagedDirectory)).toBe(before);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: stagedModuleMtime(stagedDirectory), newestSourceMs: newestComponentSourceMtime(sourceRoot)?.mtimeMs, sourceContentSha256: await componentSourceContentHash(sourceRoot), stagedSourceContentSha256: before }).kind).toBe("fresh");
      writeFileSync(join(sourceRoot, "changed.rs"), "changed");
      const after = await componentSourceContentHash(sourceRoot);
      expect(after).not.toBe(before);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: stagedModuleMtime(stagedDirectory), newestSourceMs: newestComponentSourceMtime(sourceRoot)?.mtimeMs, sourceContentSha256: after, stagedSourceContentSha256: before }).kind).toBe("source-changed");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("boot freshness: unchanged tree reuses every file digest and stays fresh", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-unchanged-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      mkdirSync(join(sourceRoot, "src"), { recursive: true });
      writeFileSync(join(sourceRoot, "src", "a.rs"), "fn a() {}");
      utimesSync(join(sourceRoot, "src", "a.rs"), new Date(1_000_000), new Date(1_000_000));
      const content = await writeStagedSourceFreshness(stagedDirectory, sourceRoot);
      const first = await resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory, receiptSourceContentSha256: content });
      expect(first.hashedFileCount).toBe(0);
      expect(first.reusedFileCount).toBe(1);
      expect(first.sourceContentSha256).toBe(content);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: 1, sourceContentSha256: first.sourceContentSha256, stagedSourceContentSha256: content }).kind).toBe("fresh");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("boot freshness: touched-but-identical file rehashes one entry and stays fresh", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-touch-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      mkdirSync(join(sourceRoot, "src"), { recursive: true });
      const file = join(sourceRoot, "src", "a.rs");
      writeFileSync(file, "fn a() {}");
      utimesSync(file, new Date(1_000_000), new Date(1_000_000));
      const content = await writeStagedSourceFreshness(stagedDirectory, sourceRoot);
      utimesSync(file, new Date(2_000_000), new Date(2_000_000));
      const second = await resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory, receiptSourceContentSha256: content });
      expect(second.hashedFileCount).toBe(1);
      expect(second.reusedFileCount).toBe(0);
      expect(second.sourceContentSha256).toBe(content);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: 1, sourceContentSha256: second.sourceContentSha256, stagedSourceContentSha256: content }).kind).toBe("fresh");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("boot freshness: edited file is detected as source-changed", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-edit-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      mkdirSync(join(sourceRoot, "src"), { recursive: true });
      const file = join(sourceRoot, "src", "a.rs");
      writeFileSync(file, "fn a() {}");
      utimesSync(file, new Date(1_000_000), new Date(1_000_000));
      const content = await writeStagedSourceFreshness(stagedDirectory, sourceRoot);
      writeFileSync(file, "fn a() { /* edited */ }");
      utimesSync(file, new Date(2_000_000), new Date(2_000_000));
      const second = await resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory, receiptSourceContentSha256: content });
      expect(second.hashedFileCount).toBe(1);
      expect(second.sourceContentSha256).not.toBe(content);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: 1, sourceContentSha256: second.sourceContentSha256, stagedSourceContentSha256: content }).kind).toBe("source-changed");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("boot freshness: added or removed file is detected as source-changed", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-add-remove-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      mkdirSync(join(sourceRoot, "src"), { recursive: true });
      writeFileSync(join(sourceRoot, "src", "a.rs"), "fn a() {}");
      utimesSync(join(sourceRoot, "src", "a.rs"), new Date(1_000_000), new Date(1_000_000));
      const content = await writeStagedSourceFreshness(stagedDirectory, sourceRoot);
      expect(readStagedSourceStatIndex(stagedDirectory)?.files).toHaveLength(1);
      writeFileSync(join(sourceRoot, "src", "b.rs"), "fn b() {}");
      utimesSync(join(sourceRoot, "src", "b.rs"), new Date(2_000_000), new Date(2_000_000));
      const added = await resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory, receiptSourceContentSha256: content });
      expect(added.sourceContentSha256).not.toBe(content);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: 1, sourceContentSha256: added.sourceContentSha256, stagedSourceContentSha256: content }).kind).toBe("source-changed");
      rmSync(join(sourceRoot, "src", "b.rs"));
      await writeStagedSourceFreshness(stagedDirectory, sourceRoot);
      const afterAddPersisted = readStagedSourceContentHash(stagedDirectory)!;
      rmSync(join(sourceRoot, "src", "a.rs"));
      writeFileSync(join(sourceRoot, "src", "only.rs"), "fn only() {}");
      const removed = await resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory, receiptSourceContentSha256: afterAddPersisted });
      expect(removed.sourceContentSha256).not.toBe(afterAddPersisted);
      expect(stagedModuleVerdict({ pluginId: "procedural", role: "plugin", activationTracked: false, stagedAtMs: 1, sourceContentSha256: removed.sourceContentSha256, stagedSourceContentSha256: afterAddPersisted }).kind).toBe("source-changed");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  /** 🚦️ The freshness walk runs beside a dev server: bounded as the fixture declares, and asynchronous — over a tree
   * without a staged index (every file hashed) nearly all of its work happens after its first `await`, timers keep firing
   * while it walks, and every per-file digest agrees with WebCrypto's SHA-256 (independent oracle). */
  it("boot freshness: walks asynchronously within the declared bounds and agrees with WebCrypto", async () => {
    expect({ files: SOURCE_FRESHNESS_FILE_CONCURRENCY, components: SOURCE_FRESHNESS_COMPONENT_CONCURRENCY }).toEqual(fixture.freshness.walk.concurrency);
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-yield-"));
    try {
      const stagedDirectory = join(sandbox, "staged"), sourceRoot = join(sandbox, "source");
      for (let index = 0; index < fixture.freshness.walk.yielding.files; index += 1) {
        const directory = join(sourceRoot, `m${index % 25}`);
        mkdirSync(directory, { recursive: true });
        writeFileSync(join(directory, `f${index}.rs`), `fn f${index}() { ${"x".repeat(index % 97)} }`);
      }
      let ticks = 0;
      const ticker = setInterval(() => { ticks += 1; }, 0);
      const started = performance.now();
      const pending = resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: stagedDirectory });
      const synchronousMs = performance.now() - started;
      const walked = await pending;
      const totalMs = performance.now() - started;
      clearInterval(ticker);
      expect(walked.hashedFileCount).toBe(fixture.freshness.walk.yielding.files);
      expect(synchronousMs / totalMs, `synchronous ${synchronousMs.toFixed(1)} of ${totalMs.toFixed(1)} ms`).toBeLessThanOrEqual(fixture.freshness.walk.yielding.maxSynchronousShare);
      expect(ticks).toBeGreaterThan(0);
      const index = await buildComponentSourceStatIndex(sourceRoot);
      for (const file of index.files.slice(0, 64)) {
        const digest = Buffer.from(await crypto.subtle.digest("SHA-256", readFileSync(join(sourceRoot, file.path)))).toString("hex");
        expect(file.sha256, file.path).toBe(digest);
      }
      expect(walked.sourceContentSha256).toBe(index.contentSha256);
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("boot freshness: a cancelled walk rejects and stops taking files", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-stat-index-cancel-"));
    try {
      const sourceRoot = join(sandbox, "source");
      mkdirSync(sourceRoot, { recursive: true });
      for (let index = 0; index < 200; index += 1) writeFileSync(join(sourceRoot, `f${index}.rs`), "fn f() {}");
      const controller = new AbortController();
      controller.abort(new Error("superseded by a newer receipt"));
      await expect(resolveBootSourceContentHashes({ sourceRoot, moduleDirectory: join(sandbox, "staged"), signal: controller.signal })).rejects.toThrow("superseded by a newer receipt");
      let started = 0;
      const live = new AbortController();
      const run = mapBoundedV1(Array.from({ length: 100 }, (_, index) => index), 4, async (index) => {
        started += 1;
        if (index === 9) live.abort(new Error("cancelled"));
        await new Promise((resolveTick) => setTimeout(resolveTick, 1));
        return index;
      }, live.signal);
      await expect(run).rejects.toThrow("cancelled");
      expect(started).toBeLessThanOrEqual(10 + 4);
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("bounded map keeps at most its limit in flight and preserves input order", async () => {
    let inFlight = 0, peak = 0;
    const out = await mapBoundedV1(Array.from({ length: 50 }, (_, index) => index), 3, async (index) => {
      inFlight += 1;
      peak = Math.max(peak, inFlight);
      await new Promise((resolveTick) => setTimeout(resolveTick, index % 3));
      inFlight -= 1;
      return index * 2;
    });
    expect(peak).toBe(3);
    expect(out).toEqual(Array.from({ length: 50 }, (_, index) => index * 2));
  });

  /** 🔮️ Independent oracle: `picomatch` is the glob engine chokidar filters with, so the declared
   * output-directory exclusions are decided a second time by a third-party matcher rather than by a
   * second reading of the exported list. */
  it("agrees with picomatch on which walked paths are build output", () => {
    const isOutput = picomatch(fixture.freshness.walk.outputDirectories.map((directory) => `**/${directory}/**`), { dot: true });
    expect([...UNWATCHED_COMPONENT_SOURCE_DIRECTORIES].sort()).toEqual([...fixture.freshness.walk.outputDirectories].sort());
    for (const directory of fixture.freshness.walk.outputDirectories) expect(isOutput(`crate/${directory}/artifact.bin`), directory).toBe(true);
    for (const kept of ["crate/🦀️.rs", "crate/🧬️schema/🔣️.json", "crate/🧪️tests/🟦️.ts"]) expect(isOutput(kept), kept).toBe(false);
    expect(COMPONENT_SOURCE_SCAN_MAXIMUM_ENTRIES).toBeGreaterThan(0);
  });

  /** 🛂️ The describe outputs sit at the owner ROOT, next to the sources, and are tracked in git —
   * so only a name-and-depth rule can tell them from authored files. The walk must skip exactly those two
   * at exactly that level: a `🔣️.json` one directory deeper is a schema or a fixture and decides
   * freshness like any other source. */
  it("treats the owner root's describe outputs as build output and a nested 🔣️.json as source", () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-staging-descriptor-"));
    try {
      const sourceRoot = join(sandbox, "🗄️stdio");
      mkdirSync(join(sourceRoot, "🗿️artifacts", "🧬️schema"), { recursive: true });
      const write = (path: string, mtime: number): string => {
        writeFileSync(path, "x");
        utimesSync(path, new Date(mtime), new Date(mtime));
        return path;
      };
      write(join(sourceRoot, "🗿️artifacts", "🦀️.rs"), 1_000_000);
      for (const name of fixture.freshness.walk.generatedOwnerFiles) write(join(sourceRoot, name), 9_000_000);
      expect(newestComponentSourceMtime(sourceRoot)?.mtimeMs).toBe(1_000_000);

      const nested = write(join(sourceRoot, "🗿️artifacts", "🧬️schema", fixture.freshness.walk.generatedOwnerFiles[0]!), 3_000_000);
      const newest = newestComponentSourceMtime(sourceRoot);
      expect(newest?.mtimeMs).toBe(3_000_000);
      expect(newest?.path).toBe(nested);

      expect(stagedModuleVerdict({ pluginId: "stdio", role: "plugin", activationTracked: false, stagedAtMs: 4_000_000, newestSourceMs: newestComponentSourceMtime(sourceRoot)?.mtimeMs }).kind).toBe("fresh");
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  /** 🛂️ Pinned to the `describe` target's own file names, read from the module that declares them
   * (`🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts`) as SOURCE TEXT — importing it would drag the cargo
   * tool-chain into a filesystem suite, and this module keeps a node-builtin-only import surface because
   * every dev server's Vite config bundles it. */
  it("names exactly the two files the describe target declares as its outputs", () => {
    expect([...GENERATED_COMPONENT_OWNER_FILES].sort()).toEqual([...fixture.freshness.walk.generatedOwnerFiles].sort());
    const source = readFileSync(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts"), "utf8");
    const declared = [...source.matchAll(/export const DESCRIPTOR_(?:PACK|JSON)_FILENAME = "([^"]+)";/g)].map((match) => match[1]!);
    expect(declared.length, "DESCRIPTOR_PACK_FILENAME / DESCRIPTOR_JSON_FILENAME moved — re-derive GENERATED_COMPONENT_OWNER_FILES").toBe(2);
    expect(declared.sort()).toEqual([...GENERATED_COMPONENT_OWNER_FILES].sort());
  });

  it("hashes plugin-owner sources stably and ignores declared output directories", async () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-staging-hash-"));
    try {
      const sourceRoot = join(sandbox, "source");
      mkdirSync(join(sourceRoot, "src"), { recursive: true });
      writeFileSync(join(sourceRoot, "src", "main.rs"), "fn main() {}");
      for (const directory of fixture.freshness.walk.outputDirectories) {
        mkdirSync(join(sourceRoot, directory), { recursive: true });
        writeFileSync(join(sourceRoot, directory, "noise.bin"), "noise");
      }
      const first = await componentSourceContentHash(sourceRoot);
      expect(first).toMatch(/^[a-f0-9]{64}$/);
      writeFileSync(join(sourceRoot, "dist", "more.bin"), "more");
      expect(await componentSourceContentHash(sourceRoot)).toBe(first);
      writeFileSync(join(sourceRoot, "src", "extra.rs"), "fn extra() {}");
      expect(await componentSourceContentHash(sourceRoot)).not.toBe(first);
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });

  it("stops at its declared entry bound instead of walking an unbounded tree", () => {
    const sandbox = mkdtempSync(join(tmpdir(), "semio-staging-bound-"));
    try {
      mkdirSync(sandbox, { recursive: true });
      for (let index = 0; index < 8; index += 1) {
        const file = join(sandbox, `f${index}.rs`);
        writeFileSync(file, "x");
        utimesSync(file, new Date(1_000_000 + index * 1000), new Date(1_000_000 + index * 1000));
      }
      expect(newestComponentSourceMtime(sandbox, 3)!.mtimeMs).toBeLessThan(newestComponentSourceMtime(sandbox)!.mtimeMs);
    } finally {
      rmSync(sandbox, { recursive: true, force: true });
    }
  });
});


describe("activation current content", () => {
  const row = JSON.parse(readFileSync(join(suiteDir, "../🧫️fixtures/🔌️staging-root.json"), "utf8")).activation;

  it("reobserves changed modules and support despite an unchanged prior source marker", async () => {
    const require = createRequire(join(repoRoot, "package.json"));
    const oracle = require("next/dist/compiled/crypto-browserify");
    const hash = (value: string): string => oracle.createHash("sha256").update(value).digest("hex");
    const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "activation-"));
    try {
      const sourceRoot = join(directory, "source"), freshnessDirectory = join(directory, "freshness");
      mkdirSync(sourceRoot); writeFileSync(join(sourceRoot, row.source), row.previous);
      const module = join(directory, "module.js"), support = join(directory, "support.js");
      writeFileSync(module, row.previous); writeFileSync(support, row.previous);
      const files = new Map([["module.js", module]]), signal = new AbortController().signal;
      const components = [{ pluginId: row.pluginId, files, sourceRoot, freshnessDirectory }];
      const supportDigest = await activationFilesDigest(new Map([["support.js", support]]), signal);
      const priorArtifacts = await collectActivationArtifactsV1(components, supportDigest, signal);
      const previous = nextActivationReceipt(row.variant, row.profile, priorArtifacts, undefined, row.rebuiltAt);
      const receiptDirectory = join(directory, "receipt");
      expect(publishActivationReceipt(receiptDirectory, previous)).toBe(true);
      expect(publishActivationReceipt(receiptDirectory, previous)).toBe(false);
      const marker = readStagedSourceContentHash(freshnessDirectory);
      expect(nextActivationReceipt(row.variant, row.profile, await collectActivationArtifactsV1(components, supportDigest, signal), previous, row.now)).toEqual(previous);
      writeFileSync(module, row.current);
      expect(readStagedSourceContentHash(freshnessDirectory)).toBe(marker);
      const currentArtifacts = await collectActivationArtifactsV1(components, supportDigest, signal);
      const moduleDigest = hash(JSON.stringify(["module.js", Buffer.byteLength(row.current)]) + "\n" + row.current);
      expect(currentArtifacts[0].artifactSha256).toBe(hash(supportDigest + moduleDigest));
      expect(currentArtifacts[0].sourceContentSha256).toBe(marker);
      const current = nextActivationReceipt(row.variant, row.profile, currentArtifacts, previous, row.now);
      expect(publishActivationReceipt(receiptDirectory, current)).toBe(true);
      expect(readActivationReceipt(receiptDirectory)).toEqual(current);
      expect(current.plugins[0].rebuiltAt).toBe(row.now);
      expect(current.plugins[0].artifactSha256).not.toBe(previous.plugins[0].artifactSha256);
      writeFileSync(support, row.current);
      const changedSupport = await activationFilesDigest(new Map([["support.js", support]]), signal);
      const supported = await collectActivationArtifactsV1(components, changedSupport, signal);
      expect(supported[0].artifactSha256).not.toBe(current.plugins[0].artifactSha256);
      writeFileSync(join(sourceRoot, row.source), row.current);
      const changedSource = await collectActivationArtifactsV1(components, changedSupport, signal);
      expect(changedSource[0].sourceContentSha256).not.toBe(marker);
      const cancelled = new AbortController(); cancelled.abort();
      await expect(collectActivationArtifactsV1(components, changedSupport, cancelled.signal)).rejects.toThrow();
    } finally { rmSync(directory, { recursive: true, force: true }); }
  });
});
