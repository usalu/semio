/** 🧬️ The TypeScript producer's own answers for the composed parts: release preparation, print documents, script providers and target fields. Usage: bun oracle-composed.ts <workspace> <report.json> <release|print|providers|fields> [--write] */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";

const [workspace, report, part, mode] = process.argv.slice(2) as [string, string, string, string?];
const port = dirname(import.meta.dirname), library = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"), inference = join(library, "🏗️build/🕸️graph/📥️inference");
const changed: unknown[] = [], unavailable: unknown[] = [];
let checked = 0;
const stable = (value: unknown): string => JSON.stringify(value, (_, item) => (item && typeof item === "object" && !Array.isArray(item) ? Object.fromEntries(Object.entries(item).sort()) : item));
const compare = <T>(file: string, name: string, at: string, provisional: T, typescript: T): T => {
  checked++;
  if (stable(provisional) !== stable(typescript)) changed.push({ file, case: name, part: at, provisional, typescript });
  return typescript;
};
const read = (path: string) => JSON.parse(readFileSync(join(port, path), "utf8"));
const save = (path: string, value: unknown) => mode === "--write" && writeFileSync(join(port, path), `${JSON.stringify(value, null, 2)}\n`);
const fixture = (files: Record<string, string>) => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "semio-oracle-"));
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
};
const component = async (stubs: Record<string, object>) => {
  const coordinates = await import(join(inference, "📍️coordinates/🟨️.mjs")), targetPolicy = await import(join(inference, "🎯️target-policy/🟨️.mjs"));
  const targets = await import(join(inference, "🧩️component-targets/🟨️.mjs"));
  targets.wire({ coordinates, targetPolicy, bootstrap: { loaded: {} }, ...stubs });
  return targets;
};

if (part === "release") {
  const file = "release-preparation/release-preparation.json", corpus = read(file);
  const { parse } = await import(join(workspace, "🧰️framework/🔨️modules/⚙️runtime/🪶️portable/📄️toml/🟦️.ts")).then((module) => ({ parse: module.parseTomlV1 }));
  const targets = await component({ scriptInputs: {}, nativeManifests: { readToml: (path: string) => parse(readFileSync(path, "utf8")), nativePreparation: (root: string) => [{ target: `gen:${root}` }] } });
  for (const row of corpus.cases) {
    const ws = fixture(Object.fromEntries(row.packages.map((root: string) => [`${root}/Cargo.toml`, '[package]\nname = "p"\nversion = "0.0.0"\n'])));
    let typescript: string[] | null;
    try {
      typescript = targets.withReleasePipelinePreparation({ name: "play", targets: { build: structuredClone(row.target) } }, ws, [], row.components).targets.build.dependsOn;
    } catch {
      typescript = null;
    }
    row.expected = compare(file, row.name, "dependsOn", row.expected, typescript);
    rmSync(ws, { recursive: true, force: true });
  }
  save(file, corpus);
}

if (part !== "release") await import(join(inference, "🟨️.mjs"));

if (part === "print") {
  const file = "print-documents/print-documents.json", corpus = read(file);
  const sources = [...corpus.catalog.documents.flatMap((row: any) => [row.texPath, ...row.sources]), ...corpus.catalog.librarySources];
  const ws = fixture({ [corpus.catalogPath]: JSON.stringify(corpus.catalog), ...Object.fromEntries(sources.map((path: string) => [corpus.directories.includes(`p/${path}`) ? `p/${path}/keep` : `p/${path}`, ""])) });
  const targets = await component({ scriptInputs: { relativeScriptInputs: async () => corpus.commandInputs.map((path: string) => `{workspaceRoot}/${path}`) }, nativeManifests: {} });
  const project = () => ({ name: "print", metadata: { printCatalog: corpus.catalogPath }, targets: structuredClone(corpus.targets) });
  let shared: unknown[] = [];
  try {
    const found = await targets.printDocumentTargets(project(), corpus.root, ws, undefined, (inputs: unknown[]) => ((shared = inputs), ["shared"]));
    corpus.expectedShared = compare(file, "catalog", "shared inputs", corpus.expectedShared, shared);
    for (const name of new Set([...Object.keys(corpus.expected), ...Object.keys(found)])) corpus.expected[name] = compare(file, "catalog", name, corpus.expected[name], found[name]);
    for (const [index, catalog] of corpus.refused.entries()) {
      writeFileSync(join(ws, corpus.catalogPath), JSON.stringify(catalog));
      let admitted = true;
      await targets.printDocumentTargets(project(), corpus.root, ws, undefined, () => ["shared"]).catch(() => (admitted = false));
      compare(file, `refused[${index}]`, "admitted", false, admitted);
    }
    save(file, corpus);
  } catch (error) {
    unavailable.push({ file, reason: (error as Error).message });
  }
  rmSync(ws, { recursive: true, force: true });
}

if (part === "providers") {
  const file = "script-providers/script-providers.json", corpus = read(file);
  try {
    const index = await import(join(inference, "🟨️.mjs")), scriptInputs = await import(join(inference, "🧭️script-inputs/🟨️.mjs"));
    const api = scriptInputs.closureApiV1(index.createScriptInputCache({ workspaceRoot: workspace, lateClosures: true }), workspace);
    let groups: [string, unknown][] = [];
    for (const row of corpus.designations) {
      let admitted = true;
      try {
        const readers = api.sharedClosureGroupReaders(row.root, row.declared);
        groups = await Promise.all(readers.map(async ([name, answer]: [string, () => Promise<any>]) => [name, scriptInputs.closureHandleOfV1(await answer())?.recipe]));
      } catch (error) {
        if (row.admitted) console.log("refused:", (error as Error).message.slice(0, 400));
        admitted = false;
      }
      row.admitted = compare(file, `${row.root} ${row.declared}`, "admitted", row.admitted, admitted);
    }
    corpus.expected = compare(file, "designation", "groups", corpus.expected, groups.sort(([left], [right]) => (left < right ? -1 : 1)));
    save(file, corpus);
  } catch (error) {
    unavailable.push({ file, reason: (error as Error).message });
  }
}

if (part === "fields") {
  const file = "fields/fields.json", corpus = read(file);
  const assembly = await import(join(inference, "🧱️project-assembly/🟨️.mjs"));
  for (const row of corpus.cases) {
    const root = row.artifact ? "o/📦️packages/ts" : row.ownerPrivate ? "🧰️framework/📦️packages/ts" : "r";
    const json = { name: "p", namedInputs: { x: ["{projectRoot}/x"] }, ...(row.artifact ? { tags: ["role:artifact", "language:typescript"] } : {}), targets: structuredClone(row.targets) };
    for (const [name, target] of Object.entries<any>(json.targets)) {
      if (row.artifact) delete target.inputs;
      if (row.artifact && row.authored[name]?.inputs) target.inputs = row.authored[name].inputs;
      if (row.ownerPrivate && target.cache) target.metadata = { semio: { ...target.metadata?.semio, cache: { version: 1, class: "deterministic", reason: "pure-function-of-inputs" } } };
    }
    if (row.contracts) (json.targets as any).generate = {};
    const ws = fixture({ [`${root}/project.json`]: JSON.stringify(json), [`${root}/📜️script.ts`]: "", [`${root}/package.json`]: "{}", "o/🟦️.ts": "", ...(row.ownerPrivate ? { "🧰️framework/🛍️products/keep": "", "🧰️framework/keep": "" } : {}) });
    try {
      const found = await assembly.projectWithDefaults(json, root, join(ws, root), ws, (row.contracts ?? []).map((contract: object) => ({ ownership: "owned", ownerPath: root, ...contract })), undefined, [], undefined, undefined, "source");
      for (const [pointer, expected] of Object.entries(row.expected)) compare(file, row.name, pointer, expected, pointer.split("/").slice(1).reduce((value: any, key) => value?.[key], found.targets) ?? null);
    } catch (error) {
      unavailable.push({ file, case: row.name, reason: (error as Error).message.slice(0, 300) });
    }
    rmSync(ws, { recursive: true, force: true });
  }
}

writeFileSync(report, JSON.stringify({ checked, changed, unavailable }, null, 1));
console.log(`${part}: checked ${checked}, different ${changed.length}, without an answer ${unavailable.length}`);
console.log(JSON.stringify({ changed, unavailable }).slice(0, 4000));
