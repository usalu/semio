import { describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import corpus from "./🔣️.json";
import policy from "../../📡️stdio/🚪️gateway/🧬️schema/🔣️.json";
import { createMcpPublicationProbeV1, type McpPublicationProbeV1 } from "../../🟦️.ts";
import { extractPortedFunctionSyncV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🔌️port-extraction/🟦️.ts";
import { mcpLaunchPathsV1, mcpLaunchV1, type McpLaunchPathV1 } from "../../📡️stdio/🪶️front/🧪️tests/🛤️paths.ts";

const mcpModule = new URL("../../🟦️.ts", import.meta.url), source = readFileSync(mcpModule, "utf8").replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
const marker = policy.definitions.Publication.const.marker, binaryName = "semio-os-mcp", sourcesName = "semio-os-mcp.sources.json";
const observation = { marker, ...corpus.observation };
/** 🚫️ A launch without an issued source snapshot or a missing model never reaches these owners. */
const unissued = (name: string) => (): never => { throw new Error("unissued MCP owner reached: " + name); };
const settle = (milliseconds = 40): Promise<void> => new Promise(resolve => setTimeout(resolve, milliseconds));
const digest = (text: string): string => new Bun.CryptoHasher("sha256").update(text).digest("hex");

const write = (directory: string, content: string, files: readonly string[]): void => {
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, binaryName + ".next"), content);
  renameSync(join(directory, binaryName + ".next"), join(directory, binaryName));
  writeFileSync(join(directory, sourcesName), "{}");
  writeFileSync(join(directory, marker), JSON.stringify({ version: 1, owner: "owner/Cargo.toml", files: [...files].sort() }) + "\n");
};

/** 🔭️ Replays a journey through the real launcher body, probe fingerprints and private snapshots against a temporary publication; only the publication reader, the component readers and the gateway are ports. */
const journey = async (path: McpLaunchPathV1, steps: readonly Record<string, unknown>[]): Promise<{ served: string[]; restarted: string[]; log: string[]; oracle: string[] }> => {
  const directory = mkdtempSync(join(tmpdir(), "semio-observe-")), publication = join(directory, "prototype"), binary = join(publication, binaryName);
  try {
    write(publication, "v1", [binaryName, sourcesName]);
    const served: string[] = [], restarted: string[] = [], log: string[] = [], oracle: string[] = ["v1"];
    const real = createMcpPublicationProbeV1({}, observation);
    let trigger = (): void => {};
    const probe: McpPublicationProbeV1 = { ...real, watch: (_binary, changed) => { trigger = changed; } };
    const reader = async (_manifest: string, _name: string, _root: string, _mode: string, _invocation: unknown, _phase: unknown, consume: (artifact: { path: string }) => Promise<unknown>) => {
      if (!existsSync(binary)) throw Error("Published MCP executable required");
      const bytes=readFileSync(binary),facts=statSync(binary);return consume({ path: binary,receipt:{version:1,name:binaryName,digest:new Bun.CryptoHasher("sha256").update(bytes).digest("hex"),bytes:bytes.length,permissions:facts.mode&0o777} } as any);
    };
    const components = async (_root: string, _invocation: unknown, _phase: unknown, environment: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>) => consume(environment);
    const gateway = async (options: { stage: (progress: (line: string) => void, signal: AbortSignal, serving: () => void) => Promise<number>; command: () => string; onStop: () => void }) => {
      const progress = (line: string): void => {
        for (const [name, value] of [["swapped", policy.definitions.Publication.const.swappedLine], ["incomplete", policy.definitions.Publication.const.incompleteLine], ["restaged", policy.definitions.Publication.const.restagedLine]] as const) if (line === value) log.push(name);
      };
      let first = true;
      const serving = (): void => { served.push(readFileSync(options.command(), "utf8")); first = false; };
      expect(await options.stage(progress, new AbortController().signal, serving)).toBe(0);
      if (first) served.push(readFileSync(options.command(), "utf8"));
      for (const step of steps) {
        if (typeof step.publish === "string") { write(publication, step.publish, [binaryName, sourcesName]); if (oracle.at(-1) !== step.publish) oracle.push(step.publish); }
        else if (typeof step.publishIncomplete === "string") write(publication, step.publishIncomplete, [binaryName, sourcesName, "missing.json"]);
        else if (step.observe) { trigger(); await settle(); }
        else if (step.crash) restarted.push(readFileSync(options.command(), "utf8"));
        else if (step.wait) await settle();
      }
      options.onStop();
      return 0;
    };
    const actual = mcpLaunchV1(path, { awaitMcpServiceCapacityV1:async()=>{}, MCP_BINARY_NAME: binaryName, MCP_COMPONENT_MODELS_ENV: "SEMIO_MCP_COMPONENT_MODELS", mcpStagingTargetV1: (target: string, mode: string) => target + ":" + mode, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode: string) => mode, createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({ signal }), serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args: string[]) => args, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", process: { platform: "linux" }, withMcpComponentEnvironmentV1: components, ...Object.fromEntries(["readNativeCallerAuthorityV1", "sameCallerCheckoutV1", "verifyMcpSnapshotCatalogV1", "resolveHeldMcpModelRequestV1", "buildMcpComponentModelV1"].map(name => [name, unissued(name)])) }, ports => extractPortedFunctionSyncV1({ module: mcpModule, name: "servePublishedMcpStdioV1", source, ports: ports }));
    expect(await actual("repo", [], {}, {}, {}, undefined, async () => 0, undefined, probe)).toBe(0);
    return { served, restarted, log, oracle };
  } finally { rmSync(directory, { recursive: true, force: true }); }
};

for (const path of mcpLaunchPathsV1) for (const row of corpus.journeys) test(`published server observation (${path}): ${row.name}`, async () => {
  const result = await journey(path, row.steps);
  expect(result.served).toEqual(row.served);
  expect(result.log).toEqual(row.log);
  expect(result.restarted).toEqual((row as { restarted?: string[] }).restarted ?? []);
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("observed swaps agree with an independent digest oracle over the complete publications", async () => {
  const row = corpus.journeys.find(entry => entry.name === "two-newer-publications-swap-in-order")!;
  const result = await journey(path, row.steps);
  expect(result.served.map(digest)).toEqual(result.oracle.map(digest));
  expect(new Set(result.served.map(digest)).size).toBe(result.served.length);
});
});

for (const row of corpus.complete) test(`publication completeness: ${row.name}`, () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-complete-"));
  try {
    for (const name of row.files) writeFileSync(join(directory, name), "x");
    if (row.marker !== null) writeFileSync(join(directory, marker), JSON.stringify(row.marker));
    const listed = row.marker !== null && row.marker.version === 1 && Array.isArray(row.marker.files) && row.marker.files.includes(binaryName) && row.marker.files.every(name => existsSync(join(directory, name)));
    expect(listed).toBe(row.complete);
    expect(createMcpPublicationProbeV1({}, observation).complete!(join(directory, binaryName))).toBe(row.complete);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("the watch reports a replaced publication through events or the poll, and stops when aborted", async () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-watch-"));
  try {
    const publication = join(directory, "prototype");
    write(publication, "v1", [binaryName, sourcesName]);
    const probe = createMcpPublicationProbeV1({}, observation), stop = new AbortController();
    let calls = 0;
    probe.watch!(join(publication, binaryName), () => { calls++; }, stop.signal);
    const replacement = join(directory, "next");
    write(replacement, "v2", [binaryName, sourcesName]);
    rmSync(publication, { recursive: true });
    renameSync(replacement, publication);
    await settle(corpus.observation.debounceMilliseconds * 4);
    expect(calls).toBeGreaterThan(0);
    stop.abort();
    const seen = calls;
    await settle(corpus.observation.fallbackMilliseconds * 3);
    expect(calls).toBe(seen);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("the poll alone reports a publication whose directory did not exist when the watch began", async () => {
  const directory = mkdtempSync(join(tmpdir(), "semio-poll-"));
  try {
    const probe = createMcpPublicationProbeV1({}, observation), stop = new AbortController();
    let calls = 0;
    probe.watch!(join(directory, "missing", "prototype", binaryName), () => { calls++; }, stop.signal);
    await settle(corpus.observation.fallbackMilliseconds * 3);
    stop.abort();
    expect(calls).toBeGreaterThanOrEqual(2);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("the authored observation policy is finite and positive", () => {
  const value = policy.definitions.Publication.const;
  expect(value.marker).toBe(".semio-artifact.json");
  expect(value.debounceMilliseconds).toBeGreaterThan(0);
  expect(value.fallbackMilliseconds).toBeGreaterThan(value.debounceMilliseconds);
});
