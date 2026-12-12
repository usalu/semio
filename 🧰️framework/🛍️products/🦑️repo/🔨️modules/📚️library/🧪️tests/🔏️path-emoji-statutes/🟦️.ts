import { requireRecord, requireString, requireStringArray } from "@semio-tech/schema-validator-ts";
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import Ajv from "ajv";
import emojiRegex from "emoji-regex";
import picomatch from "picomatch";
import ts from "typescript";
import { parseTree, type Node as JsonNode, type ParseError } from "jsonc-parser";
import { createValidFileMatcher } from "next/dist/server/lib/find-page-file.js";
import { createTaxonomyPathMatcher } from "../../🔍️discovery/🎯️taxonomy-path-matching/🟦️.ts";
import { fixedDirectoryContractIdsForPath, fixedFilenameContractIdsForPath } from "../../🔍️discovery/⚖️fixed-contract-resolution/🟦️.ts";
import { loadCatalogTaxonomy, semanticDirectoryKindId, validateTaxonomy } from "../../🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { mutationDomainOwnersProblems, mutationCatalogSourceOwnersProblems } from "../../🔍️discovery/👥️mutation-owner-rules/🟦️.ts";
import { mutationOwnerIdentity, mutationOwnerRelativePath, mutationCatalogSourceOwner } from "../../🔍️discovery/🪪️mutation-owner-identity/🟦️.ts";
import { semanticManifestFilenameForCollection, subsetDirectoryNameForId, subsetIdForDirectoryName, mutationPayloadSchemaRelativePath } from "../../🔍️discovery/🗂️file-kind-resolution/🟦️.ts";
import { semanticProjectionCatalogProblems } from "../../🔍️discovery/🗃️owned-file-projection/🟦️.ts";
import { pathEmojiStatuteFindings, reservedDocumentationBasename } from "@semio-tech/framework/identity/path";
import { leadingEmojiIdentity } from "@semio-tech/framework/identity/grapheme";
import { pathBudgetFitsWithReserve, pathBudgetStatement } from "../../🔍️discovery/📏️path-budget/🟦️.ts";
import { mutationFixturesDeclaredByFeature } from "../../🔍️discovery/🥒️mutation-fixture-coverage/🟦️.ts";
import { foldMutationCaseName, parseMutationLeafCaseTable } from "../../🔍️discovery/🗂️mutation-leaf-case-table/🟦️.ts";
import { TAXONOMY_RELATIVE_PATH } from "../../🧹️normalization/🔣️taxonomy/🟦️.ts";
import { inventoryTaxonomySources } from "../../🧹️normalization/🚪️source-admission/📁️io/🟦️.ts";
import { mutationOwnerRootHoldsDescriptors } from "../../🧹️normalization/🗺️artifact-projection-catalogs/🟦️.ts";
import { jsonDocumentDuplicateKeys } from "../../🧬️schema/🔣️json-document/🟦️.ts";
import { mutationPayloadSchemaProblems, mutationPayloadSchemaDocumentProblems } from "../../🔍️discovery/📄️implementation-findings/🟦️.ts";
import { semanticExactOwnedFileCatalog } from "../../🔍️discovery/✅️owned-file-approvals/🟦️.ts";
import type { SemanticDescendantDirectoryNode, SemanticDescendantKindFileNode, SemanticDescendantNode, SemanticExactDescendantContract } from "../../🔍️discovery/📜️taxonomy-contracts/🟦️.ts";
import { mutationCatalogProblems } from "../../../🧪️test/📦️packages/🟦️typescript/🟦️.ts";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import { normalizationEngineDeclarations } from "../../🧹️normalization/🧪️support/🏗️source-services/🟦️.ts";

const root = import.meta.dir;

/** 🔣️ One emoji spelling the statute fixture declares, with whether the taxonomy must admit it as an identity. */
interface TaxonomyEmojiIdentityCase {
  readonly emoji: string;
  readonly expected: boolean;
}

/** 🧱️ Proves an exclusive-alternative leaf is one of the two kind-identified node shapes before its ancestry is read. */
function kindIdentifiedNode(node: SemanticDescendantNode): SemanticDescendantDirectoryNode | SemanticDescendantKindFileNode {
  if (!("kindId" in node)) throw new Error(`exclusive alternative leaf carries no kind identity: ${JSON.stringify(node)}`);
  return node;
}

/** 🧬️ Reads one descendant contract and proves it is the exact (non-catalog) variant before use. */
function exactDescendantContract(taxonomy: ReturnType<typeof loadCatalogTaxonomy>, id: string): SemanticExactDescendantContract {
  const contract = taxonomy.semanticDescendantContracts[id];
  if (!contract || "contractKind" in contract) throw new Error(`${id} is not an exact semantic descendant contract`);
  return contract;
}
const fixture = JSON.parse(readFileSync(join(root, "../🧫️fixtures/🔏️path-emoji-statutes/🔣️.json"), "utf8"));


test("mutation catalogs resolve only explicitly registered same-artifact and same-standard source owners", () => {
  const contract = fixture.mutationCatalogSourceOwnership, sourceRoot = `${contract.source}/🧬️schema/🧬️mutations`;
  for (const row of contract.cases) {
    const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [sourceRoot]: contract.domains }, mutationCatalogSourceOwners: { [row.owner]: row.source } };
    const parts = row.owner.split("/"), target = row.source.split("/");
    const oracle = picomatch("*/🏅️standards/🔖️1/🪆️subsets/*")(row.owner) && parts.length === 5 && parts.every((part: string) => part !== "." && part !== "..") && parts.slice(0, 4).join("/") === target.slice(0, 4).join("/") && row.owner !== row.source && row.source === contract.source;
    expect(oracle, row.id).toBe(row.valid);
    expect(mutationCatalogSourceOwnersProblems(taxonomy).length === 0, row.id).toBe(row.valid);
    expect(mutationCatalogSourceOwner(row.owner, taxonomy), row.id).toBe(row.valid ? row.source : null);
  }
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [sourceRoot]: contract.domains }, mutationCatalogSourceOwners: { [contract.catalog]: contract.source } };
  expect(mutationCatalogSourceOwner(contract.source, taxonomy)).toBe(contract.source);
  expect(mutationCatalogSourceOwner(`${contract.catalog}/✏️editor`, taxonomy)).toBe(`${contract.catalog}/✏️editor`);
  const chained = { ...taxonomy, mutationCatalogSourceOwners: { ...taxonomy.mutationCatalogSourceOwners, [contract.source]: contract.catalog } };
  expect(mutationCatalogSourceOwnersProblems(chained).length).toBeGreaterThan(0);
  const vectors = [
    { mutationId: "create-camera", sourceMutationDirectoryName: "🌱️create", mutationDirectoryName: "🌱️create", scenarios: [{ id: "applied", directoryName: "✅️applied" }] },
    { mutationId: "create-node", sourceMutationDirectoryName: "🌱️create", mutationDirectoryName: "🌱️create", scenarios: [{ id: "applied", directoryName: "🌱️applied" }] },
    { mutationId: "reorder-cameras", sourceMutationDirectoryName: "🔀️reorder", mutationDirectoryName: "🔀️reorder", scenarios: [{ id: "applied", directoryName: "🔀️applied" }] }
  ];
  expect(semanticProjectionCatalogProblems([{ ownerPath: contract.catalog, catalogId: "camera", vectors }], taxonomy)).toEqual([]);
  const catalog = { id: "camera", capability: "mutation", standardDirectoryName: "🔖️1", subsetDirectoryName: "✳️camera", kinds: vectors.map((vector) => vector.mutationId), vectors };
  expect(mutationCatalogProblems(catalog, contract.catalog, taxonomy)).toEqual([]);
  expect(mutationCatalogProblems({ ...catalog, vectors: [{ ...vectors[0], mutationId: "create-unknown" }] }, contract.catalog, taxonomy).some((problem) => problem.includes("registered domain-operation"))).toBe(true);
  expect(mutationCatalogProblems({ ...catalog, vectors: [{ ...vectors[0], scenarios: [{ id: "applied", directoryName: "🌱️✅️applied" }] }] }, contract.catalog, taxonomy).some((problem) => problem.includes("canonical NFC test-case"))).toBe(true);
  expect(semanticProjectionCatalogProblems([{ ownerPath: contract.catalog, catalogId: "camera", vectors: [{ ...vectors[0], mutationId: "create-unknown" }] }], taxonomy).some((problem) => problem.includes("registered domain-operation"))).toBe(true);
});

test("mutation vector discovery audits exact grouped owners and declared scenario names across catalogs", () => {
  const contract = fixture.mutationCatalogSourceOwnership, sourceRoot = `${contract.source}/🧬️schema/🧬️mutations`;
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [sourceRoot]: contract.domains }, mutationCatalogSourceOwners: { [contract.catalog]: contract.source } };
  const source = readFileSync(resolve(root, "../../../🧪️test/📃️case-contract/🟦️.ts"), "utf8");
  const syntax = ts.createSourceFile("test.ts", source, ts.ScriptTarget.Latest, true);
  const definition = syntax.statements.filter(ts.isFunctionDeclaration).find((node) => node.name?.text === "mutationVectorRegistryBreaches")!;
  const camera = { mutationId: "create-camera", sourceMutationDirectoryName: "🌱️create", mutationDirectoryName: "🌱️create", scenarios: [{ id: "applied", directoryName: "✅️applied" }] };
  const node = { ...camera, mutationId: "create-node", scenarios: [{ id: "applied", directoryName: "🌱️applied" }] };
  const catalog = { id: "camera", capability: "mutation", standardDirectoryName: "🔖️1", subsetDirectoryName: "✳️camera", kinds: ["create-camera"], vectors: [camera] };
  const other = { ...catalog, id: "node", subsetDirectoryName: "✳️any", kinds: ["create-node"], vectors: [node] };
  const registry = { contributions: [{ owner: contract.catalog, manifestPath: `${contract.catalog}/🔮️oracles/🔣️.json`, mutationCatalogs: [catalog] }, { owner: contract.source, manifestPath: `${contract.source}/🔮️oracles/🔣️.json`, mutationCatalogs: [other] }] };
  const sourceCases = [`${sourceRoot}/🎥️camera/🌱️create/🧪️tests/✅️applied`, `${sourceRoot}/🌳️node/🌱️create/🧪️tests/🌱️applied`];
  const fixtureCases = [`${contract.source}/🧪️tests/🧫️fixtures/🧬️mutations/🎥️camera/🌱️create/✅️applied`, `${contract.source}/🧪️tests/🧫️fixtures/🧬️mutations/🌳️node/🌱️create/🌱️applied`];
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    const nodes = new Set([...sourceCases, ...fixtureCases].flatMap((path) => path.split("/").map((_part, index, parts) => parts.slice(0, index + 1).join("/"))));
    for (const path of sourceCases) nodes.add(`${path}/🦀️.rs`);
    const checked: string[] = [];
    const support = { join, relative, sep: "/", basename, testTaxonomy: () => taxonomy, testImplementationFilenames: () => ["🦀️.rs"], mutationCatalogProblems, mutationCatalogSourceOwner, mutationOwnerRelativePath, existsSync: (path: string) => nodes.has(path), lstatSync: (path: string) => ({ isDirectory: () => nodes.has(path) && !path.endsWith("/🦀️.rs") }), readdirSync: (path: string) => sourceCases.includes(path) ? [{ name: "🦀️.rs", isFile: () => true }] : [], childDirectories: (path: string) => [...nodes].filter((node) => dirname(node) === path && !node.endsWith("/🦀️.rs")).map((node) => basename(node)), bundleBreach: (path: string) => { checked.push(path); return null; }, breach: (_statute: string, id: string, scope: string) => ({ id, scope }) };
    const audit = new Function(...Object.keys(support), `${compile(definition.getText(syntax).replace(/^export /u, ""))}\nreturn mutationVectorRegistryBreaches;`)(...Object.values(support));
    expect(audit(".", registry, taxonomy)).toEqual([]);
    expect(checked.sort()).toEqual(fixtureCases.sort());
    const unregisteredFixture = `${contract.source}/🧪️tests/🧫️fixtures/🧬️mutations/🎥️camera/🛸️unregistered/🛸️applied`;
    for (const path of unregisteredFixture.split("/").map((_part, index, parts) => parts.slice(0, index + 1).join("/"))) nodes.add(path);
    expect(audit(".", registry, taxonomy).some((row: { id: string }) => row.id === "mutation-vector-unregistered")).toBe(true);
    nodes.delete(sourceCases[0]);
    expect(audit(".", registry, taxonomy).some((row: { id: string }) => row.id === "mutation-vector-missing")).toBe(true);
  }
}, 30_000);
test("normalization reads explicit catalogs and canonicalizes both mutation pair roots", () => {
  const contract = fixture.mutationCatalogSourceOwnership, sourceRoot = `${contract.source}/🧬️schema/🧬️mutations`;
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [sourceRoot]: contract.domains }, mutationCatalogSourceOwners: { [contract.catalog]: contract.source } };
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const syntax = ts.createSourceFile("normalization.ts", source, ts.ScriptTarget.Latest, true);
  const names = ["requireTaxonomyValue", "projectionCatalogVectors", "projectionCatalogEntryForSubset", "projectionCatalogsForMutationSource", "canonicalProjectedMutationOwner", "normalizeMutationCasePairs", "fixtureCoverageOf", "entrySubtree", "entrySubtreeIndexes"];
  const definitions = names.map((name) => syntax.statements.find((node) => ts.isFunctionDeclaration(node) ? node.name?.text === name : ts.isVariableStatement(node) && node.declarationList.declarations.some((declaration) => declaration.name.getText(syntax) === name)));
  expect(definitions.every(Boolean)).toBe(true);
  const entries = new Map<string, any>(), documents = new Map<string, string>();
  for (const [owner, mutationId] of [[contract.source, "create-node"], [contract.catalog, "create-camera"]]) {
    const path = `${owner}/🔮️oracles/🔣️.json`;
    entries.set(path, { sourcePath: path, normalizedPath: path, nodeKind: "file", fileKind: "json", violations: [] });
    documents.set(path, JSON.stringify({ mutationCatalogs: [{ id: mutationId, capability: "mutation", standardDirectoryName: "🔖️1", subsetDirectoryName: basename(owner), kinds: [mutationId], vectors: [{ mutationId, sourceMutationDirectoryName: "🌱️create", mutationDirectoryName: "🌱️create", scenarios: [{ id: "applied", directoryName: "✅️applied" }] }] }] }));
  }
  const scenarioSources = [
    { mutationId: "create-camera", owner: "🎥️camera/🌱️create" },
    { mutationId: "create-node", owner: "🌳️node/🌱️create" },
  ].map((row) => ({ artifactRoot: "🗿️sample", artifactId: "sample", standardVersion: "1", standardDirectoryName: "🔖️1", subsetId: "any", subsetDirectoryName: "✳️any", mutationId: row.mutationId, mutationDirectoryName: "🌱️create", sourceScenarioId: "sample", sourceScenarioDirectoryName: "📨️sample", subsetRoot: contract.source, mutationRoot: `${sourceRoot}/${row.owner}`, scenarioRoot: `${sourceRoot}/${row.owner}/🧪️tests/📨️sample`, fixtureSourceRoot: `${contract.source}/🧪️tests/🧫️fixtures/🧬️mutations/${row.owner}/📨️sample`, expectedImplementationRoot: `${sourceRoot}/${row.owner}/🧪️tests/✅️applied`, expectedFixtureRoot: `${contract.source}/🧪️tests/🧫️fixtures/🧬️mutations/${row.owner}/✅️applied` }));
  for (const row of scenarioSources) for (const [path, nodeKind, fileKind] of [[row.mutationRoot, "directory", null], [row.scenarioRoot, "directory", null], [`${row.scenarioRoot}/🦀️.rs`, "file", "rust-source"], [row.fixtureSourceRoot, "directory", null], [`${row.fixtureSourceRoot}/🔣️.json`, "file", "json"]] as const) entries.set(path, { sourcePath: path, normalizedPath: path, nodeKind, fileKind, violations: [] });
  const inspectedRoots: string[] = [];
  const support = { basename, dirname, Buffer, existsSync: (path: string) => documents.has(path), splitLeadingEmoji: leadingEmojiIdentity, mutationOwnerRelativePath, mutationCatalogSourceOwner, mutationCatalogSourceOwnersProblems, absolutePath: (_root: string, path: string) => path, readFileSync: (path: string) => documents.get(path), requireRecord, requireString, requireStringArray, canonicalProjectedMemberName: (name: string) => name, projectionSourceAt: (path: string) => scenarioSources.find((row) => row.scenarioRoot === path) ?? null, mutationDescendantContract: () => ({ pathBudgetReserve: { utf16Units: 0 } }), pathBudgetFitsWithReserve, pathBudgetStatement, mutationFixturesDeclaredByFeature, foldMutationCaseName, parseMutationLeafCaseTable, projectionBundleProblem: (row: { scenarioRoot: string }) => { inspectedRoots.push(row.scenarioRoot); return null; }, setProjectedPath: (entry: any, path: string) => { entry.normalizedPath = path; }, violation: (code: string, path: string, detail: string) => ({ code, path, detail }) };
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    inspectedRoots.length = 0;
    const readers = new Function(...Object.keys(support), `${compile(definitions.map((node) => node!.getText(syntax)).join("\n"))}\nreturn {catalogs: projectionCatalogsForMutationSource, owner: canonicalProjectedMutationOwner, normalize: normalizeMutationCasePairs};`)(...Object.values(support));
    const catalogs = readers.catalogs(".", entries, contract.source, { discoverySchema: taxonomy });
    expect(catalogs.map((catalog: any) => catalog.owner).sort()).toEqual([contract.source, contract.catalog].sort());
    expect(catalogs.flatMap((catalog: any) => catalog.vectors).map((vector: any) => vector.mutationId).sort()).toEqual(["create-camera", "create-node"]);
    expect(catalogs.every((catalog: any) => !catalog.error)).toBe(true);
    const normalized = structuredClone(entries);
    readers.normalize(".", "🗿️sample", normalized, new Map(), { schema: taxonomy, discoverySchema: taxonomy });
    for (const row of scenarioSources) {
      expect(normalized.get(row.scenarioRoot).normalizedPath).toBe(row.expectedImplementationRoot);
      expect(normalized.get(row.fixtureSourceRoot).normalizedPath).toBe(row.expectedFixtureRoot);
    }
    expect(inspectedRoots.sort()).toEqual(scenarioSources.flatMap((row) => [row.scenarioRoot, row.fixtureSourceRoot]).sort());
    expect([...normalized.values()].flatMap((entry: any) => entry.violations)).toEqual([]);
    expect(readers.owner("🌱️create", "create-camera", contract.catalog, { discoverySchema: taxonomy })).toBe("🎥️camera/🌱️create");
    expect(readers.owner("🌱️create", "create-unknown", contract.catalog, { discoverySchema: taxonomy })).toBeNull();
    const capturedDocuments = new Map(documents);
    documents.clear();
    expect(readers.catalogs(".", new Map(), contract.source, { discoverySchema: taxonomy }).every((catalog: any) => Boolean(catalog.error))).toBe(true);
    for (const [path, document] of capturedDocuments) documents.set(path, document);
    const malformed = { ...taxonomy, mutationCatalogSourceOwners: { [contract.catalog]: `${contract.source}/✏️editor` } };
    expect(() => readers.catalogs(".", entries, contract.source, { discoverySchema: malformed })).toThrow();
  }
}, 30_000);

test("glTF generator follows exact fixture-manifest roles and handpicked file coordinates", () => {
  const contract = fixture.gltfFixtureCoordinates, repoRoot = resolve(root, "../../../../../../..");
  const source = readModuleTreeSource(join(repoRoot, contract.owner, "🏭️generator/📜️script.ts"));
  const syntax = ts.createSourceFile("script.ts", source, ts.ScriptTarget.Latest, true);
  const definition = syntax.statements.filter(ts.isFunctionDeclaration).find((node) => node.name?.text === "gltfFixtureOutputPaths");
  expect(definition).toBeDefined();
  const operations = new Set<string>();
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "recipe") {
      const value = node.arguments[1]!;
      if (ts.isStringLiteral(value)) operations.add(value.text.split("-")[0]!);
      else if (ts.isTemplateExpression(value)) operations.add(value.head.text.split("-")[0]!);
      else throw Error("Recipe operation vocabulary must be explicit");
    }
    ts.forEachChild(node, visit);
  };
  visit(syntax);
  expect([...operations].sort()).toEqual(contract.contextualOperations);
  const catalogDir = join(repoRoot, contract.owner, "🔮️oracles");
  const live = JSON.parse(readFileSync(join(catalogDir, "🔣️.json"), "utf8"));
  expect(parseTree(JSON.stringify(live.testEvidence))?.type).toBe("array");
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    const paths = new Function("basename", "dirname", "isAbsolute", "join", "relative", "resolve", "leadingEmojiIdentity", `${compile(definition!.getText(syntax).replace(/^export /u, ""))}\nreturn gltfFixtureOutputPaths;`)(basename, dirname, isAbsolute, join, relative, resolve, leadingEmojiIdentity);
    for (const item of contract.cases) {
      const record = { id: contract.id, files: item.paths.map((path: string, index: number) => ({ role: index === 0 ? "expected-before-gltf" : "expected-after-gltf", path })) };
      if (item.valid) {
        for (const path of item.paths) expect(picomatch(contract.pathShapes)(relative(resolve(catalogDir, "../.."), resolve(catalogDir, path)).replaceAll("\\", "/"))).toBe(true);
        expect(paths([record], contract.id, catalogDir, contract.contextualOperations)).toEqual({ before: resolve(catalogDir, item.paths[0]), after: resolve(catalogDir, item.paths[1]) });
        expect(paths([record], contract.id, catalogDir, contract.contextualOperations, "scratch")).toEqual({ before: join("scratch", contract.id, basename(item.paths[0])), after: join("scratch", contract.id, basename(item.paths[1])) });
        expect(() => paths([record, record], contract.id, catalogDir, contract.contextualOperations)).toThrow();
        expect(() => paths([record], "../escape", catalogDir, contract.contextualOperations)).toThrow();
        expect(() => paths([{ ...record, files: [...record.files, record.files[0]] }], contract.id, catalogDir, contract.contextualOperations)).toThrow();
      } else expect(() => paths([record], contract.id, catalogDir, contract.contextualOperations)).toThrow();
    }
    const current = paths(live.testEvidence, contract.id, catalogDir, contract.contextualOperations);
    for (const file of live.testEvidence.find((record: { id: string }) => record.id === contract.id).files) {
      const target = file.role === "expected-before-gltf" ? current.before : current.after;
      const bytes = readFileSync(target);
      expect(bytes.byteLength).toBe(file.bytes);
      expect(`sha256:${new Bun.CryptoHasher("sha256").update(bytes).digest("hex")}`).toBe(file.sha256);
    }
  }
  expect(source.includes("gltfFixtureOutputPaths(catalog.testEvidence, id, catalogDir, contextualOperations, outRoot)")).toBe(true);
  expect(source.includes('join(dir, "before.gltf")')).toBe(false);
});

test("logo animation uses all six explicitly handpicked keyframe paths in order", () => {
  const source = readFileSync(resolve(root, "../../../../../../..", "🧰️framework/🔨️modules/🖼️assets/🪧️logos/🏗️builder/🎞️animation/🟦️.ts"), "utf8");
  const syntax = ts.createSourceFile("script.ts", source, ts.ScriptTarget.Latest, true);
  const definition = syntax.statements.filter(ts.isFunctionDeclaration).find((node) => node.name?.text === "logoKeyframePaths");
  expect(definition).toBeDefined();
  expect(fixture.assetLogoKeyframes.every(picomatch("🎞️animation/*/🖋️vector.svg"))).toBe(true);
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    const paths = new Function("join", `${compile(definition!.getText(syntax).replace(/^export /u, ""))}\nreturn logoKeyframePaths;`)(join);
    expect(paths("logos")).toEqual(fixture.assetLogoKeyframes.map((path: string) => join("logos", path)));
  }
});

test("generated asset documentation keeps README literal without rewriting frozen owner evidence", () => {
  const taxonomy = loadCatalogTaxonomy(), contract = fixture.assetDocumentation;
  expect(taxonomy.generatorContracts[contract.generatorId].outputRoots.some((row) => row.path === contract.outputPath)).toBe(true);
  const evidence = taxonomy.semanticOwnedFileProjectionContracts["readme-license-owner-leaves-v1"];
  if (evidence?.contractKind !== "exact-owner-path-catalog") throw new Error("readme-license-owner-leaves-v1 is not the exact owner-path catalog contract");
  const repoRoot = resolve(root, "../../../../../../..");
  const before = readFileSync(join(repoRoot, evidence.authorityCatalogPath));
  const catalog = semanticExactOwnedFileCatalog(repoRoot, taxonomy);
  expect(catalog?.entries.some((row) => row.sourcePath === contract.outputPath)).toBe(true);
  expect(readFileSync(join(repoRoot, evidence.authorityCatalogPath))).toEqual(before);
  expect(parseTree(before.toString("utf8"))?.type).toBe("object");
  const source = readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts"), "utf8");
  const syntax = ts.createSourceFile("script.ts", source, ts.ScriptTarget.Latest, true);
  const definition = syntax.statements.filter(ts.isFunctionDeclaration).find((node) => node.name?.text === "renderCatalogReadme")!.getText(syntax);
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    const render = new Function("join", `${compile(definition)}\nreturn renderCatalogReadme;`)(join);
    expect(render(dirname(contract.outputPath), []).path).toBe(contract.outputPath);
  }
});

test("asset SVG identities preserve handpicked paths independently of language bindings", () => {
  const source = readFileSync(resolve(root, "../../../../../../..", "🧰️framework/🔨️modules/🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts"), "utf8");
  const definition = source.match(/^export function catalogSvgSources\([\s\S]*?^\}/mu)?.[0];
  expect(definition).toBeDefined();
  for (const row of fixture.assetIconPaths) {
    const entries = row.paths.map((path: string) => {
      const parts = path.split("/");
      if (!picomatch("**/*.svg")(path) || /[\\:]/u.test(path)) return null;
      for (const part of parts) {
        const identity = part.replaceAll("\uFE0F", "").match(emojiRegex())?.[0];
        if (!identity || !part.replaceAll("\uFE0F", "").startsWith(identity)) return null;
        const tail = part.replaceAll("\uFE0F", "").slice(identity.length);
        if (!/^[a-zA-Z0-9]+(?:[-_][a-zA-Z0-9]+)*(?:\.svg)?$/u.test(tail)) return null;
      }
      return { id: parts.at(-1)!.replaceAll("\uFE0F", "").replace(emojiRegex(), "").slice(0, -4), path };
    });
    const oracle = entries.some((entry: unknown) => entry === null) || new Set(entries.map((entry: any) => entry?.id)).size !== entries.length ? null : entries;
    expect(oracle).toEqual(row.expected);
    for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } }).outputText]) {
      const parse = new Function("leadingEmojiIdentity", `${compile(definition!.replace(/^export /u, ""))}\nreturn catalogSvgSources;`)(leadingEmojiIdentity);
      if (row.expected === null) expect(() => parse(row.paths)).toThrow();
      else expect(parse(row.paths)).toEqual(row.expected);
    }
  }
});

test("Rust icon bindings retain the source path and the public identity separately", () => {
  const repoRoot = resolve(root, "../../../../../../..");
  const sources = ["🧰️framework/🔨️modules/🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🏗️builder/📽️projection/🟦️.ts"].map((path) => ts.createSourceFile(path, readFileSync(join(repoRoot, path), "utf8"), ts.ScriptTarget.Latest, true));
  const functionSource = (name: string): string => sources.flatMap((syntax) => syntax.statements.filter(ts.isFunctionDeclaration).filter((node) => node.name?.text === name).map((node) => node.getText(syntax).replace(/^export /u, "")))[0]!;
  for (const row of fixture.assetIconPaths.filter((row: any) => row.expected !== null)) {
    const icons = Object.fromEntries(row.expected.map(({ id }: { id: string }) => [id, `<svg id="${id}" />`]));
    for (const [renderer, mirror] of [["renderRust", "🖼️icon_svgs"], ["renderRustMetabolism", null]] as const) {
      const definitions = ["iconIdToRustVariant", "escapeRustString", renderer].map(functionSource).join("\n");
      const expected = mirror === null ? [] : row.expected.map(({ id, path }: { id: string; path: string }) => ({ path: join("output", mirror, path), content: icons[id] })).sort((left: any, right: any) => left.path.localeCompare(right.path));
      for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
        const render = new Function("join", `${compile(definitions)}\nreturn ${renderer};`)(join);
        const artifacts = render(icons, "output", row.expected);
        expect(artifacts.filter((artifact: any) => artifact.path.endsWith(".svg")).sort((left: any, right: any) => left.path.localeCompare(right.path))).toEqual(expected);
        const binding = artifacts.find((artifact: any) => artifact.path.endsWith(".rs")).content;
        expect(binding).not.toContain("include_str!");
        for (const { id } of row.expected) expect(binding).toContain(`#[serde(rename = "${id}")]`);
      }
    }
  }
});

test("descriptor-linked payload schemas stay inside their exact owner with handpicked paths", () => {
  const contract = fixture.mutationPayloadOwnership;
  for (const row of contract.cases) {
    const target = `${contract.owner}/${row.path}`, ancestor = dirname(target);
    const state = (path: string) => path === target ? { kind: row.state, content: JSON.stringify(contract.document) } : { kind: row.linkedAncestor && path === ancestor ? "symlink" : "directory", repositoryBoundary: row.repositoryBoundary && path === ancestor };
    const oracle = !/[\\:#\u0000-\u001F]/u.test(row.path) && !row.path.startsWith("/") && row.path.split("/").every((part: string) => part !== ".." && part !== "." && part !== "") && picomatch("**/*.json")(row.path) && row.state === "file" && !row.linkedAncestor && !row.repositoryBoundary;
    expect(oracle, row.path).toBe(row.expected);
    expect(mutationPayloadSchemaProblems(contract.owner, row.path, state).length === 0, row.path).toBe(row.expected);
  }
});

test("payload authority validates actual Draft-07 schema shape against Ajv", () => {
  const ajv = new Ajv({ strict: false });
  for (const row of fixture.mutationPayloadOwnership.documents) {
    const declaresDialect = typeof row.value === "object" && row.value !== null && !Array.isArray(row.value) && row.value.$schema === "http://json-schema.org/draft-07/schema#";
    const oracle = declaresDialect && ajv.validateSchema(row.value) === true;
    expect(oracle, JSON.stringify(row.value)).toBe(row.expected);
    expect(mutationPayloadSchemaDocumentProblems(row.value).length === 0, JSON.stringify(row.value)).toBe(row.expected);
  }
});

test("TSV mutation payload schemas resolve with camel-case language-neutral contracts", () => {
  const mutations = resolve(root, "../../../../../../..", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
  const cases: readonly { directory: string; tag: string; positive: Record<string, unknown>; negative: Record<string, unknown> }[] = fixture.tsvMutationPayloadCases;
  const ajv = new Ajv({ strict: false });
  const payloadRelative = mutationPayloadSchemaRelativePath(loadCatalogTaxonomy());
  ajv.addSchema(JSON.parse(readFileSync(join(dirname(mutations), "📸️snapshot/🔣️.json"), "utf8")));
  for (const row of cases) {
    const owner = join(mutations, row.directory);
    const descriptor = JSON.parse(readFileSync(join(owner, "🔣️.json"), "utf8"));
    expect(descriptor.payloadSchema, row.directory).toBe(payloadRelative);
    if (typeof descriptor.payloadSchema !== "string") throw new Error(`Missing payload schema: ${row.directory}`);
    const schemaPath = join(owner, descriptor.payloadSchema);
    expect(existsSync(schemaPath), row.directory).toBe(true);
    const schema = JSON.parse(readFileSync(schemaPath, "utf8"));
    
    
    const validate=ajv.compile(schema);expect(validate(row.positive),row.directory).toBe(true);expect(validate(row.negative),row.directory).toBe(false);
    
    expect(readFileSync(join(owner, "🦀️.rs"), "utf8"), row.directory).toContain('#[value(rename_all = "camelCase")]');
  }
  const aggregate = ajv.compile(JSON.parse(readFileSync(join(mutations, "🔣️.json"), "utf8")));
  for (const row of cases) {
    expect(aggregate({ mutation: row.tag, ...row.positive }), row.directory).toBe(true);
    expect(aggregate(row.positive), row.directory).toBe(false);
    expect(aggregate({ mutation: row.tag, ...row.negative }), row.directory).toBe(false);
    expect(aggregate({ mutation: "undeclared", ...row.positive }), row.directory).toBe(false);
  }
  const oracle = JSON.parse(readFileSync(join(dirname(dirname(mutations)), "🔮️oracles/🔣️.json"), "utf8"));
  const declared = oracle.mutationManifests.flatMap((manifest: any) => manifest.mutations).filter((mutation: any) => cases.some((row) => row.directory.endsWith(mutation.id)));
  expect(declared.map((mutation: any) => mutation.id).sort()).toEqual(["insert-row", "remove-row", "set-cell", "set-line-ending", "set-trailing-newline"]);
  expect(declared.every((mutation: any) => mutation.payloadSchema === payloadRelative)).toBe(true);
});

test("payload schema authority rejects duplicate decoded JSON members", () => {
  const contract = fixture.mutationPayloadOwnership, ajv = new Ajv({ strict: false });
  const payloadRelative = mutationPayloadSchemaRelativePath(loadCatalogTaxonomy());
  for (const row of contract.rawDocuments) {
    const errors: ParseError[] = [], tree = parseTree(row.content, errors, { disallowComments: true, allowTrailingComma: false });
    const uniqueMembers = (node: JsonNode): boolean => (node.type !== "object" || new Set(node.children?.map((child) => child.children?.[0]?.value)).size === node.children?.length) && (node.children ?? []).every(uniqueMembers);
    const oracle = errors.length === 0 && tree !== undefined && uniqueMembers(tree) && ajv.validateSchema(JSON.parse(row.content));
    expect(Boolean(oracle)).toBe(row.expected);
    const target = `${contract.owner}/${payloadRelative}`;
    expect(mutationPayloadSchemaProblems(contract.owner, payloadRelative, (path) => path === target ? { kind: "file", content: row.content } : { kind: "directory" }).length === 0).toBe(row.expected);
  }
});

test("normalization validates descriptor authority for flat and grouped owners without schema moves", () => {
  const taxonomy = loadCatalogTaxonomy(), contract = fixture.mutationPayloadOwnership;
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const definition = source.match(/^function validateMutationPayloadSchemas\([\s\S]*?^\}/mu)?.[0];
  expect(definition).toBeDefined();
  const mutationRoot = "🗿️fixture/🧬️schema/🧬️mutations";
  const owners = [`${mutationRoot}/🌱️create-access-rule`, `${mutationRoot}/🔑️access-rule/🌱️create`];
  for (const owner of owners) for (const row of contract.cases) {
    const discoverySchema = { ...taxonomy, mutationDomainOwners: owner === owners[1] ? { [mutationRoot]: fixture.mutationDomainContract.domains } : {} };
    const descriptorPath = `${owner}/🔣️.json`, target = `${owner}/${row.path}`;
    const descriptor = { schemaVersion: 1, owner, semanticKind: "create-access-rule", payloadSchema: row.path, requiredLanguageSurfaces: ["json-schema"] };
    const documents = new Map([[descriptorPath, JSON.stringify(descriptor)], [target, JSON.stringify(contract.document)]]);
    const entries = new Map<string, any>();
    for (const path of [descriptorPath, target]) {
      const parts = path.split("/");
      for (let index = 1; index < parts.length; index++) {
        const ancestor = parts.slice(0, index).join("/");
        entries.set(ancestor, { sourcePath: ancestor, normalizedPath: ancestor, nodeKind: row.linkedAncestor && ancestor === dirname(target) ? "symlink" : "directory", violations: [] });
      }
    }
    entries.set(descriptorPath, { sourcePath: descriptorPath, normalizedPath: descriptorPath, nodeKind: "file", violations: [] });
    if (row.state !== "absent") entries.set(target, { sourcePath: target, normalizedPath: target, nodeKind: row.state, violations: [] });
    const support = { basename, dirname, Buffer, jsonDocumentDuplicateKeys, mutationOwnerIdentity, mutationOwnerRootHoldsDescriptors, mutationPayloadSchemaProblems, requireRecord, readFileSync: (path: string) => Buffer.from(documents.get(path)!), assertLexicalInputOutsideOpaque: (_root: string, path: string) => path, isExcluded: (path: string) => Boolean(row.repositoryBoundary && path === dirname(target)), violation: (code: string, path: string, detail: string) => ({ code, path, detail }) };
    for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
      const rows = structuredClone(entries);
      new Function(...Object.keys(support), `${compile(definition!)}\nreturn validateMutationPayloadSchemas;`)(...Object.values(support))(".", rows, { discoverySchema });
      expect(rows.get(descriptorPath).violations.length === 0, `${owner}/${row.path}`).toBe(row.expected);
      expect([...rows.values()].every((entry) => entry.sourcePath === entry.normalizedPath)).toBe(true);
    }
  }
});

test("normalization requires one exact descriptor authority per admitted mutation owner", () => {
  const taxonomy = loadCatalogTaxonomy(), contract = fixture.mutationPayloadOwnership;
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const definition = source.match(/^function validateMutationPayloadSchemas\([\s\S]*?^\}/mu)![0];
  const mutationRoot = "🗿️fixture/🧬️schema/🧬️mutations", payloadRelative = mutationPayloadSchemaRelativePath(taxonomy);
  for (const owner of [`${mutationRoot}/🌱️create-access-rule`, `${mutationRoot}/🔑️access-rule/🌱️create`]) for (const row of contract.descriptors) {
    const discoverySchema = { ...taxonomy, mutationDomainOwners: owner.endsWith("/🌱️create") ? { [mutationRoot]: fixture.mutationDomainContract.domains } : {} };
    const descriptorPath = `${owner}/🔣️.json`, target = `${owner}/${payloadRelative}`, extra = `${owner}/🪪️descriptor.json`;
    const descriptor = { schemaVersion: 1, owner, semanticKind: "create-access-rule", payloadSchema: payloadRelative, requiredLanguageSurfaces: ["json-schema"] };
    const documents = new Map([[target, JSON.stringify(contract.document)]]);
    if (row.present) documents.set(descriptorPath, JSON.stringify(descriptor));
    if (row.extra !== "absent") documents.set(extra, JSON.stringify(row.extra === "descriptor" ? descriptor : contract.document));
    const authorityCount = [...documents.values()].map((content) => parseTree(content)!).filter((tree) => [["owner", owner], ["semanticKind", "create-access-rule"]].every(([key, value]) => tree.children?.some((property) => property.children?.[0]?.value === key && property.children?.[1]?.value === value))).length;
    expect(row.present && authorityCount === 1, row.id).toBe(row.expected);
    const entries = new Map<string, any>([[owner, { sourcePath: owner, normalizedPath: owner, nodeKind: "directory", violations: [] }], ...[...documents.keys()].map((path) => [path, { sourcePath: path, normalizedPath: path, nodeKind: "file", violations: [] }] as const)]);
    const segments = owner.split("/");
    for (let index = 1; index < segments.length; index++) {
      const path = segments.slice(0, index).join("/");
      entries.set(path, { sourcePath: path, normalizedPath: path, nodeKind: "directory", violations: [] });
    }
    for (const document of documents.keys()) {
      const parts = document.split("/");
      for (let index = segments.length + 1; index < parts.length; index++) {
        const path = parts.slice(0, index).join("/");
        entries.set(path, { sourcePath: path, normalizedPath: path, nodeKind: "directory", violations: [] });
      }
    }
    const support = { basename, dirname, Buffer, jsonDocumentDuplicateKeys, mutationOwnerIdentity, mutationOwnerRootHoldsDescriptors, mutationPayloadSchemaProblems, requireRecord, readFileSync: (path: string) => Buffer.from(documents.get(path)!), assertLexicalInputOutsideOpaque: (_root: string, path: string) => path, isExcluded: () => false, violation: (code: string, path: string, detail: string) => ({ code, path, detail }) };
    for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
      const rows = structuredClone(entries);
      new Function(...Object.keys(support), `${compile(definition)}\nreturn validateMutationPayloadSchemas;`)(...Object.values(support))(".", rows, { discoverySchema });
      expect([...rows.values()].every((entry) => entry.violations.length === 0), row.id).toBe(row.expected);
      expect([...rows.values()].every((entry) => entry.sourcePath === entry.normalizedPath)).toBe(true);
    }
  }
});

test("captured structural schema checks reject linked and unadmitted authority", () => {
  const contract = fixture.mutationPayloadOwnership, taxonomy = loadCatalogTaxonomy();
  const source = readFileSync(resolve(root, "../../🧹️normalization/🧬️mutation/📐️structural-reachability/🟦️.ts"), "utf8");
  const definitions = ["policyStructuralSource", "policyStructuralNodeState", "policyMutationPayloadSchemaProblems"].map((name) => source.match(new RegExp(`^export function ${name}\\([\\s\\S]*?^}`, "m"))![0].replace(/^export /u, "")).join("\n");
  for (const compile of [(code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code), (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText]) {
    const validate = new Function("mutationPayloadSchemaProblems", `${compile(definitions)}\nreturn policyMutationPayloadSchemaProblems;`)(mutationPayloadSchemaProblems);
    for (const row of contract.cases) {
      const target = `${contract.owner}/${row.path}`, parts = target.split("/");
      const directories = new Map(parts.slice(0, -1).map((_part: string, index: number) => [parts.slice(0, index + 1).join("/"), {}]));
      const contents = row.state === "file" ? new Map([[target, JSON.stringify(contract.document)]]) : new Map();
      if (row.state === "directory") directories.set(target, {});
      const observations = [{ sourcePath: target, observedKind: row.state }, ...(row.linkedAncestor ? [{ sourcePath: dirname(target), observedKind: "symlink" }] : []), ...(row.repositoryBoundary ? [{ sourcePath: dirname(target), observedKind: "directory", repositoryBoundary: "gitlink" }] : [])];
      expect(validate({ contents, directories, admission: { observations } }, contract.owner, row.path, taxonomy).length === 0, row.path).toBe(row.expected);
    }
  }
});

test("mutation catalogs declare one canonical implementation and fixture bundle pair", () => {
  const taxonomy = loadCatalogTaxonomy(), pair = taxonomy.mutationCatalogProjection;
  expect(pair.contractKind).toBe("canonical-mutation-case-pair");
  expect(pair.contractId).toBe("canonical-mutation-case-pair-v1");
  expect(pair.coverage).toBe("every-catalog-vector-has-one-fixture-bundle-with-declared-coverage");
  expect(pair.fixtureCoverage).toEqual({ implementationCase: pair.implementationDescendantContractId, exhaustiveCase: { featureFileKindId: "gherkin-feature", stepUriPrefix: "shared://🧬️mutations/", bundleFacetDirectoryNames: ["📸️snapshot", "🦠️mutation", "🔺️diff", "🎯️outcome"] }, fixtureRunner: { relativePath: "🧬️schema/🧬️mutations/🧪️tests/🗂️fixture-cases/🦀️.rs" }, leafCaseTable: { fileKindId: "json-case-table", casesField: "cases" } });
  expect(taxonomy.semanticPathProjectionContracts[pair.contractId]).toBeUndefined();
  expect(pair.implementationSegments.map((segment) => "literal" in segment ? segment.literal : segment.capture)).toEqual(["🏅️standards", "standardVersion", "🪆️subsets", "subsetId", "🧬️schema", "🧬️mutations", "mutationId", "🧪️tests", "scenarioId"]);
  expect(pair.fixtureSegments.map((segment) => "literal" in segment ? segment.literal : segment.capture)).toEqual(["🏅️standards", "standardVersion", "🪆️subsets", "subsetId", "🧪️tests", "🧫️fixtures", "🧬️mutations", "mutationId", "scenarioId"]);
  const implementation = exactDescendantContract(taxonomy, pair.implementationDescendantContractId), fixtureBundle = exactDescendantContract(taxonomy, pair.fixtureDescendantContractId);
  expect(implementation.realizedNodeCount).toBe(2);
  expect(implementation.requiredNodes.map((node) => node.nodeType)).toEqual(["directory", "file"]);
  expect(fixtureBundle.realizedNodeCount).toBe(12);
  expect(fixtureBundle.requiredNodes).toHaveLength(11);
  expect(fixtureBundle.exclusiveAlternatives.map((alternative) => ({ id: alternative.id, mode: alternative.mode, kinds: alternative.nodes.map((node) => kindIdentifiedNode(node).kindId), paths: alternative.nodes.map((node) => kindIdentifiedNode(node).pathSegments.map((segment) => segment.literal)) }))).toEqual([{ id: "diff-leaf", mode: "exactly-one", kinds: ["json", "absence-marker"], paths: [["🔺️diff"], ["🔺️diff"]] }]);
  expect(validateTaxonomy(taxonomy)).toEqual([]);
});

test("domain-owned mutations keep explicit identities with short unique operation siblings", () => {
  const contract = fixture.mutationDomainContract;
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [contract.root]: contract.domains } };
  
  expect(fixture["schemaVersion"]).toEqual(1);expect(fixture["gltfFixtureCoordinates"]["pathShapes"]).toEqual(["*/🧪️tests/🧫️fixtures/*/*.gltf","*/🧪️tests/🧫️fixtures/*/*/*.gltf"]);expect(fixture["assetDocumentation"]["generatorId"]).toEqual("assets-build");expect(fixture["assetDocumentation"]["outputPath"]).toEqual("🧰️framework/🔨️modules/🖼️assets/README.md");
  expect(mutationDomainOwnersProblems(taxonomy.mutationDomainOwners, fixture.genericEmojiIdentities)).toEqual([]);
  const explicit = Object.entries(contract.domains).flatMap(([domain, operations]) => Object.entries(operations as Record<string, string>).map(([operation, identity]) => ({ path: `${domain}/${operation}`, identity })));
  for (const row of contract.cases) {
    const oracle = explicit.find((entry) => picomatch(entry.path, { literalBrackets: true })(row.path))?.identity ?? null;
    expect(oracle, row.path).toBe(row.expected);
    expect(mutationOwnerIdentity(contract.root, row.path, taxonomy), row.path).toBe(row.expected);
    if (row.expected !== null) expect(mutationOwnerRelativePath(contract.root, row.expected, taxonomy)).toBe(row.path);
  }
  expect(mutationOwnerIdentity("🗿️other/🧬️schema/🧬️mutations", "🌱️create-access-rule", taxonomy)).toBe("create-access-rule");
  expect(mutationOwnerIdentity("🗿️other/🧬️schema/🧬️mutations", "🔑️access-rule/🌱️create", taxonomy)).toBeNull();
  expect(mutationOwnerRelativePath(contract.root, "change-unknown-name", taxonomy)).toBeNull();
  const duplicate = structuredClone(taxonomy.mutationDomainOwners);
  duplicate[contract.root]["🔑️access-rule"]["🌱️spawn"] = "spawn-access-rule";
  expect(mutationDomainOwnersProblems(duplicate, fixture.genericEmojiIdentities).some((problem) => problem.includes("duplicate"))).toBe(true);
  const wrongIdentity = structuredClone(taxonomy.mutationDomainOwners);
  wrongIdentity[contract.root]["🔑️access-rule"]["🌱️create"] = "create-privacy-requirement";
  expect(mutationDomainOwnersProblems(wrongIdentity, fixture.genericEmojiIdentities).length).toBeGreaterThan(0);
  for (const row of contract.invalidDefinitions) {
    const invalid = structuredClone(taxonomy.mutationDomainOwners) as Record<string, Record<string, Record<string, unknown>>>;
    invalid[contract.root]![row.domain] ??= {};
    invalid[contract.root]![row.domain]![row.operation] = row.identity;
    expect(mutationDomainOwnersProblems(invalid as typeof taxonomy.mutationDomainOwners, fixture.genericEmojiIdentities).length, JSON.stringify(row)).toBeGreaterThan(0);
    
    
  }
  const ownerPath = "🗿️fixture/🏅️standards/🔖️1/🪆️subsets/✳️any";
  const catalogTaxonomy = { ...taxonomy, mutationDomainOwners: { [`${ownerPath}/🧬️schema/🧬️mutations`]: contract.domains } };
  const vectors = [["create-access-rule", "🌱️create"], ["create-privacy-requirement", "🌱️create"], ["reorder-cameras", "🔀️reorder"], ["change-node-name", "🏷️change-name"], ["bind-node-camera", "🎥️bind-camera"]].map(([mutationId, name]) => ({ mutationId, sourceMutationDirectoryName: name, mutationDirectoryName: name, scenarios: [{ id: "sample", directoryName: "📨️sample" }] }));
  expect(semanticProjectionCatalogProblems([{ ownerPath, catalogId: "domain-catalog", vectors }], catalogTaxonomy)).toEqual([]);
  expect(semanticProjectionCatalogProblems([{ ownerPath, catalogId: "domain-catalog", vectors: [{ ...vectors[0], mutationId: "create-unknown" }] }], catalogTaxonomy).some((problem) => problem.includes("no exact registered"))).toBe(true);
});

test("mutation projection catalog lookup uses the one canonical oracle collection", () => {
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const pick = (name: string): string | undefined => source.match(new RegExp(`^function ${name}(?:<[^>]*>)?\\([\\s\\S]*?^\\}`, "mu"))?.[0];
  const parts = [source.match(/^function requireTaxonomyValue.*$/mu)?.[0], pick("projectionCatalogEntryForSubset"), pick("entrySubtree"), source.match(/^const entrySubtreeIndexes = .*;$/mu)?.[0]];
  const definition = parts.every(Boolean) ? parts.join("\n") : undefined;
  expect(definition).toBeDefined();
  for (const compile of [
    (code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code),
    (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText,
  ]) {
    const lookup = new Function("basename", "dirname", `${compile(definition!)}\nreturn projectionCatalogEntryForSubset;`)(basename, dirname);
    for (const row of fixture.projectionOracleDirectories) {
      const entry = { nodeKind: "file", fileKind: "json", sourcePath: row.candidate, normalizedPath: row.candidate };
      const result = lookup(new Map([[row.candidate, entry]]), row.owner, { discoverySchema: { testOraclesDirName: "🔮️oracles" } });
      expect(result !== null, row.candidate).toBe(row.expected);
    }
  }
});

test("subset directory overrides preserve logical ids while giving every sibling a semantic identity", () => {
  const vector = fixture.subsetDirectoryOverrides;
  const taxonomy = { ...loadCatalogTaxonomy(), subsetDirectoryOverrides: { [vector.owner]: vector.directories } };
  for (const row of vector.cases) {
    expect(subsetDirectoryNameForId(vector.owner, row.id, taxonomy), row.id).toBe(row.directory);
    expect(subsetIdForDirectoryName(vector.owner, row.directory, taxonomy), row.directory).toBe(row.id);
  }
  expect(subsetDirectoryNameForId(vector.owner, "unknown", taxonomy)).toBeNull();
  expect(subsetIdForDirectoryName(vector.owner, "✳️unknown", taxonomy)).toBeNull();
  expect(subsetDirectoryNameForId("unregistered/🪆️subsets", "probe", taxonomy)).toBe("✳️probe");
  expect(subsetIdForDirectoryName("unregistered/🪆️subsets", "✳️probe", taxonomy)).toBe("probe");
  expect(validateTaxonomy(taxonomy)).toEqual([]);
  const duplicate = structuredClone(taxonomy);
  duplicate.subsetDirectoryOverrides[vector.owner].analysis = duplicate.subsetDirectoryOverrides[vector.owner].mesh;
  expect(validateTaxonomy(duplicate).some((problem) => problem.includes("duplicate physical directory"))).toBe(true);
  const multiple = structuredClone(taxonomy);
  multiple.subsetDirectoryOverrides[vector.owner].mesh = "🧪️🕸️mesh";
  expect(validateTaxonomy(multiple).some((problem) => problem.includes("one canonical semantic emoji"))).toBe(true);
}, 30000);

test("semantic collection manifest overrides use exact owners without ancestor fallback", () => {
  const vector = fixture.semanticManifestFilenameOverrides;
  const taxonomy = { ...loadCatalogTaxonomy(), semanticManifestFilenameOverrides: vector.overrides };
  for (const row of vector.cases) expect(semanticManifestFilenameForCollection(row.owner, taxonomy), row.owner).toBe(row.expected);
  expect(validateTaxonomy(taxonomy)).toEqual([]);
  const multiple = structuredClone(taxonomy);
  multiple.semanticManifestFilenameOverrides[Object.keys(multiple.semanticManifestFilenameOverrides)[0]] = "📥️📦️manifest.json";
  expect(validateTaxonomy(multiple).some((problem) => problem.includes("one canonical semantic emoji"))).toBe(true);
}, 30000);

test("both mutation inventories enumerate only registered two-tier operation owners", () => {
  const contract = fixture.mutationDomainContract;
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [contract.root]: contract.domains } };
  const directSource = readFileSync(resolve(root, "../../🧹️normalization/🧬️mutation/📇️direct-owner-index/🟦️.ts"), "utf8");
  const structuralSource = readFileSync(resolve(root, "../../🧹️normalization/🧬️mutation/📐️structural-reachability/🟦️.ts"), "utf8");
  const definitions = [[directSource, "policyListMutationDirs"], [structuralSource, "policyStructuralMutationChildren"], [structuralSource, "policyStructuralMutationDirs"]].map(([source, name]) => source.match(new RegExp(`^(?:export )?function ${name}\\([\\s\\S]*?^}`, "m"))![0]).join("\n").replace(/^export /gmu, "");
  const expected = Object.entries(contract.domains).flatMap(([domain, operations]) => Object.keys(operations as Record<string, string>).map((operation) => `${domain}/${operation}`)).sort();
  const paths = [contract.root, ...Object.keys(contract.domains).map((domain) => `${contract.root}/${domain}`), ...expected.map((owner) => `${contract.root}/${owner}`), `${contract.root}/🌱️create-access-rule`];
  const directories = new Map(paths.map((path) => [path, {}]));
  const readdir = (_root: string, path: string) => paths.filter((entry) => dirname(entry) === path).map((entry) => ({ name: basename(entry), isDirectory: true }));
  const support = { loadCatalogTaxonomy: () => taxonomy, mutationOwnerIdentity, mutationTaxonomyCompare: (left: string, right: string) => left.localeCompare(right) };
  for (const compile of [
    (code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code),
    (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText,
  ]) {
    const readers = new Function(...Object.keys(support), `${compile(definitions)}\nreturn {live: policyListMutationDirs, captured: policyStructuralMutationDirs, children: policyStructuralMutationChildren};`)(...Object.values(support));
    const view = { taxonomySchema: { bytes: Buffer.from(JSON.stringify(taxonomy)) }, directories, admission: { observations: [] } };
    expect(readers.live(".", contract.root, { children: readdir })).toEqual(expected);
    expect(readers.captured(view, contract.root).sort()).toEqual(expected);
    expect(readers.children(view, contract.root).filter((entry: { classification: string }) => entry.classification === "domain-owner")).toHaveLength(Object.keys(contract.domains).length);
    expect(readers.children(view, contract.root).find((entry: { name: string }) => entry.name === "🌱️create-access-rule")?.classification).toBe("malformed-child");
  }
});

test("normalization discovers exact domain mutation scenarios without flattening their owners", () => {
  const artifactRoot = "🗿️fixture", subsetRoot = `${artifactRoot}/🏅️standards/🔖️1/🪆️subsets/✳️any`, mutationRoot = `${subsetRoot}/🧬️schema/🧬️mutations`;
  const taxonomy = { ...loadCatalogTaxonomy(), mutationDomainOwners: { [mutationRoot]: fixture.mutationDomainContract.domains } };
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const definitions = ["mutationDomainOwnerLocation", "projectionDirectorySlug", "projectionSourceAt", "canonicalProjectedMemberName", "canonicalProjectedMutationOwner", "memberNamesByFold", "memberNameFolds"].map((name) => source.match(new RegExp(`^function ${name}\\([\\s\\S]*?^}|^const ${name} = .*;$`, "m"))![0]).concat(source.match(/^function requireTaxonomyValue.*$/mu)![0]).join("\n");
  const support = { basename, dirname, subsetIdForDirectoryName, mutationCatalogSourceOwner, mutationOwnerIdentity, mutationOwnerRelativePath, pathEmojiStatuteFindings, splitLeadingEmoji: leadingEmojiIdentity, emojiFold: (value: string) => value.replaceAll("\uFE0F", "") };
  const literalKinds: Record<string, string> = { "🏅️standards": "standards", "🔖️1": "standard", "🪆️subsets": "subsets", "✳️any": "subset", "🧬️schema": "schema", "🧬️mutations": "schema", "🧪️tests": "tests" };
  for (const compile of [
    (code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code),
    (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText,
  ]) {
    const readers = new Function(...Object.keys(support), `${compile(definitions)}\nreturn {source: projectionSourceAt, owner: canonicalProjectedMutationOwner};`)(...Object.values(support));
    for (const row of fixture.mutationDomainContract.cases) {
      const scenario = `${mutationRoot}/${row.path}/🧪️tests/📨️sample`, parts = scenario.split("/");
      const entries = new Map(parts.map((_part: string, index: number) => { const path = parts.slice(0, index + 1).join("/"); return [path, { sourcePath: path, normalizedPath: path, nodeKind: "directory" }]; }));
      const kinds = new Map([...entries.keys()].map((path) => [path, literalKinds[basename(path)] ?? "members-of-schema"]));
      const observed = readers.source(scenario, artifactRoot, entries, kinds, { schema: taxonomy, discoverySchema: taxonomy });
      expect(observed?.mutationId ?? null, row.path).toBe(row.expected);
      if (row.expected !== null) {
        expect(observed.mutationRoot).toBe(`${mutationRoot}/${row.path}`);
        expect(observed.subsetRoot).toBe(subsetRoot);
        expect(readers.owner(basename(row.path), row.expected, subsetRoot, { schema: taxonomy, discoverySchema: taxonomy })).toBe(row.path);
      }
    }
  }
});

test("projected scenarios retain individually chosen single-emoji identities", () => {
  const taxonomy = loadCatalogTaxonomy();
  const projected = taxonomy.semanticProjectedMemberKinds[taxonomy.mutationCatalogProjection.projectedMemberKindId];
  const mutationDirectoryName = taxonomy.semanticDirectoryMemberKinds[projected.sourceMemberKindId].memberNames[0]!;
  const mutationId = leadingEmojiIdentity(mutationDirectoryName).rest;
  for (const row of fixture.projectionScenarios) {
    const matches = [...row.directoryName.matchAll(emojiRegex())];
    const oracle = matches.length === 1 && matches[0]?.index === 0 && /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(row.directoryName.slice(matches[0][0].length).replace(/^\uFE0F/u, "")) && !fixture.genericEmojiIdentities.includes(matches[0][0].replace(/\uFE0F$/u, "") + "\uFE0F");
    expect(oracle, row.directoryName).toBe(row.expected);
    const problems = semanticProjectionCatalogProblems([{
      ownerPath: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any",
      catalogId: "handpicked-scenarios",
      vectors: [{ mutationDirectoryName, mutationId, sourceMutationDirectoryName: mutationDirectoryName, scenarios: [{ id: row.id, directoryName: row.directoryName }] }],
    }], taxonomy);
    expect(problems.filter((problem) => problem.includes("test-case identity")).length === 0, row.directoryName).toBe(row.expected);
  }
});

test("Storybook discovers only the canonical story-kind leaf", () => {
  const source = readFileSync(resolve(root, "../../../../../../..", ".storybook/📖️stories/🧭️coordination/🟦️.ts"), "utf8");
  const pattern = source.match(/"(\.\.\/🧰️framework\/🔨️modules\/🖱️ui\/🧱️elements\/[^"]+\.story\.tsx)"/u)?.[1];
  expect(pattern).toBeDefined();
  const glob = pattern!.slice(3);
  const matcher = createTaxonomyPathMatcher();
  const oracle = picomatch(glob);
  for (const row of fixture.storyNames) {
    const path = `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧩️Example/📖️stories/${row.name}`;
    expect(oracle(path), row.name).toBe(row.expected);
    expect(matcher.matches(path, glob), row.name).toBe(row.expected);
  }
});

test("graph manifest discovery uses its semantic filename without a package build watcher", () => {
  const source = readFileSync(resolve(root, "../../../../../../..", "🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📥️admission/🟦️.ts"), "utf8");
  const packageRoot = resolve(root, "../../../../../../..", "🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📦️packages/🦀️rust");
  const cargo = readFileSync(join(packageRoot, "Cargo.toml"), "utf8");
  expect(/^build = false$/mu.test(cargo) || (!/^build\s*=/mu.test(cargo) && !existsSync(join(packageRoot, "build.rs")))).toBe(true);
  const syntax = ts.createSourceFile("graph-admission.ts", source, ts.ScriptTarget.Latest, true);
  let expression: string | undefined;
  function visit(node: ts.Node): void {
    if (ts.isIfStatement(node) && node.expression.getText(syntax).includes("name.endsWith(manifestSuffix)") && node.thenStatement.getText(syntax).includes("out.push(path)")) expression = node.expression.getText(syntax);
    ts.forEachChild(node, visit);
  }
  visit(syntax);
  expect(expression).toBeDefined();
  const suffix = /^const manifestSuffix = "([^"]+)";$/mu.exec(source)?.[1];
  expect(suffix).toBeDefined();
  const accepts = new Function("name", "manifestSuffix", `return ${expression};`);
  const oracle = picomatch("*manifest.json");
  for (const row of fixture.graphManifestNames) {
    expect(oracle(row.name)).toBe(row.expected);
    expect(accepts(row.name, suffix), row.name).toBe(row.expected);
  }
});

test("normalization preserves handpicked non-implementation identities and rejects stacked names through both compilers", () => {
  const taxonomy = loadCatalogTaxonomy();
  const source = normalizationEngineDeclarations(join(root, "../../🧹️normalization"));
  const names = ["canonicalFile", "splitLeadingEmoji", "splitLeadingEmojiIdentity", "isEmojiGrapheme", "emojiFold"];
  const owners = `${source}\n${readFileSync(join(root, "../../🧹️normalization/🛣️path/🟦️.ts"), "utf8")}`;
  const definitions = names.map((name) => {
    const matches = [...owners.matchAll(new RegExp(`^(?:export )?function ${name}\\([\\s\\S]*?^}`, "gm"))];
    expect(matches, name).toHaveLength(1);
    return matches[0]![0].replace(/^export /u, "");
  }).join("\n");
  const support = {
    basename, dirname,
    SEGMENTER: new Intl.Segmenter("und", { granularity: "grapheme" }),
    packageLocation: () => null,
    configurableContract: () => null,
    matchingFixedContracts: (path: string) => {
      const ids = fixedFilenameContractIdsForPath(path, taxonomy);
      return { selected: ids.length === 1 ? [ids[0], taxonomy.fixedFilenameContracts[ids[0]!]] : null, ambiguous: ids.length > 1 ? ids : [] };
    },
    resolveFileKind: (path: string) => path.endsWith(".rs")
      ? { kind: { id: "rust", emoji: "🦀️", role: "source" }, extension: ".rs", stem: basename(path).replace(/\.rs$/u, "") }
      : { kind: { id: "json", emoji: "🔣️", role: "data" }, extension: path.endsWith(".schema.json") ? ".schema.json" : ".json", stem: basename(path).replace(/(?:\.schema)?\.json$/u, "") },
    matchDirectoryKind: () => ({ kind: null, ambiguous: [] }),
    GENERIC_SEMANTIC_STEMS: new Set(),
    pathEmojiStatuteFindings,
    reservedDocumentationBasename,
    taxonomyFileKindIsImplementation: (fileKindId: string) => fileKindId === "rust",
    implementationLeafBasenameFinding: (path: string) => path.endsWith(".rs") ? { breachId: "taxonomy/kind-only-basename", actualBasename: basename(path), expectedBasename: "🦀️.rs" } : null,
    violation: (code: string, path: string, message: string) => ({ code, path, message, severity: "error" }),
  };
  for (const compile of [
    (code: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(code),
    (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText,
  ]) {
    const canonical = new Function(...Object.keys(support), `${compile(definitions)}\nreturn canonicalFile;`)(...Object.values(support));
    for (const scenario of fixture.normalization) {
      const result = canonical(scenario.name, "", undefined, [], new Map(), new Map(), new Map(), new Set(), { schema: { fixedFilenameContracts: {} } });
      expect(result.path, scenario.name).toBe(scenario.expectedName);
      expect(result.violations.map((row: { code: string }) => row.code), scenario.name).toEqual(scenario.expectedViolations);
    }
    const implementation = canonical("🧩️component.rs", "", undefined, [], new Map(), new Map(), new Map(), new Set(), { schema: { fixedFilenameContracts: {} } });
    expect(implementation.path).toBe("🦀️.rs");
    expect(implementation.violations.map((row: { code: string }) => row.code)).toContain("taxonomy/kind-only-basename");
  }
}, 30000);

test("the normalization reader accepts the same current reserved-name contracts", () => {
  const checkout = resolve(root, "../../../../../../..");
  const repository = mkdtempSync(join(tmpdir(), "reserved-name-contracts-"));
  try {
    mkdirSync(join(repository, dirname(TAXONOMY_RELATIVE_PATH)), { recursive: true });
    copyFileSync(join(checkout, TAXONOMY_RELATIVE_PATH), join(repository, TAXONOMY_RELATIVE_PATH));
    writeFileSync(join(repository, "README.md"), "# fixture\n");
    for (const args of [["init", "--quiet"], ["add", "--", "README.md"]]) expect(spawnSync("git", args, { cwd: repository }).status, args.join(" ")).toBe(0);
    expect(() => inventoryTaxonomySources({ repoRoot: repository, scope: "README.md" })).not.toThrow();
  } finally {
    rmSync(repository, { recursive: true, force: true });
  }
}, 30000);

test("taxonomy accepts single keycaps and pictographic sequences without accepting stacked identities", () => {
  const baseline = loadCatalogTaxonomy();
  const identities: readonly TaxonomyEmojiIdentityCase[] = fixture.taxonomyEmojiIdentities;
  const probes = identities.map((row, index) => ({ row, kindId: `identity-probe-${index}`, memberId: `identity-member-probe-${index}` }));
  const taxonomy = {
    ...baseline,
    semanticDirectoryKinds: Object.fromEntries([
      ...Object.entries(baseline.semanticDirectoryKinds),
      ...probes.map(({ row, kindId }) => [kindId, { emoji: row.emoji, slugPattern: `^identity-probe-${kindId.slice("identity-probe-".length)}$`, allowEmojiOnly: false, parentKindIds: ["modules"] }]),
    ]),
    semanticDirectoryMemberKinds: Object.fromEntries([
      ...Object.entries(baseline.semanticDirectoryMemberKinds),
      ...probes.map(({ row, memberId }, index) => [memberId, { source: "registry", ownerKindIds: ["modules"], memberNames: [`${row.emoji}member-probe-${index}`] }]),
    ]),
  };
  const problems = validateTaxonomy(taxonomy as typeof baseline);
  for (const { row, kindId, memberId } of probes) {
    const matches = [...row.emoji.matchAll(emojiRegex())];
    const exactSequence = matches.length === 1 && matches[0]![0] === row.emoji;
    const explicitlyPresentedSingle = matches.length === 1 && `${matches[0]![0]}\uFE0F` === row.emoji;
    const legacyKeycap = /^[#*0-9]\u20E3$/u.test(row.emoji);
    const oracle = ((exactSequence && !legacyKeycap) || explicitlyPresentedSingle) && row.emoji === row.emoji.normalize("NFC");
    expect(oracle, row.emoji).toBe(row.expected);
    expect(problems.some((problem) => problem.includes(`semanticDirectoryKinds["${kindId}"].emoji`)), row.emoji).toBe(!row.expected);
    if (row.expected) {
      expect(problems.some((problem) => problem.includes(`semanticDirectoryMemberKinds["${memberId}"] has invalid exact member`)), row.emoji).toBe(false);
      expect(semanticDirectoryKindId(`${row.emoji}${kindId}`, taxonomy as typeof baseline, { parentKindId: "modules" })).toBe(kindId);
    }
  }
}, 30000);

test("selector-free joined identities are the only live spellings for the repaired owners", () => {
  const repoRoot = resolve(root, "../../../../../../..");
  for (const row of fixture.selectorFreeZwjOwners) {
    expect(existsSync(join(repoRoot, row.path)), row.path).toBe(true);
    expect(existsSync(join(repoRoot, row.legacyPath)), row.legacyPath).toBe(false);
    const name = basename(row.path), identity = leadingEmojiIdentity(name).emoji, oracle = emojiRegex().exec(name);
    expect(oracle?.index, row.path).toBe(0);
    expect(identity, row.path).toBe<string | undefined>(oracle?.[0]);
    expect(identity.includes("\uFE0F"), row.path).toBe(false);
    expect(pathEmojiStatuteFindings([{ path: row.path, nodeKind: row.nodeKind }], fixture.genericEmojiIdentities), row.path).toEqual([]);
  }
});

test("path emoji statutes share a language-neutral contract", () => {
  
  expect(fixture["schemaVersion"]).toEqual(1);expect(fixture["gltfFixtureCoordinates"]["pathShapes"]).toEqual(["*/🧪️tests/🧫️fixtures/*/*.gltf","*/🧪️tests/🧫️fixtures/*/*/*.gltf"]);expect(fixture["assetDocumentation"]["generatorId"]).toEqual("assets-build");expect(fixture["assetDocumentation"]["outputPath"]).toEqual("🧰️framework/🔨️modules/🖼️assets/README.md");
  for (const scenario of fixture.cases) {
    expect(pathEmojiStatuteFindings(scenario.entries, fixture.genericEmojiIdentities)).toEqual(scenario.expected);
  }
});

test("leading emoji identities agree with the independent Unicode emoji oracle", () => {
  for (const scenario of fixture.cases) for (const entry of scenario.entries) {
    const name = entry.path.split("/").at(-1)!;
    const oracle = emojiRegex().exec(name);
    const observed = leadingEmojiIdentity(name).emoji;
    expect(Boolean(observed)).toBe(Boolean(oracle?.index === 0));
    if (oracle?.index === 0) expect(observed.startsWith(oracle[0]) || oracle[0].startsWith(observed)).toBe(true);
  }
});

test("stacked emoji prefixes are rejected even when a structural role can still be diagnosed", () => {
  for (const name of ["🎮️🔎️commands", "📦️📦️packages", "🧪️✅️tests"]) {
    expect(pathEmojiStatuteFindings([{ path: name, nodeKind: "directory" }], [])).toContainEqual({ kind: "multiple", path: name, emoji: leadingEmojiIdentity(name).emoji });
  }
  expect(semanticDirectoryKindId("🎮️commands")).toBe("commands");
});

test("standard documentation basenames remain reserved outside package roots too", () => {
  const taxonomy = loadCatalogTaxonomy();
  expect(validateTaxonomy(taxonomy)).toEqual([]);
  const context = { packageRoot: true, ecosystemId: "🟦️typescript" } as const;
  expect(fixedFilenameContractIdsForPath("owner/README.md", taxonomy, context)).toEqual(["bun-package-readme"]);
  expect(fixedFilenameContractIdsForPath("owner/LICENSE.md", taxonomy, context)).toEqual(["bun-package-license"]);
  expect(fixedFilenameContractIdsForPath("owner/README.md", taxonomy)).toEqual(["reserved-readme-markdown"]);
  expect(fixedFilenameContractIdsForPath("owner/README", taxonomy)).toEqual(["reserved-readme"]);
  expect(fixedFilenameContractIdsForPath("owner/LICENSE", taxonomy)).toEqual(["reserved-license"]);
  expect(fixedFilenameContractIdsForPath("owner/LICENSE.md", taxonomy)).toEqual(["reserved-license-markdown"]);
});

test("Cargo conventional source entrypoints are configurable rather than fixed authorities", () => {
  const taxonomy = loadCatalogTaxonomy();
  expect(fixedFilenameContractIdsForPath("owner/src/lib.rs", taxonomy)).toEqual([]);
  expect(fixedFilenameContractIdsForPath("owner/src/main.rs", taxonomy)).toEqual([]);
});

test("OS semantic-stem owners use canonical leaves and exact tool authority", () => {
  const taxonomy = loadCatalogTaxonomy();
  const scenario = fixture.cases.find((row: { id: string }) => row.id === "os-semantic-stem-owners-use-canonical-leaves-and-exact-tool-authority");
  expect(pathEmojiStatuteFindings(scenario.entries, taxonomy.pathEmojiPolicy.genericEmojiIdentities)).toEqual([]);
  const coreManifest = scenario.entries.find((row: { path: string }) => row.path.endsWith("/package.json")).path;
  const familyManifest = coreManifest.replace("/🎁️browser-package/🕸️bindings/", "/📦️packages/🦀️rust/🕸️bindings/");
  expect(fixedFilenameContractIdsForPath(coreManifest, taxonomy)).toEqual(["flow-core-package-manifest"]);
  expect(fixedFilenameContractIdsForPath(familyManifest, taxonomy)).toEqual([]);
  expect(fixedFilenameContractIdsForPath(coreManifest.replace("/🕸️bindings/", "/🕸️bindings/🧪️nested/"), taxonomy)).toEqual([]);
  expect(fixedFilenameContractIdsForPath(`foreign/${coreManifest}`, taxonomy)).toEqual([]);
  const outline = basename(scenario.entries.find((row: { path: string }) => row.path.endsWith(".ttf")).path).replace(/\.ttf$/u, "");
  expect(semanticDirectoryKindId(outline, taxonomy)).toBe("distribution-font-outline-asset");
  for (const row of scenario.entries.filter((entry: { path: string; reserved?: boolean }) => !entry.reserved && !entry.path.endsWith(".ttf"))) {
    const name = basename(row.path), identity = leadingEmojiIdentity(name).emoji;
    expect(name.slice(identity.length).startsWith("."), row.path).toBe(true);
    expect([...identity.replaceAll("\uFE0F", "").matchAll(emojiRegex())], row.path).toHaveLength(1);
  }
});

test("authored artifact taxonomies remain governed below artifact owners", () => {
  const taxonomy = loadCatalogTaxonomy();
  for (const name of fixture.authoredSubtreeNames) expect(taxonomy.pathEmojiPolicy.reservedSubtreeDirectoryNames).not.toContain(name);
  expect(taxonomy.pathEmojiPolicy.reservedSubtreeDirectoryNames).not.toContain("🗿️artifacts");
  expect(taxonomy.pathEmojiPolicy.reservedSubtreeDirectoryNames).not.toContain("📄️artifacts");
  const commandRoot = "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🎮️commands";
  expect(pathEmojiStatuteFindings([
    { path: `${commandRoot}/🧬️add-generation`, nodeKind: "directory" },
    { path: `${commandRoot}/🧬️remove-generation`, nodeKind: "directory" },
  ], taxonomy.pathEmojiPolicy.genericEmojiIdentities)).toEqual([
    { kind: "duplicate", path: `${commandRoot}/🧬️remove-generation`, sibling: `${commandRoot}/🧬️add-generation`, emoji: "🧬" },
  ]);
});

test("framework-owned Next entry identities stay reserved without exempting authored helpers", () => {
  const taxonomy = loadCatalogTaxonomy();
  const root = "owner/📦️packages/🟦️typescript/app";
  expect(fixedDirectoryContractIdsForPath(root, taxonomy)).toEqual(["next-app-router-root"]);
  expect(taxonomy.fixedDirectoryContracts["next-app-router-root"]?.descendants).toBeUndefined();
  expect(fixedDirectoryContractIdsForPath(`${root}/api`, taxonomy)).toEqual([]);
  const oracle = createValidFileMatcher(["ts", "tsx"], root);
  for (const row of fixture.nextEntryNames) {
    const path = `${root}/${row.path}`;
    expect(oracle.isAppRouterPage(path) || oracle.isAppLayoutPage(path), row.path).toBe(row.expected);
    expect(fixedFilenameContractIdsForPath(path, taxonomy).length > 0, row.path).toBe(row.expected);
  }
});
