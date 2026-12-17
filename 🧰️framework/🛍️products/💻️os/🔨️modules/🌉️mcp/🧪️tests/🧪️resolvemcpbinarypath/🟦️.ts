import * as ModuleUnderTest from "../../📦️binary/🟦️.ts";
import * as Dep0 from "node:fs";
import * as Dep1 from "node:path";
import * as Dep2 from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

type TestSource = { readonly directory: string; readonly url: string };

export async function registerTests1(
  vitest: NonNullable<ImportMeta["vitest"]>,
  dependencies: Pick<
    typeof import("../../📦️binary/🟦️.ts"),
    "ensureMcpBinary" | "mcpBinaryFreshness" | "requireMcpBinary" | "resolveBuiltMcpBinaryPath" | "resolveMcpBinarySourcesPath" | "resolveMcpBinaryPath"
  > &
    Pick<typeof import("node:fs"), "chmodSync" | "copyFileSync" | "mkdirSync" | "mkdtempSync" | "readFileSync" | "rmSync" | "utimesSync" | "writeFileSync"> &
    Pick<typeof import("node:path"), "join"> &
    Pick<typeof import("node:os"), "tmpdir">,
  source: TestSource,
): Promise<void> {
  const {
    chmodSync,
    copyFileSync,
    ensureMcpBinary,
    join,
    mcpBinaryFreshness,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    requireMcpBinary,
    resolveBuiltMcpBinaryPath,
    resolveMcpBinarySourcesPath,
    resolveMcpBinaryPath,
    rmSync,
    tmpdir,
    utimesSync,
    writeFileSync,
  } = dependencies;
  const { CARGO_BINARY_SOURCES_SCHEMA_V1, CARGO_BUILD_OWNER_PID_ENV, cargoBinarySourcesFreshnessV1, cargoBuildOwnerAliveV1 } = await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts");
  const { cargoDepInfoSourcesV1 } = await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts");
  const gate = JSON.parse(readFileSync(new URL("../🎚️config/🧱️binary-gate.json", source.url), "utf8")) as {
    sourcesFile: string;
    pathCases: Array<{ name: string; platform: NodeJS.Platform; repoRoot: string; environment: NodeJS.ProcessEnv; expected: string }>;
    builtPathCases: Array<{ platform: NodeJS.Platform; repoRoot: string; environment: NodeJS.ProcessEnv; profile: "debug" | "release"; expected: string }>;
    depInfoCases: Array<{ name: string; text: string; sources: string[] }>;
    freshnessCases: Array<{ name: string; builtAtMs: number; modified: Record<string, number | null>; fresh: boolean; changed: string | null }>;
  };

  const { describe, expect, it, vi } = vitest;

  describe("resolveMcpBinaryPath", () => {
    for (const testCase of gate.pathCases) {
      it(testCase.name, () => {
        expect(resolveMcpBinaryPath(testCase.repoRoot, testCase.environment, testCase.platform)).toBe(testCase.expected);
      });
    }

    it("accepts an independently executable process artifact", () => {
      expect(requireMcpBinary("/", { SEMIO_OS_MCP_BIN: process.execPath })).toBe(process.execPath);
    });

    it("rejects a missing explicit artifact instead of permitting a skipped suite", () => {
      expect(() => requireMcpBinary("/workspace/semio", { SEMIO_OS_MCP_BIN: "missing/semio-os-mcp" }, "linux")).toThrow("binary gate failed");
    });

    it("keeps the staged consumer independent from mutable compiler directories", () => {
      vi.stubEnv("SEMIO_SCRIPT_PROVIDERS", JSON.stringify({ version: 1, providers: { unrelated: "unrelated/🟦️.ts" } }));
      try {
        for (const { repoRoot, environment, platform, profile, expected } of gate.builtPathCases) {
          const staged = resolveMcpBinaryPath(repoRoot, {}, platform);
          expect(resolveMcpBinaryPath(repoRoot, environment, platform)).toBe(staged);
          expect(resolveBuiltMcpBinaryPath(repoRoot, environment, platform, profile)).toBe(expected);
          expect(expected).not.toBe(staged);
        }
        expect(() => resolveBuiltMcpBinaryPath("/workspace/semio", {}, "linux")).toThrow("Script provider repository-tooling is not designated");
      } finally {
        vi.unstubAllEnvs();
      }
    });
  });

  describe("ensureMcpBinary", () => {
    it("skips staging when an explicit override is set", () => {
      let staged = 0;
      const path = ensureMcpBinary("/", { SEMIO_OS_MCP_BIN: process.execPath }, process.platform, {
        stage: () => {
          staged += 1;
          return 0;
        },
      });
      expect(path).toBe(process.execPath);
      expect(staged).toBe(0);
    });

    it("stages once when absent, skips while every recorded source is unchanged, and restages after a dependency changes", () => {
      const fakeRepo = mkdtempSync(join(tmpdir(), "semio-mcp-repo-"));
      let staged = 0;
      try {
        const relParts = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/dist/build".split("/");
        const fakeArtifact = join(fakeRepo, ...relParts);
        mkdirSync(fakeArtifact, { recursive: true });
        const fakeBinary = join(fakeArtifact, process.platform === "win32" ? "semio-os-mcp.exe" : "semio-os-mcp");
        const ownSource = join(fakeRepo, "own.rs");
        const dependencySource = join(fakeRepo, "kernel.rs");
        writeFileSync(ownSource, "fn main() {}\n");
        writeFileSync(dependencySource, "pub fn abi() {}\n");
        const past = new Date(Date.now() - 60_000);
        utimesSync(ownSource, past, past);
        utimesSync(dependencySource, past, past);
        const fakeStaging = {
          stage: () => {
            staged += 1;
            copyFileSync(process.execPath, fakeBinary);
            if (process.platform !== "win32") chmodSync(fakeBinary, 0o755);
            writeFileSync(resolveMcpBinarySourcesPath(fakeBinary), JSON.stringify({ schema: CARGO_BINARY_SOURCES_SCHEMA_V1, builtAtMs: Date.now(), sources: [ownSource, dependencySource] }));
            return 0;
          },
        };
        expect(mcpBinaryFreshness(fakeBinary).fresh).toBe(false);
        expect(ensureMcpBinary(fakeRepo, {}, process.platform, fakeStaging)).toBe(fakeBinary);
        expect(staged).toBe(1);
        expect(resolveMcpBinarySourcesPath(fakeBinary).endsWith(gate.sourcesFile)).toBe(true);
        expect(ensureMcpBinary(fakeRepo, {}, process.platform, fakeStaging)).toBe(fakeBinary);
        expect(staged).toBe(1);
        const future = new Date(Date.now() + 60_000);
        utimesSync(dependencySource, future, future);
        expect(mcpBinaryFreshness(fakeBinary)).toEqual({ fresh: false, reason: `${dependencySource} changed after the staged build` });
        expect(ensureMcpBinary(fakeRepo, {}, process.platform, fakeStaging)).toBe(fakeBinary);
        expect(staged).toBe(2);
      } finally {
        rmSync(fakeRepo, { recursive: true, force: true });
      }
    });

    it("treats a binary without its sources record as stale, never as fresh", () => {
      const fakeRepo = mkdtempSync(join(tmpdir(), "semio-mcp-repo-"));
      try {
        const fakeBinary = join(fakeRepo, "semio-os-mcp");
        copyFileSync(process.execPath, fakeBinary);
        expect(mcpBinaryFreshness(fakeBinary)).toEqual({ fresh: false, reason: "the staged binary carries no sources record" });
        writeFileSync(resolveMcpBinarySourcesPath(fakeBinary), "{\"schema\":\"other\"}");
        expect(mcpBinaryFreshness(fakeBinary)).toEqual({ fresh: false, reason: "the staged binary's sources record is malformed" });
      } finally {
        rmSync(fakeRepo, { recursive: true, force: true });
      }
    });
  });

  describe("cargo binary sources record", () => {
    for (const row of gate.depInfoCases) {
      it(`dep-info: ${row.name}`, () => {
        expect(cargoDepInfoSourcesV1(row.text)).toEqual(row.sources);
      });
    }
    it("a staging build lives exactly as long as the process it was started for", async () => {
      const { spawnSync } = await import("node:child_process");
      const finished = spawnSync(process.execPath, ["-e", "0"]).pid;
      expect(cargoBuildOwnerAliveV1({})).toBe(true);
      expect(cargoBuildOwnerAliveV1({ [CARGO_BUILD_OWNER_PID_ENV]: String(process.pid) })).toBe(true);
      expect(cargoBuildOwnerAliveV1({ [CARGO_BUILD_OWNER_PID_ENV]: String(finished) })).toBe(false);
    });
    for (const row of gate.freshnessCases) {
      it(`freshness: ${row.name}`, () => {
        const record: import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts").CargoBinarySourcesV1 = { schema: CARGO_BINARY_SOURCES_SCHEMA_V1, builtAtMs: row.builtAtMs, sources: Object.keys(row.modified) };
        expect(cargoBinarySourcesFreshnessV1(record, (path) => row.modified[path] ?? null)).toEqual({ fresh: row.fresh, changed: row.changed });
      });
    }
  });
}

const moduleUnderTestUrl = pathToFileURL(resolve(import.meta.dirname, "../../📦️binary/🟦️.ts")).href;
const moduleUnderTestDirectory = resolve(import.meta.dirname, "../..");
const vitestApi = await import("vitest");
await registerTests1(vitestApi, { chmodSync: Dep0.chmodSync, copyFileSync: Dep0.copyFileSync, ensureMcpBinary: ModuleUnderTest.ensureMcpBinary, join: Dep1.join, mcpBinaryFreshness: ModuleUnderTest.mcpBinaryFreshness, mkdirSync: Dep0.mkdirSync, mkdtempSync: Dep0.mkdtempSync, readFileSync: Dep0.readFileSync, requireMcpBinary: ModuleUnderTest.requireMcpBinary, resolveBuiltMcpBinaryPath: ModuleUnderTest.resolveBuiltMcpBinaryPath, resolveMcpBinarySourcesPath: ModuleUnderTest.resolveMcpBinarySourcesPath, resolveMcpBinaryPath: ModuleUnderTest.resolveMcpBinaryPath, rmSync: Dep0.rmSync, tmpdir: Dep2.tmpdir, utimesSync: Dep0.utimesSync, writeFileSync: Dep0.writeFileSync }, { directory: moduleUnderTestDirectory, url: moduleUnderTestUrl });
