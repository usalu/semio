/** 🔭️ Law: the poll and the directory events of a serving launch admit the publication only when the executable, the catalog or a model head changed, one at a time, and a refused admission lets go of what it took and waits longer each time.
 * The launcher body itself runs against a temporary publication with a made-up clock.
 * @see ./🔣️.json, ./🐍️.py, ../../🟦️.ts */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { expect, test } from "bun:test";
import ts from "typescript";
import { testPythonV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import { evaluateGeneratedSourceV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { createMcpPublicationProbeV1 } from "../../🟦️.ts";
import { publicationAdmissionErrorV1 } from "../../📡️stdio/🩺️publication-error/🟦️.ts";
import { createMcpCatalogStageGateV1 } from "../../📡️stdio/📦️component-models/⏳️catalog-stage/🟦️.ts";
import { mcpPublishedExecutableV1 } from "../../📡️stdio/📦️component-models/🔖️head/🟦️.ts";
import { publishedCargoArtifactDirectoryV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import { mcpStagingTargetV1 } from "../../📦️binary/🎯️staging/🟦️.ts";
import { mcpLaunchPathsV1, mcpLaunchV1, type McpLaunchPathV1 } from "../../📡️stdio/🪶️front/🧪️tests/🛤️paths.ts";
import corpus from "./🔣️.json";

const source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
const owner = ts.createSourceFile("mcp.ts", source, ts.ScriptTarget.Latest, true).statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "servePublishedMcpStdioV1");
if (!owner) throw Error("Actual publication owner required");
const body = ts.transpileModule(owner.getText().replace(/^export /u, "").replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;

/** 🎭️ Serves one temporary publication laid out as the compiler store lays it (the publisher writes `published/`, an admission hands out a pinned copy), performs the steps and answers what the launch did. */
async function run(path: McpLaunchPathV1, steps: readonly (string | number)[][]): Promise<{ counts: number[]; tries: number; together: number; served: string; newest: string; readers: number; components: number }> {
  const directory = mkdtempSync(join(tmpdir(), "semio-poll-"));
  try {
    const catalog = join(directory, "catalog"), head = join(directory, "head.json"), late = join(directory, "late.json"), store = join(directory, "store");
    const deliverables = publishedCargoArtifactDirectoryV1(store, resolve("repo", "owner/Cargo.toml"), "prototype"), program = join(deliverables, "semio-os-mcp");
    const marker = JSON.stringify({ version: 1, owner: "owner/Cargo.toml", files: ["semio-os-mcp"] });
    let generation = 0, clock = 0, refusing = false, entered = 0, tries = 0, inflight = 0, together = 0, served = "", newest = "", readers = 0, components = 0, gate: Promise<void> | undefined, open = () => {}, changed = () => {};
    const compile = () => { newest = `program-${"x".repeat(generation++)}`; mkdirSync(deliverables, { recursive: true }); writeFileSync(join(deliverables, ".semio-artifact.json"), marker); writeFileSync(program + ".next", newest); renameSync(program + ".next", program); };
    const republish = (path: string) => writeFileSync(path, JSON.stringify({ generation: `g${generation++}` }));
    const plugins = (rows: number) => { mkdirSync(catalog, { recursive: true }); writeFileSync(join(catalog, "🦀️catalog.json"), JSON.stringify({ plugins: rows })); writeFileSync(join(catalog, "🔌️plugins.json"), "[]"); };
    compile(); republish(head); plugins(1);
    const reader = async (_manifest: string, _name: string, _root: string, _mode: string, _invocation: unknown, _phase: unknown, consume: (artifact: unknown) => Promise<unknown>) => {
      if (entered > 1000) throw Error("endless admission");
      entered++; readers++; together = Math.max(together, ++inflight);
      try {
        const data = readFileSync(program), digest = createHash("sha256").update(data).digest("hex");
        try { await gate; if (refusing) throw Error("refused"); } finally { inflight--; }
        const pinned = join(store, "pinned", "owner", "prototype", digest), path = join(pinned, "semio-os-mcp");
        mkdirSync(pinned, { recursive: true }); writeFileSync(path, data); writeFileSync(join(pinned, ".semio-artifact.json"), marker);
        served = data.toString();
        return await consume({ path, receipt: { version: 1, name: "semio-os-mcp", digest, bytes: data.length, permissions: statSync(path).mode & 0o777 } });
      } finally { readers--; }
    };
    const held = async (_root: string, _invocation: unknown, _phase: unknown, environment: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>, _checkout: unknown, observeHead?: (path: string) => void) => {
      observeHead?.(head); observeHead?.(late); components++;
      try { return await consume(environment); } finally { components--; }
    };
    const counts: number[] = [];
    /** 💤️ Waits until nothing moves any more: the counters stayed the same for a fifth of a second. */
    const settle = async () => {
      for (let last = "", still = 0, round = 0; still < 4; round++) {
        if (round > 600) throw Error("never at rest");
        await new Promise(done => setTimeout(done, 50));
        const now = JSON.stringify([entered, served, tries, readers, components, inflight]);
        still = now === last ? still + 1 : 0;
        last = now;
      }
    };
    const gateway = async (options: { stage: (progress: () => void, signal: AbortSignal, serving: () => void) => Promise<number>; command: () => string; onStop: () => void }) => {
      expect(await options.stage(() => {}, new AbortController().signal, () => {})).toBe(0);
      changed(); await settle(); await settle();
      const first = entered; tries = 0;
      for (const [step, amount = 1] of steps as [string, number?][]) {
        if (step === "program") compile();
        if (step === "binary") compile();
        if (step === "head") republish(head);
        if (step === "model") republish(late);
        if (step === "catalog") plugins(2);
        if (step === "unusable") rmSync(join(catalog, "🔌️plugins.json"));
        if (step === "usable") plugins(1);
        if (step === "restart") options.command();
        if (step === "poll") for (let beat = 0; beat < amount; beat++) { changed(); if (amount < 20) await settle(); }
        if (step === "events") for (let event = 0; event < amount; event++) changed();
        if (step === "wait") clock += amount * 1000;
        if (step === "hold") gate = new Promise(done => { open = done; });
        if (step === "release") { gate = undefined; open(); }
        if (step === "refuse") refusing = true;
        if (step === "heal") refusing = false;
        await settle();
        counts.push(entered - first);
      }
      options.onStop();
      return 0;
    };
    const env: NodeJS.ProcessEnv = { SEMIO_PLUGIN_CATALOG: catalog };
    const real = createMcpPublicationProbeV1(env), probe = { ...real, usable: () => { if (++tries > 2000) throw Error("endless admission"); return real.usable(); }, watch: (_binary: string, listener: () => void) => { changed = listener; } };
    const actual = mcpLaunchV1(path, { Date: { now: () => clock }, basename, dirname, join, resolve, publicationAdmissionErrorV1, createMcpCatalogStageGateV1, mcpPublishedExecutableV1, awaitMcpServiceCapacityV1: async () => {}, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode: string) => mode, createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({ signal }), serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args: string[]) => args, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", mcpStagingTargetV1, process: { platform: "linux" }, withMcpComponentEnvironmentV1: held, MCP_COMPONENT_MODELS_ENV: "SEMIO_MCP_COMPONENT_MODELS" }, ports => evaluateGeneratedSourceV1(body, "servePublishedMcpStdioV1", ports));
    expect(await actual("repo", [], {}, {}, env, undefined, async () => 0, undefined, probe)).toBe(0);
    return { counts, tries, together, served, newest, readers, components };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

test("the independent model states the counts of the case table", () => {
  const answer = spawnSync(testPythonV1()!, ["-I", join(import.meta.dirname, "🐍️.py"), join(import.meta.dirname, "🔣️.json")], { encoding: "utf8" });
  expect(answer.stderr).toBe("");
  expect(JSON.parse(answer.stdout)).toEqual(Object.fromEntries(corpus.cases.map(row => [row.name, row.admissions])));
});

for (const path of mcpLaunchPathsV1) for (const row of corpus.cases) test(`the poll admits on change only (${path}): ${row.name}`, async () => {
  const result = await run(path, row.steps);
  expect(result.counts).toEqual(row.admissions);
  expect(result.together).toBeLessThanOrEqual(1);
  if (!row.steps.some(([step]) => step === "refuse" || step === "unusable")) expect(result.served).toBe(result.newest);
  if (row.steps.some(([step]) => step === "unusable")) expect(result.tries).toBeLessThanOrEqual(row.steps.reduce((sum, [step, amount = 1]) => sum + (step === "poll" || step === "events" ? Number(amount) : 0), 0));
  expect([result.readers, result.components]).toEqual([0, 0]);
}, 60_000);
