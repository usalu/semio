/** 🧪 Captures ordered raw and registered scanner and verdict records without Git or a ledger write. */
import assert from "node:assert/strict";
import ts from "typescript";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

const root = process.cwd();
const library = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const raw = join(library, "⚖️laws/🚷️raw-process-spawn");
const direct = join(library, "⚖️laws/🧰️direct-tool-spawn");
const {scanProcessStartsV1, scanRepositoryProcessStartsV1, judgeProcessStartsV1} = await import(join(raw, "🟦️.ts"));
const {scanRepositoryToolSpawnsV1, summarizeToolSpawnsV1, toolSpawnFindingsV1, toolRegistryProblemsV1} = await import(join(direct, "🟦️.ts"));
const {TOOL_REGISTRY_V1, toolGlobMatchesV1, findToolV1, toolCallerAllowedV1, toolRawSpawnAllowedV1} = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧰️tools/📖️registry/🟦️.ts"));
const vectors = await Bun.file(join(raw, "🧪️tests/🧫️fixtures/🔣️.json")).json();
const fixture = await Bun.file(join(import.meta.dir, "tool-spawns-capture.json")).json();
const ecma = await Bun.file(join(import.meta.dir, "tool-spawns-ecma.json")).json();
const {scanToolSpawnsV1, scanToolCallsV1} = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔍️scan/🟦️.ts"));
const selected = new Set(["spawn", "spawnSync", "execFile", "execFileSync"]);
const ecmaRows = ecma.map(({id, path, text, legacyRegexLine}) => {
  const sites = scanToolSpawnsV1(path, text).filter(site => selected.has(site.callee));
  const calls = scanToolCallsV1(path, text);
  const source = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
  const syntactic = new Set<string>();
  function visit(node: ts.Node) {
    if (ts.isTemplateExpression(node)) return;
    if (ts.isCallExpression(node) && node.questionDotToken === undefined) {
      const called = node.expression;
      const name = ts.isIdentifier(called) ? called.text : ts.isPropertyAccessExpression(called) ? called.name.text : "";
      const line = source.getLineAndCharacterOfPosition(node.getStart(source)).line + 1;
      syntactic.add([line, name].join(":"));
    }
    ts.forEachChild(node, visit);
  }
  visit(source);
  const lexicalOnly = [...sites, ...calls].filter(row => !syntactic.has([row.line, row.callee].join(":")));
  assert.deepEqual(lexicalOnly.map(row => row.line), legacyRegexLine === undefined ? [] : [legacyRegexLine], id);
  return {id, sites, calls};
});
const scans = vectors.scanCases.map(({name, path, text, expect}) => {
  const sites = scanProcessStartsV1(path, text, vectors.registry, vectors.law);
  assert.deepEqual(sites.map(({line, callee, form, program, scope}) => [line, callee, form, program, scope]), expect, name);
  return {name, sites};
});
const globs = vectors.globCases.map(({pattern, path, matches}) => {
  assert.equal(toolGlobMatchesV1(pattern, path), matches, path);
  return {pattern, path, matches};
});
const laws = vectors.lawCases.map(({name, files, exceptions, interfaces, roots, expect}) => {
  const sites = files.flatMap(({path, text}) => scanProcessStartsV1(path, text, vectors.registry, vectors.law));
  const result = judgeProcessStartsV1(sites, vectors.registry, {
    ...vectors.law, exceptions: exceptions ?? [], interfaces: interfaces ?? vectors.law.interfaces,
    roots: roots ?? vectors.law.roots,
  });
  assert.deepEqual({
    dispositions: result.rows.map(row => row.disposition),
    findings: result.findings.map(row => [row.rule, row.path, row.program].join(" ")).sort(),
    stale: result.stale,
  }, expect, name);
  const filesByPath = new Map<string, string>(files.map(({path, text}) => [path, text]));
  const repository = scanRepositoryProcessStartsV1(root, [...filesByPath.keys()],
    vectors.registry, vectors.law, path => filesByPath.get(path));
  assert.deepEqual(repository.sites, sites, name);
  return {name, sites, scanned: repository.scanned, ...result};
});
const content = new Map<string, string>(fixture.sourceFiles.map(({path, text}) => [path, text]));
const scan = scanRepositoryToolSpawnsV1(root, [...content.keys()], undefined, path => content.get(path));
const summary = summarizeToolSpawnsV1(scan.sites);
const verdict = toolSpawnFindingsV1(scan, {
  version: 1, reason: {en: "Fixture", de: "Testdaten"}, entries: fixture.testLedger,
});
assert.deepEqual({
  scanned: scan.scanned,
  entries: summary.entries.map(({path, tool, form, scope, count}) => [path, tool, form, scope, count]),
  declared: summary.declared,
  stale: verdict.stale,
  unknown: verdict.findings.filter(row => row.rule === "unknown-tool").map(row => [row.path, row.tool].join(":")),
}, fixture.expect);
const registry = await Bun.file(join(import.meta.dir, "tool-spawns-registry-paths.json")).json();
for (const [pattern, path, expected] of registry.globs) {
  assert.equal(toolGlobMatchesV1(pattern, path), expected, [pattern, path].join(":"));
}
for (const [id, path, expected] of registry.access) {
  const entry = findToolV1(id);
  const actual = entry === undefined ? null : [toolRawSpawnAllowedV1(entry, path), toolCallerAllowedV1(entry, path)];
  assert.deepEqual(actual, expected, [id, path].join(":"));
}
const shell = await Bun.file(join(import.meta.dir, "tool-spawns-shell.json")).json();
const shellRows = shell.map(({id, path, text}) => ({id, sites: scanToolSpawnsV1(path, text)}));
const rust = await Bun.file(join(import.meta.dir, "tool-spawns-rust.json")).json();
const rustRows = rust.map(({id, path, text}) => ({id, sites: scanToolSpawnsV1(path, text)}));
const python = await Bun.file(join(import.meta.dir, "tool-spawns-python.json")).json();
const pythonRows = python.map(({id, path, text}) => ({id, sites: scanToolSpawnsV1(path, text)}));
const go = await Bun.file(join(import.meta.dir, "tool-spawns-go.json")).json();
const goRows = go.map(({id, path, text}) => ({id, sites: scanToolSpawnsV1(path, text)}));
const manifests = await Bun.file(join(import.meta.dir, "tool-spawns-manifests.json")).json();
const manifestRows = manifests.map(({id, path, text}) => ({id, sites: scanToolSpawnsV1(path, text)}));
const ecmaExtra = await Bun.file(join(import.meta.dir, "tool-spawns-ecma-extra.json")).json();
const extraNames = new Set(["Bun.spawn", "Bun.spawnSync", "fork", "exec", "execSync", "$"]);
const ecmaExtraRows = ecmaExtra.map(({id, path, text}) => {
  const sites = scanToolSpawnsV1(path, text).filter(site => extraNames.has(site.callee));
  const source = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
  const syntactic = new Set<string>();
  function visit(node: ts.Node) {
    if (ts.isCallExpression(node) || ts.isTaggedTemplateExpression(node)) {
      const expression = ts.isCallExpression(node) ? node.expression : node.tag;
      const name = expression.getText(source).replace(/^Bun\.\$$/u, "$");
      const line = source.getLineAndCharacterOfPosition(node.getStart(source)).line + 1;
      syntactic.add([line, name].join(":"));
    }
    ts.forEachChild(node, visit);
  }
  visit(source);
  assert.deepEqual(sites.filter(row => !syntactic.has([row.line, row.callee].join(":"))), [], id);
  return {id, sites};
});
const rawRust = await Bun.file(join(import.meta.dir, "tool-spawns-raw-rust.json")).json();
const rawRustRows = rawRust.map(({id, path, text}) => ({id, sites: scanProcessStartsV1(path, text, vectors.registry, vectors.law)}));
const rawGo = await Bun.file(join(import.meta.dir, "tool-spawns-raw-go.json")).json();
const rawGoRows = rawGo.map(({id, path, text}) => ({id, sites: scanProcessStartsV1(path, text, vectors.registry, vectors.law)}));
const rawPython = await Bun.file(join(import.meta.dir, "tool-spawns-raw-python.json")).json();
const rawPythonRows = rawPython.map(({id, path, text}) => ({id, sites: scanProcessStartsV1(path, text, vectors.registry, vectors.law)}));
const rawEcma = await Bun.file(join(import.meta.dir, "tool-spawns-raw-ecma.json")).json();
const rawEcmaRows = rawEcma.map(({id, path, text}) => ({id, sites: scanProcessStartsV1(path, text, vectors.registry, vectors.law)}));
const evidence = await Bun.file(join(import.meta.dir, "tool-spawns-registry-evidence.json")).json();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, {recursive: true});
const replica = await mkdtemp(join(generated, "registry-evidence-"));
let evidenceResult;
let combinedReadOnly;
const combinedRegistry = {...TOOL_REGISTRY_V1, tools: evidence.tools, funnels: evidence.funnels};
const combinedAllowlist = {...vectors.law, roots: ["example"], exceptions: [], interfaces: [
  {glob: "example/live-interface.ts", kind: "process-funnel", reason: {en: "Fixture", de: "Testdaten"}},
]};
const combinedSources = Object.fromEntries([...content, ...Object.entries(evidence.source) as [string, string][]]);
const directPaths = [...content.keys(), ...evidence.files];
const rawPaths = [...content.keys()].filter(path => !path.endsWith(".sh")).reverse();

try {
  for (const [file, text] of Object.entries(evidence.source)) {
    const path = join(replica, file);
    await mkdir(dirname(path), {recursive: true});
    await writeFile(path, text as string);
  }
  evidenceResult = toolRegistryProblemsV1(replica, new Set(evidence.files), evidence);
  const direct = scanRepositoryToolSpawnsV1(replica, directPaths, combinedRegistry, path => combinedSources[path]);
  const directVerdict = toolSpawnFindingsV1(direct, {
    version: 1, reason: {en: "Fixture", de: "Testdaten"}, entries: fixture.testLedger,
  }, combinedRegistry);
  const rawResult = scanRepositoryProcessStartsV1(replica, rawPaths, combinedRegistry,
    combinedAllowlist, path => combinedSources[path]);
  const rawVerdict = judgeProcessStartsV1(rawResult.sites, combinedRegistry, combinedAllowlist);
  const rawCounts: Record<string, number> = {};
  for (const row of rawVerdict.rows) rawCounts[row.disposition] = (rawCounts[row.disposition] ?? 0) + 1;
  const rawModule = await import(join(raw, "🟦️.ts"));
  const value = {
    scanned: direct.scanned, offenders: summarizeToolSpawnsV1(direct.sites, combinedRegistry),
    findings: [...directVerdict.findings, ...toolRegistryProblemsV1(replica, new Set(directPaths), combinedRegistry)],
    stale: directVerdict.stale,
    rawProcessSpawn: {
      scanned: rawResult.scanned, sites: rawVerdict.rows.length, dispositions: rawCounts,
      findings: rawVerdict.findings, problems: rawModule.processAllowlistProblemsV1(new Set(rawPaths), combinedAllowlist),
      stale: rawVerdict.stale,
    },
  };
  combinedReadOnly = {expected: JSON.stringify(value, null, 1) + "\n", directPaths, rawPaths,
    allowlist: combinedAllowlist, source: combinedSources, registry: combinedRegistry};

} finally {
  await rm(replica, {recursive: true});
}
const data = JSON.stringify({raw: {scans, globs, laws, rust: rawRustRows, go: rawGoRows, python: rawPythonRows, ecma: rawEcmaRows}, registered: {scan, summary, verdict}, registry, registryEvidence: evidenceResult, combinedReadOnly, ecma: ecmaRows, shell: shellRows, rust: rustRows, python: pythonRows, go: goRows, manifests: manifestRows, ecmaExtras: ecmaExtraRows}, null, 2) + "\n";
const dir = join(import.meta.dir, "🗑️generated");
await mkdir(dir, {recursive: true});
await writeFile(join(dir, "tool-spawns-capture-result.json"), data);
console.log(JSON.stringify({scans: scans.length, globs: globs.length, laws: laws.length,
  registeredFiles: scan.scanned, registeredSites: scan.sites.length, findings: verdict.findings.length,
  registryGlobs: registry.globs.length, registryAccess: registry.access.length, ecmaFiles: ecmaRows.length, shellFiles: shellRows.length, shellSites: shellRows.flatMap(row => row.sites).length, rustFiles: rustRows.length, rustSites: rustRows.flatMap(row => row.sites).length, pythonFiles: pythonRows.length, pythonSites: pythonRows.flatMap(row => row.sites).length, goFiles: goRows.length, goSites: goRows.flatMap(row => row.sites).length,
  manifestFiles: manifestRows.length, manifestSites: manifestRows.flatMap(row => row.sites).length,
  ecmaExtraSites: ecmaExtraRows.flatMap(row => row.sites).length,
  digest: createHash("sha256").update(data).digest("hex")}));
