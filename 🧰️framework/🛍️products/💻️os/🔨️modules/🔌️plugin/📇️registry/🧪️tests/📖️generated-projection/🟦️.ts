import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, describe, expect, test } from "vitest";
import { isHostPlaygroundFilter } from "../../🟦️.ts";
import { type DeployedRegistryEntryV1, resolveRegistryPluginIdsForFilter } from "../../🔎️discovery/🟦️.ts";
import { catalogBuildInventoryV1, filterProjectedPluginRegistry, projectedHostPluginFilter, readGeneratedCatalogProjection, readRequiredCatalogProjectionV1, requiredRuntimeCatalogProjectionRootV1, runtimeCatalogBuildInventoryV1 } from "../../📖️catalog-view/🟦️.ts";
import { parseDeployedRegistryEntryV1 } from "../../🔎️discovery/🧬️schema/🟦️.ts";
import type { PlaygroundEntry } from "../../🎮️playground/📋️contract/🟦️.ts";
import { emitRustArtifacts } from "../../📽️projection/🟦️.ts";
import { findWorkspaceRoot } from "@semio-tech/process/routing";

const vector = JSON.parse(readFileSync(join(import.meta.dirname, "../🧫️fixtures", "📖️generated-projection.json"), "utf8")) as {
  entries: DeployedRegistryEntryV1[];
  readonly playgrounds: PlaygroundEntry[];
  readonly expectations: { readonly filter: string | null; readonly host: boolean; readonly pluginIds: string[] }[];
};
vector.entries = vector.entries.map(parseDeployedRegistryEntryV1);
const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Projection test artifact directory required");
const generatedDir = mkdtempSync(join(output, "projection-"));
mkdirSync(generatedDir, { recursive: true });
writeFileSync(join(generatedDir, "📇️catalog.json"), `${JSON.stringify({ version: 1, entries: vector.entries, playgrounds: vector.playgrounds, sources: [], catalogPlaygrounds: [], diagnostics: [] }, null, 2)}\n`);
afterAll(() => rmSync(generatedDir, { recursive: true, force: true }));

/** 🔮️ Independent fixed-point closure includes contributions consumed at every dependency depth. */
function closureOracle(entries: readonly DeployedRegistryEntryV1[], playgrounds: readonly PlaygroundEntry[], filter: string): Set<string> {
  const target = playgrounds.find((row) => row.variant === filter || row.aliases.includes(filter))?.pluginId ?? filter;
  const byId = new Map(entries.map((entry) => [entry.pluginId, entry]));
  const ids = new Set(byId.has(target) ? [target] : []);
  for (let changed = true; changed; ) {
    changed = false;
    for (const id of [...ids]) {
      const row = byId.get(id)!;
      const dependencies = [...row.dependsOn, ...entries.filter(entry => row.host || entry.contributes.some(topic => row.consumes.includes(topic))).map(entry => entry.pluginId)];
      for (const dep of dependencies) if (!ids.has(dep)) { ids.add(dep); changed = true; }
    }
  }
  return ids;
}

describe("generated catalog projection", () => {
  test("session filtering preserves recursively consumed contributions", () => {
    const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧫️fixtures/runtime-components/🔣️.json"), "utf8"));
    for (const row of fixture.cases.filter((row: { roots: string[] }) => row.roots.length === 1)) {
      expect(resolveRegistryPluginIdsForFilter(row.roots[0], fixture.components, []), row.name).toEqual(row.expected);
    }
  });

  test("reads the projected rows byte-for-byte and sorts entries like the generator", () => {
    const projection = readGeneratedCatalogProjection(generatedDir);
    expect(projection.entries.map((entry) => entry.pluginId)).toEqual(vector.entries.map((entry) => entry.pluginId));
    expect(projection.playgrounds.map((row) => row.variant)).toEqual(vector.playgrounds.map((row) => row.variant));
    const sorted = [...vector.entries].map((entry) => entry.pluginId).sort((a, b) => a.localeCompare(b));
    expect(filterProjectedPluginRegistry(projection).map((entry) => entry.pluginId)).toEqual(sorted);
  });

  test("filter semantics match the language-agnostic expectation vector and the fixpoint oracle", () => {
    const projection = readGeneratedCatalogProjection(generatedDir);
    for (const expectation of vector.expectations) {
      const filter = expectation.filter ?? undefined;
      expect(projectedHostPluginFilter(projection, filter), `host ${expectation.filter}`).toBe(expectation.host);
      const ids = filterProjectedPluginRegistry(projection, filter).map((entry) => entry.pluginId);
      expect(ids, `filter ${expectation.filter}`).toEqual(expectation.pluginIds);
      if (filter && !expectation.host) {
        expect(new Set(resolveRegistryPluginIdsForFilter(filter, vector.entries, vector.playgrounds))).toEqual(closureOracle(vector.entries, vector.playgrounds, filter));
        const known = new Set(vector.entries.map((entry) => entry.pluginId));
        expect(new Set(ids)).toEqual(new Set([...closureOracle(vector.entries, vector.playgrounds, filter)].filter((id) => known.has(id))));
      }
    }
  });

  test("the generated-module host predicate is semantically identical to the projection one", () => {
    const projection = readGeneratedCatalogProjection(generatedDir);
    for (const expectation of vector.expectations) {
      const filter = expectation.filter ?? undefined;
      expect(isHostPlaygroundFilter(filter, vector.playgrounds, vector.entries), `vector host ${expectation.filter}`).toBe(expectation.host);
      expect(isHostPlaygroundFilter(filter, vector.playgrounds, vector.entries)).toBe(projectedHostPluginFilter(projection, filter));
    }

  });

  test("rejects a projection that is not a row array", () => {
    const broken = mkdtempSync(join(output, "semio-generated-projection-broken-"));
    writeFileSync(join(broken, "📇️catalog.json"), JSON.stringify({ version: 1, entries: {}, playgrounds: [] }));
    expect(() => readGeneratedCatalogProjection(broken)).toThrow(/Invalid committed catalog projection/u);
    rmSync(broken, { recursive: true, force: true });
  });
});

/** 🔮️ Generated component paths are crate deliverables, never cargo's target directory or a private uplift. */
describe("registry rust artifacts projection", () => {
  test("every row resolves under its crate's dist deliverable, whatever CARGO_TARGET_DIR says", () => {
    const previous = process.env.CARGO_TARGET_DIR;
    process.env.CARGO_TARGET_DIR = "/tmp/semio-private-uplift-must-not-land-in-catalog";
    try {
      const note = { pluginId: "note", cratePath: "🌎️hub/🧩️compositions/🗒️note/📦️packages/🦀️rust", wasmOut: "semio_hub_note_component.wasm" };
      const body = emitRustArtifacts([note], findWorkspaceRoot());
      expect(body).toContain('pub fn plugin_component_directory(mode: &str)');
      expect(body).toContain('"prototype" => Ok("dist/components/prototype")');
      expect(body).toContain('"release" => Ok("dist/components/release")');
      expect(body).toContain('("note", "🌎️hub/🧩️compositions/🗒️note/📦️packages/🦀️rust", "semio_hub_note_component.wasm"),');
      expect(body).not.toContain("cache/cargo/target");
      expect(body).not.toContain("semio-private-uplift-must-not-land-in-catalog");
    } finally {
      if (previous === undefined) delete process.env.CARGO_TARGET_DIR;
      else process.env.CARGO_TARGET_DIR = previous;
    }
  });
});

/** 🛑️ A missing catalog root refuses operations that need one, in both languages, while catalog-free callers keep the empty neutral catalog. */
describe("required catalog root", () => {
  const withCatalog = <T>(value: string | undefined, run: () => T): T => {
    const before = process.env.SEMIO_PLUGIN_CATALOG;
    if (value === undefined) delete process.env.SEMIO_PLUGIN_CATALOG;
    else process.env.SEMIO_PLUGIN_CATALOG = value;
    try { return run(); } finally { if (before === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = before; }
  };
  test("activation and deployment inventory refuse an unset SEMIO_PLUGIN_CATALOG naming it in English and German", () => {
    for (const refuse of [() => requiredRuntimeCatalogProjectionRootV1(), () => readRequiredCatalogProjectionV1(), () => runtimeCatalogBuildInventoryV1()]) {
      const message = withCatalog(undefined, () => { try { refuse(); } catch (error) { return (error as Error).message; } return ""; });
      expect(message).toContain("SEMIO_PLUGIN_CATALOG is not set");
      expect(message).toContain("SEMIO_PLUGIN_CATALOG ist nicht gesetzt");
    }
  });
  test("a catalog-free caller still receives the empty neutral catalog", () => {
    expect(withCatalog(undefined, () => readGeneratedCatalogProjection())).toEqual({ entries: [], playgrounds: [] });
  });
  test("a supplied root is read exactly like the permissive reader", () => {
    withCatalog(generatedDir, () => {
      expect(requiredRuntimeCatalogProjectionRootV1()).toBe(generatedDir);
      expect(readRequiredCatalogProjectionV1()).toEqual(readGeneratedCatalogProjection(generatedDir));
      expect(runtimeCatalogBuildInventoryV1()).toEqual(catalogBuildInventoryV1(readGeneratedCatalogProjection(generatedDir)));
    });
  });
});
