import { test, expect } from "bun:test";
import { join, relative, resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🔣️.json" with { type: "json" };
import fixture from "./selection.json" with { type: "json" };
import { resolveLocalSiteClosureV1 } from "../🟦️.ts";
import { playgroundClosureRootsV1, runtimeComponentClosure } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";

async function exercise(options: { pinned?: boolean; snapshot?: boolean; failRecheck?: number; failProvenance?: boolean; staleDescriptor?: boolean; mismatchedHeld?: boolean; invalidTopics?: boolean; variant?: string; pinnedVariant?: string } = {}) {
 const events: string[] = [], active = new Set<string>(), phase = { signal: new AbortController().signal }, rows = fixture.components;
 let rechecks = 0;
 class BundleScript { repoRoot = "/workspace"; invocation = { capabilities: {} }; }
 const pinned = { lane: {}, control: phase };
 const admit = new Ajv({ strict: false }).compile(schema);
 const ports = {
  BundleScript, join, relative, resolve, TAXONOMY: {}, DESCRIPTOR_JSON_REL_PATH: ["descriptor.json"],
  readNativeCallerAuthorityV1: () => ({ repositoryRoot: "/workspace", originalRoot: "/workspace", sourceRoot: options.snapshot ? "/snapshot" : "/workspace", original: { buildMode: "release", arguments: [] } }),
  nativeBrowserSiteSelectionV1: () => ({ variant: options.pinnedVariant ?? fixture.variant }),
  requirePinnedLocalSiteSelectionV1: (_invocation: unknown, selected: unknown) => selected === pinned ? {} : undefined,
  registryCatalogInputView: () => ({ readText: (path: string) => path, readBytes: () => new Uint8Array() }),
  discoverCatalogPackages: () => rows.map(row => ({ manifestPath: `${row.cratePath}/Cargo.toml` })),
  generateComponentSourceRegistry: () => rows,
  runtimeParseTomlV1: (path: string) => {
   const row = rows.find(row => path === `${row.cratePath}/Cargo.toml`)!;
   return { package: { metadata: { semio: { playground: row.pluginId === fixture.playground.pluginId ? [{ variant: fixture.variant }] : [], contributes: options.invalidTopics && row.pluginId === "beta" ? ["topic-1", "topic-1"] : fixture.contributions[row.pluginId as keyof typeof fixture.contributions] } } } };
  },
  parsePlaygroundsForCrate: (_path: string, id: string) => id === fixture.playground.pluginId ? [fixture.playground] : [],
  playgroundClosureRootsV1, runtimeComponentClosure,
  scriptCompilerAdmissionControlV1: () => phase,
  withComponentModelV1: async (_workspace: unknown, _invocation: unknown, request: {pluginId:string;cratePath:string}, control: unknown, body: (value: unknown) => Promise<void>) => {
   expect(control).toBe(phase); events.push(`hold:${request.pluginId}`); active.add(request.pluginId);
   const model = { descriptor: `/models/${request.pluginId}/descriptor.json`, control: phase, intent: request, pair: { semanticSha256: "same" }, receipt: { packageId: request.pluginId }, recheck: async () => { events.push(`recheck:${request.pluginId}`); if (++rechecks === options.failRecheck) throw Error("changed held model"); } };
   try { return await body(model); } finally { active.delete(request.pluginId); events.push(`release:${request.pluginId}`); }
  },
  withFrozenLocalSiteHeldModelsV1: async (_invocation: unknown, control: unknown, lane: unknown, models: unknown[], body: (recheck: () => Promise<void>) => Promise<void>) => {
   expect(control).toBe(phase); expect(lane).toBe(pinned.lane); expect(models).toHaveLength(fixture.expected.length);
   const recheck = async () => { expect(active.size).toBe(fixture.expected.length); events.push("frozen-recheck"); if (options.failProvenance) throw Error("frozen provenance refused"); };
   await recheck(); await body(recheck); await recheck();
  },
  withLocalSiteSourceProofV1: async (_workspace: unknown, models: unknown[], _snapshot: unknown, signal: AbortSignal, body: (recheck: () => Promise<void>) => Promise<void>) => {
   expect(signal).toBe(phase.signal); expect(models).toHaveLength(fixture.expected.length);
   const recheck = async () => { expect(active.size).toBe(fixture.expected.length); events.push("provenance"); if (options.failProvenance) throw Error("provenance refused"); };
   await recheck(); await body(recheck); await recheck();
  },
  parseCompiledComponentOwnerV1: (path: string) => { const row = rows.find(row => path.endsWith(`${row.cratePath}/Cargo.toml`))!; return { pluginId: row.pluginId, packageId: row.pluginId, contributes: options.mismatchedHeld && row.pluginId === "beta" ? ["different-topic"] : fixture.contributions[row.pluginId as keyof typeof fixture.contributions] }; },
  validateCatalogDescriptorPair: () => { if (options.staleDescriptor) throw Error("authored descriptor refused"); return { semanticSha256: "same", jsonPath: "descriptor", jsonBytes: new TextEncoder().encode("{}") }; },
  readArtifactBytesV1: async (path: string) => { expect(path.startsWith("/models/")).toBe(true); events.push("model-descriptor"); return new TextEncoder().encode(JSON.stringify({pluginId:path.split("/")[2]})); },
  CATALOG_DESCRIPTOR_MAX_BYTES: 65536,
  pinnedChannelVersion: () => "test", staleChannelDescribeOutputsV1: () => [],
  generatePluginRegistry: (_workspace: unknown, input: {packages:{manifestPath:string}[]}) => input.packages.map(pkg => { const row = rows.find(row => pkg.manifestPath === `${row.cratePath}/Cargo.toml`)!; return { ...row, contributes: options.mismatchedHeld && row.pluginId === "beta" ? ["different-topic"] : fixture.contributions[row.pluginId as keyof typeof fixture.contributions] }; }),
  projectPlaygroundRegistryV1: () => [fixture.playground], parseGeneratedCatalogProjectionV1: (value: unknown) => value,
  resolveLocalSiteClosureV1: (value: unknown) => { expect(active.size).toBe(fixture.expected.length); expect(admit(value), JSON.stringify(admit.errors)).toBe(true); const actual = resolveLocalSiteClosureV1(value as never); expect(actual).toEqual(fixture.expected); events.push(`closure:${actual.join(",")}`); },
  stageLocalSiteSessionV1: async (workspace: string, _i: unknown, _v: unknown, _p: unknown, _c: unknown, validate: () => Promise<void>) => { expect(workspace).toBe("/workspace"); events.push("stage"); await validate(); events.push("publish"); await validate(); return { session: { plugins: [{}] } }; },
 };
 const loaded = await loadProductFunctionsV1(new URL("../🏗️producer/🟦️.ts", import.meta.url), ["localSiteComponentSelectionV1", "LocalSiteSessionScript"], ports);
 const saved = process.env.S_HUB_URL; delete process.env.S_HUB_URL;
 try { await new loaded.LocalSiteSessionScript().run([options.variant ?? fixture.variant], options.pinned ? pinned : undefined); return { events, error: "" }; }
 catch (error) { return { events, error: String(error) }; }
 finally { if (saved === undefined) delete process.env.S_HUB_URL; else process.env.S_HUB_URL = saved; }
}

test("actual producer projects closed authored and verified providers through held models", async () => {
 using db = new Database(":memory:");
 const rows = fixture.components.map(row => ({ ...row, contributes: fixture.contributions[row.pluginId as keyof typeof fixture.contributions] }));
 const query = "with recursive closure(id) as (values ('alpha') union select dep.value from closure join json_each(?1) c on json_extract(c.value,'$.pluginId')=closure.id join json_each(c.value,'$.dependsOn') dep union select json_extract(provider.value,'$.pluginId') from closure join json_each(?1) consumer on json_extract(consumer.value,'$.pluginId')=closure.id join json_each(consumer.value,'$.consumes') topic join json_each(?1) provider join json_each(provider.value,'$.contributes') offered on offered.value=topic.value) select id from closure order by id";
 expect((db.query(query).all(JSON.stringify(rows)) as {id:string}[]).map(row => row.id)).toEqual(fixture.expected);
 const result = await exercise(); expect(result.error).toBe(""); expect(result.events).toContain("closure:alpha,beta"); expect(result.events).toContain("publish"); expect(result.events.at(-1)).toBe("release:alpha");
});
test("issued pinned source holds models through publication", async () => { const result = await exercise({ pinned:true }); expect(result.error).toBe(""); expect(result.events).toContain("frozen-recheck"); expect(result.events).toContain("publish"); });
test("pinned variant mismatch is refused before model lookup", async () => { const result = await exercise({ pinned:true, pinnedVariant:"other" }); expect(result.error).toContain("Exact selected native site variant required"); expect(result.events).toEqual([]); });
test("changed held model prevents publication", async () => { const result = await exercise({ failRecheck:3 }); expect(result.error).toContain("changed held model"); expect(result.events).not.toContain("publish"); });
test("frozen provenance refusal prevents publication", async () => { const result = await exercise({ pinned:true, failProvenance:true }); expect(result.error).toContain("frozen provenance refused"); expect(result.events).not.toContain("publish"); });
test("authored descriptor refusal prevents publication", async () => { const result = await exercise({ pinned:true, staleDescriptor:true }); expect(result.error).toContain("authored descriptor refused"); expect(result.events).not.toContain("publish"); });
test("foreign source is refused before model lookup", async () => { const result = await exercise({ snapshot:true }); expect(result.error).toContain("Live release Original required"); expect(result.events).toEqual([]); });
test("unknown playground is refused before model lookup", async () => { const result = await exercise({ variant:"other" }); expect(result.error).toContain("Unique authored playground required"); expect(result.events).toEqual([]); });

test("held descriptor contributions differing from authored are refused", async () => { const result = await exercise({ pinned:true, mismatchedHeld:true }); expect(result.error).toContain("Original component declaration differs"); expect(result.events).not.toContain("publish"); });

test("a malformed authored topic roster is refused before model lookup", async () => { const result = await exercise({ invalidTopics:true }); expect(result.error).toContain("Invalid authored site contribution topics for beta"); expect(result.events).toEqual([]); });
