/** 🔮️ The TypeScript producer's own answers for the case files of the ported groups. Usage: bun oracle.ts <workspace> <report.json> [--write] */
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";

const [workspace, report, mode] = process.argv.slice(2) as [string, string, string?];
const port = dirname(import.meta.dirname);
const library = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const inference = join(library, "🏗️build/🕸️graph/📥️inference");
Bun.plugin({
  name: "observe-before-interning",
  setup(build) {
    build.onLoad({ filter: /📥️inputs\/🟨️\.mjs$/u }, (row) => {
      const source = readFileSync(row.path, "utf8");
      const contents = source.replace("const interned = internProjectInputGroups(", "const interned = (globalThis.semioIntern ?? internProjectInputGroups)(")
        .replace('directory ??= repositoryBuildGraphWriterDirectoryV1(workspaceRoot,"build-input-closures"); publishInputClosureV1(join(directory, `${key}.json`), contract);', "(globalThis.semioPublished ??= []).push(contract);");
      if (row.path.endsWith("🏗️build/📥️inputs/🟨️.mjs") && (contents === source || !contents.includes("semioPublished") || !contents.includes("semioIntern"))) throw new Error("the interning call moved");
      return { contents, loader: "js" };
    });
  },
});
const inputs = await import(join(library, "🏗️build/📥️inputs/🟨️.mjs"));
const coordinates = await import(join(inference, "📍️coordinates/🟨️.mjs"));
const changed: { file: string; case: string; part: string; provisional: unknown; typescript: unknown }[] = [], checked: string[] = [], unavailable: { file: string; case: string; reason: string }[] = [];
const stable = (value: unknown): string => JSON.stringify(value, (_, item) => (item && typeof item === "object" && !Array.isArray(item) ? Object.fromEntries(Object.entries(item).sort()) : item));
const compare = (file: string, name: string, part: string, provisional: unknown, typescript: unknown): unknown => {
  checked.push(`${file} · ${name} · ${part}`);
  if (stable(provisional) !== stable(typescript)) changed.push({ file, case: name, part, provisional, typescript });
  return typescript;
};
const read = (path: string) => JSON.parse(readFileSync(join(port, path), "utf8"));
const save = (path: string, value: unknown) => mode === "--write" && writeFileSync(join(port, path), `${JSON.stringify(value, null, 2)}\n`);
const fixture = (files: Record<string, string> = {}) => {
  const root = mkdtempSync(join(tmpdir(), "semio-oracle-"));
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
};
const closed = (values: unknown[]) => (values.some((input) => typeof input === "string" && input.startsWith("{workspaceRoot}/")) ? values : values.filter((input) => typeof input !== "string" || !input.startsWith("!{workspaceRoot}/")));

/** 🧪️ Runs `inferProjectInputs` over a fixture with every collaborator injected. */
async function infer(root: string, ws: string, json: any, given: { toolchains: any; policy?: any; scopes?: string[]; runner?: string; sources?: any; tests?: any; artifact?: string[]; command?: string[]; entries?: string[][] }) {
  (globalThis as any).semioIntern = (groups: unknown) => groups;
  try {
    return await inputs.inferProjectInputs(json, root, ws, undefined, undefined, {
      POLICY: { runtimeStateDirectories: [], generatedDirectories: [], ephemeralOwnerGlobs: [], ownerViews: [], ...given.policy, toolchains: given.toolchains },
      TAXONOMY: { testDeliveryScopeDirectoryNames: given.scopes ?? [] },
      LIBRARY_ROOT: join(ws, given.runner ?? "runner"),
      SCRIPT_BASENAME: "📜️script.ts",
      cargoSourceInputs: (_: unknown, __: unknown, ___: unknown, tests: boolean) => (tests ? given.tests : given.sources) ?? undefined,
      goManifest: () => false,
      buildPath: coordinates.buildPath,
      owned: coordinates.owned,
      resolveOutputPath: (output: string, project: string, base: string) => (output.startsWith("{projectRoot}/") ? resolve(base, project, output.slice(14)) : output.startsWith("{workspaceRoot}/") ? resolve(base, output.slice(16)) : undefined),
      exampleCollectionInputs: coordinates.exampleCollectionInputs,
      workspaceNegationClosed: closed,
      declaredSourceInputs: async () => ({}),
      sourceRepresentation: "source",
      closureOf: async (entries: string[], extras: unknown[], role: string) => {
        given.entries?.push(entries.map((path) => relative(ws, path)));
        return role === "artifact-sources" ? [...(given.artifact ?? []), ...extras] : [...(given.command ?? []), ...extras];
      },
    });
  } finally {
    (globalThis as any).semioIntern = undefined;
  }
}

const empty = { files: [], environment: [], commands: [] };
const marked = (names: string[], extra: Record<string, any> = {}) => Object.fromEntries(["javascript", "cargo", "wasm", "go", "python", "dotnet", "cmake", ...names].map((name) => [name, { ...empty, files: [`tool-${name}`], ...extra[name] }]));

{
  const file = "facts/facts.json", corpus = read(file), ws = fixture(Object.fromEntries(corpus.files.map((path: string) => [path, ""])));
  for (const row of corpus.cases) {
    const toolchains = marked(Object.keys(corpus.toolchains), corpus.toolchains);
    for (const [name, value] of Object.entries<any>(corpus.toolchains)) toolchains[name] = { ...empty, files: [`tool-${name}`], ...value };
    const given = { toolchains, policy: corpus.policy, scopes: corpus.scopes };
    const groups = await infer(row.root, ws, { name: "p", targets: row.targets }, given);
    const bare = await infer(row.root, ws, { name: "p", targets: Object.fromEntries(Object.entries<any>(row.targets).map(([name, target]) => [name, { ...target, outputs: [] }])) }, given);
    const text = (group: unknown[]) => group.filter((input): input is string => typeof input === "string");
    row.tools = compare(file, row.root, "tools", row.tools, text(groups.default).filter((input) => input.startsWith("{workspaceRoot}/tool-")).map((input) => input.slice("{workspaceRoot}/tool-".length)));
    const shared = text(groups.default).filter((input) => input.startsWith(`{workspaceRoot}/${row.owner}/`));
    row.ownerTree = compare(file, row.root, "ownerTree", row.ownerTree, [shared, groups.ownerPrivate ?? []]);
    compare(file, row.root, "exclusions (after the deduplication both apply)", inputs.deduplicateProjectInputs(row.exclusions, row.root), text(groups.default).filter((input) => !text(bare.default).includes(input)));
    row.owner = compare(file, row.root, "owner", row.owner, text(groups.default).some((input) => input.startsWith(`!{workspaceRoot}/${row.owner}/**/`)) ? row.owner : row.root);
  }
  rmSync(ws, { recursive: true, force: true });
  save(file, corpus);
}

{
  const file = "named-groups/named-groups.json", corpus = read(file);
  for (const row of corpus.cases) {
    const facts = row.facts, ws = fixture({ [`${facts.root}/keep`]: "" });
    const opaque = await import(join(library, "🏗️build/📥️inputs/👻️opaque-source/🟨️.mjs"));
    const real = opaque.opaqueSourceInputExclusionsV1("{projectRoot}") as string[];
    const digits = real[0]!.split("[a-f0-9]").length - 1, prefixes = real.filter((_, index) => index % 2 === 0).map((input) => input.slice("!{projectRoot}/**/".length).split("[")[0]);
    facts.opacity = compare(file, row.name, "facts.opacity (the producer's constant)", facts.opacity, { prefixes, digestHex: digits });
    const examples = coordinates.exampleCollectionInputs("{projectRoot}") as string[];
    facts.exampleCollections = compare(file, row.name, "facts.exampleCollections (constant)", facts.exampleCollections, coordinates.EXAMPLE_COLLECTIONS);
    facts.moduleMember = compare(file, row.name, "facts.moduleMember (constant)", facts.moduleMember, examples[1]!.split("!(")[1]!.split(")")[0]);
    const groups = await infer(facts.root, ws, { name: "p", namedInputs: { default: facts.default, production: facts.production }, targets: {} }, {
      toolchains: facts.toolchains, runner: facts.runner,
      policy: { runtimeStateDirectories: facts.runtimeStateDirectories, generatedDirectories: facts.generatedDirectories, ephemeralOwnerGlobs: facts.ephemeralOwnerGlobs },
    });
    const outputs = facts.exclusions.length ? facts.exclusions : [];
    for (const name of ["default", "production"]) {
      const at = name === "default" ? groups[name].length : groups.default.length;
      const value = [...groups[name].slice(0, at), ...outputs.filter((input: string) => !groups[name].includes(input)), ...groups[name].slice(at)];
      row.expected[name] = compare(file, row.name, name, row.expected[name], value);
    }
    rmSync(ws, { recursive: true, force: true });
  }
  save(file, corpus);
}

{
  const file = "native-groups/native-groups.json", corpus = read(file);
  const opaque = await import(join(library, "🏗️build/📥️inputs/👻️opaque-source/🟨️.mjs"));
  for (const row of corpus.cases) {
    const facts = row.facts, cargo = facts.tools.includes("cargo"), ws = fixture({ [`${facts.root}/keep`]: "", ...(cargo ? { [facts.nativeManifest]: '[package]\nname="a"\nversion="0.0.0"\n' } : {}) });
    facts.examples = compare(file, row.name, "facts.examples (the producer's constant)", facts.examples, facts.examples?.length ? coordinates.exampleCollectionInputs("{projectRoot}").concat(coordinates.exampleCollectionInputs("{workspaceRoot}")) : facts.examples);
    facts.opaque = compare(file, row.name, "facts.opaque (constant)", facts.opaque, facts.opaque?.length ? opaque.opaqueSourceInputExclusionsV1("{projectRoot}") : facts.opaque);
    const groups = await infer(facts.root, ws, { name: "p", namedInputs: facts.declarations, targets: {} }, {
      toolchains: { javascript: empty, cargo: { ...empty, files: facts.cargoFiles ?? [] } }, policy: { generatedDirectories: facts.generatedDirectories }, sources: facts.nativeSources, tests: facts.nativeTests,
    });
    row.expected = row.expected.map(([name, provisional]: [string, unknown[]]) => {
      const value = groups[name] ?? [];
      const token = name === "cargoToolchain" ? provisional.filter((input: any) => input?.env?.startsWith("SEMIO_CARGO_LOCK_")) : [];
      return [name, compare(file, row.name, name, provisional, [...value, ...token])];
    });
    compare(file, row.name, "group names", row.expected.map((pair: [string]) => pair[0]).sort(), Object.keys(groups).filter((name) => !["default", "production"].includes(name)).sort());
    rmSync(ws, { recursive: true, force: true });
  }
  save(file, corpus);
}

{
  const file = "artifact-groups/artifact-groups.json", corpus = read(file);
  const facts = corpus.groups.facts, entries: string[][] = [];
  const ws = fixture({ "o/packages-scope/ts/📜️script.ts": corpus.suites.script, "o/packages-scope/ts/package.json": "{}", ...Object.fromEntries(corpus.suites.files.map((path: string) => [path, ""])) });
  const toolchains = { javascript: { ...empty, environment: facts.environment, commands: facts.commands } };
  const groups = await infer("o/packages-scope/ts", ws, { name: "p", tags: ["role:artifact", "language:typescript"], namedInputs: facts.declarations, targets: {} }, { toolchains, scopes: ["packages-scope"], artifact: facts.sources, command: facts.command, entries });
  corpus.suites.expected = compare(file, "suites", "expected", corpus.suites.expected, entries[0]!.slice(1));
  const managers = (await import(join(library, "⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs"))).default;
  facts.scopeConfig = compare(file, "groups", "facts.scopeConfig (the manager's constant)", facts.scopeConfig, managers.selectedManagerV1("javascript").scopeConfigName);
  facts.exclusions = compare(file, "groups", "facts.exclusions (derived from a declared output)", facts.exclusions, ["!{workspaceRoot}/o/packages-scope/ts/out", "!{workspaceRoot}/o/packages-scope/ts/out/**/*"]);
  const again = await infer("o/packages-scope/ts", ws, { name: "p", tags: ["role:artifact", "language:typescript"], namedInputs: facts.declarations, targets: { build: { outputs: ["{projectRoot}/out"] } } }, { toolchains, scopes: ["packages-scope"], artifact: facts.sources, command: facts.command });
  corpus.groups.expected = corpus.groups.expected.map(([name, provisional]: [string, unknown[]]) => [name, compare(file, "groups", name, provisional, again[name])]);
  unavailable.push({ file, case: "closure", reason: "typedScriptInputsV1 is not exported and walks real sources; the injected walk has no TypeScript counterpart" });
  rmSync(ws, { recursive: true, force: true });
  save(file, corpus);
}

{
  const file = "interning/interning.json", corpus = read(file);
  for (const row of corpus.cases) row.expected = compare(file, row.name, "expected", row.expected, Object.entries(inputs.internProjectInputGroups(Object.fromEntries(row.groups))));
  save(file, corpus);
}

{
  const file = "compaction/compaction.json", corpus = read(file);
  for (const row of corpus.globs) row[2] = compare(file, `${row[0]} ~ ${row[1]}`, "selects", row[2], inputs.buildInputPathMatchesV1(row[1], row[0]));
  for (const row of corpus.cases) {
    const names = row.inputs.filter((input: string) => input.startsWith("{workspaceRoot}/")).map((input: string) => input.slice(16));
    const ws = fixture(Object.fromEntries(names.map((path: string) => [path, path])));
    (globalThis as any).semioPublished = [];
    const result = inputs.compactSourceInputs(row.inputs, ws, row.policy.root, "bytes");
    const documents = (globalThis as any).semioPublished as string[];
    row.expected = compare(file, row.name, "expected", row.expected, result.map((input: any) => (input?.env ? "token" : input)));
    row.contracts = compare(file, row.name, "contracts", row.contracts, documents);
    rmSync(ws, { recursive: true, force: true });
  }
}

const index = await import(join(inference, "🟨️.mjs"));
const policyModule = await import(join(inference, "🎯️target-policy/🟨️.mjs"));
const hostPlatform = await import(join(library, "🏗️build/🎯️host-platform/🟦️.ts"));

{
  const file = "toolchain-targets/toolchain-targets.json", corpus = read(file), analyzer = index.prepareSourceAnalysesV1();
  const observation = await import(join(library, "🏗️build/👁️observation/🟨️.mjs"));
  for (const row of corpus.cases) {
    const ws = fixture(row.script === undefined ? {} : { "a/📜️script.ts": row.script });
    let typescript: unknown, refusal: string | undefined;
    try {
      const needs = row.script !== undefined && row.name === "wasm" && observation.observedSourceAnalysisV1(analyzer.script, join(ws, "a/📜️script.ts")).wasm;
      let target = policyModule.withWasmTooling({ [row.name]: row.target }, needs)[row.name];
      if (target.metadata?.semio?.hostPlatformOutputsV1) target = hostPlatform.withHostPlatformOutputsV1(target, row.platform ?? "linux");
      typescript = target;
    } catch (error) {
      refusal = (error as Error).message;
    }
    if (row.refusal) row.refusal = compare(file, row.title, "refusal", row.refusal, refusal?.includes(row.refusal) ? row.refusal : (refusal ?? "admitted"));
    else row.expected = compare(file, row.title, "expected", row.expected, typescript ?? `refused: ${refusal}`);
    rmSync(ws, { recursive: true, force: true });
  }
  save(file, corpus);
}

{
  const file = "compaction/compaction.json", corpus = read(file), name = "the producer's own helpers and digest files join a closure of this checkout";
  const exact = ["{workspaceRoot}/bunfig.toml"];
  (globalThis as any).semioPublished = [];
  const result = inputs.compactSourceInputs(exact, workspace, ".", "bytes") as any[];
  const added = {
    name,
    policy: { ...corpus.cases[0].policy, root: ".", helpers: inputs.compactionHelperPathsV1(workspace), digestFiles: result.filter((input) => typeof input === "string").map((input) => input.slice("{workspaceRoot}/".length)) },
    inputs: exact,
    expected: result.map((input) => (input?.env ? "token" : input)),
    contracts: (globalThis as any).semioPublished,
  };
  corpus.cases = [...corpus.cases.filter((row: any) => row.name !== name), added];
  checked.push(`${file} · ${name} · added`);
  save(file, corpus);
}

writeFileSync(report, JSON.stringify({ checked, changed, unavailable }, null, 1));
console.log(`checked ${checked.length}, different ${changed.length}, without a counterpart ${unavailable.length}`);
for (const row of changed) console.log(`- ${row.file} · ${row.case} · ${row.part}\n    hand: ${String(JSON.stringify(row.provisional)).slice(0, 700)}\n    ts:   ${String(JSON.stringify(row.typescript)).slice(0, 700)}`);
