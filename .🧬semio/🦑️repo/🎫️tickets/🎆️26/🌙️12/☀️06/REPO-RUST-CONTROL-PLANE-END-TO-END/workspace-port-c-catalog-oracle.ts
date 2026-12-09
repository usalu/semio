// Records the catalog vectors from the TypeScript owner (bun): synthetic mini repositories run through the REAL SchemaScript methods and
// inventory functions. Usage: bun workspace-port-c-catalog-oracle.ts <out.json>
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";

const REAL = "/Users/ueli/Documents/semio";
const LIB = `${REAL}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`;
const catalogMod = await import(`${LIB}/🔍️discovery/🧾️schema-scope-catalog/🟦️.ts`);
const authority = await import(`${LIB}/🔍️discovery/🔐️taxonomy-authority/🟦️.ts`);
const { SchemaScript } = await import(`${LIB}/🎛️commands/🧬️schema/🟦️.ts`);
const taxonomy = authority.loadCatalogTaxonomy();
const BASE = taxonomy.schemaExportResolution.idBase as string;
const DIALECT = taxonomy.schemaJsonDialect as string;
const kindLeaf = (kind: string): string => authority.canonicalPrimaryFilenameForKind(kind, taxonomy);
const JSON_LEAF = kindLeaf("json"), RUST = kindLeaf("rust-source"), TS = kindLeaf("typescript-source"), GQL = kindLeaf("graphql"), PROTO = kindLeaf("protobuf");
const formatKeys = Object.keys(taxonomy.schemaFormats) as string[];
const F = { rust: formatKeys.find((k) => k.endsWith("rust"))!, ts: formatKeys.find((k) => k.endsWith("typescript"))!, json: formatKeys.find((k) => k.endsWith("jsonschema"))! };
const FACET = taxonomy.schemaScopeOwnerLevels.facetDirName as string;
const MUT = taxonomy.schemaScopeOwnerLevels.mutationsFacetDirName as string;
const MOD = "🧰️framework/🔨️modules";
const LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const doc = (id: string | null, body: Record<string, unknown>, dialect: string | null = DIALECT) => JSON.stringify({ ...(dialect ? { $schema: dialect } : {}), ...(id ? { $id: BASE + id } : {}), ...body }, null, 2) + "\n";
const object = (title: string, extra: Record<string, unknown> = {}) => ({ title, type: "object", properties: { name: { type: "string" } }, ...extra });
const pretty = (value: unknown) => JSON.stringify(value, null, 2) + "\n";

type Case = { name: string; files: Record<string, string>; testDomain?: boolean; runs: { args: string[]; dump?: unknown; fileSetup?: Record<string, string> }[] };
const cases: Case[] = [];
const add = (name: string, files: Record<string, string>, runs: Case["runs"] = [{ args: ["check"] }], testDomain = true) => cases.push({ name, files, runs, testDomain });
const m = (name: string) => `${MOD}/${name}/${FACET}`;

add("empty repository", {}, [{ args: ["check"] }, { args: ["generate"] }, { args: ["generate", "--check"] }, { args: ["docs"] }, { args: ["audit", "--out", "out/audit"] }, { args: ["generate", "--check"] }, { args: ["bogus"] }, { args: [] }, { args: ["entries", "--rust-entries"] }, { args: ["audit"] }, { args: ["check", "--report"] }]);

const alpha = {
  [`${m("alpha")}/${JSON_LEAF}`]: doc("framework/alpha/schema.json", { ...object("Alpha"), $defs: { Beta: object("Beta"), Gamma: object("Gamma", { "x-semio-formats": [F.json, F.rust] }), Delta: { enum: ["a", "b"] } } }),
  [`${m("alpha")}/${RUST}`]: "pub struct Alpha {}\npub enum Beta {}\n// pub struct Delta\npub use crate::inner::Gamma;\n",
  [`${m("alpha")}/${TS}`]: "export interface Alpha {}\nexport type Beta = {};\nexport function parseDelta() {}\nexport type { Gamma };\n",
  [`${m("alpha")}/${GQL}`]: "type Alpha { id: ID }\n",
  [`${m("alpha")}/${PROTO}`]: "message Alpha {}\nenum Beta {}\n",
  [`${m("alpha")}/${FACET.slice(0, 0)}ignored.txt`]: "not a leaf\n",
  [`${m("beta")}/${JSON_LEAF}`]: doc("framework/beta/schema.json", { ...object("Beta2"), properties: { link: { $ref: `${BASE}framework/alpha/schema.json#/$defs/Beta` }, deep: { $ref: `${BASE}framework/alpha/schema.json#/$defs/Beta/properties/name` }, local: { $ref: "#/$defs/Thing" } }, $defs: { Thing: { type: "string" } } }),
  [`${m("beta")}/${RUST}`]: "pub struct Beta2 {}\n",
};
add("scopes exports formats and references", alpha, [{ args: ["generate"] }, { args: ["check"] }, { args: ["generate", "--check"] }, { args: ["docs"] }, { args: ["check", "--report", "reports/check.jsonl"] }, { args: ["audit", "--out", "out/audit"] }, { args: ["check", "--fixture-boundary"] }]);

add("broken documents", {
  [`${m("a")}/${JSON_LEAF}`]: "{ not json",
  [`${m("b")}/${JSON_LEAF}`]: "[1,2]",
  [`${m("c")}/${JSON_LEAF}`]: doc("framework/c/schema.json", { ...object("C"), $defs: { Lower: { type: "string" }, Empty: { enum: [] }, Nested: { properties: { x: { enum: [] } } } } }, "http://example.com/other"),
  [`${m("d")}/${JSON_LEAF}`]: doc("not-an-id", object("D")),
  [`${m("e")}/${JSON_LEAF}`]: doc(null, object("E")),
  [`${m("f")}/${JSON_LEAF}`]: doc("framework/f/schema.json", { ...object("F"), "x-semio-mutationKinds": ["a"], $defs: { Fine: { type: "string", "x-semio-formats": ["nope"] }, Other: { type: "string", "x-semio-formats": [] }, Third: { type: "string", "x-semio-formats": [F.json, F.json, F.rust] } } }),
  [`${m("g")}/${JSON_LEAF}`]: doc("framework/g/schema.json", { title: "lowercase", type: "object", properties: { r: { $ref: "relative.json" }, s: { $ref: `${BASE}framework/missing/schema.json#/$defs/X` }, t: { $ref: `${BASE}framework/f/schema.json#/definitions/Y` }, u: { $ref: "#/properties/missing" }, w: { $ref: `${BASE}framework/f/schema.json#/$defs/Absent` }, v: { $ref: `${BASE}Not_Valid/x.json` } } }),
  [`${m("h")}/${JSON_LEAF}`]: "",
  [`${m("i")}/${JSON_LEAF}`]: "{\"a\":1,}",
  [`${m("j")}/${JSON_LEAF}`]: "null",
});

add("ids duplicate ambiguous and inconsistent", {
  [`${m("p")}/${JSON_LEAF}`]: doc("framework/p/schema.json", object("P")),
  [`${m("p")}/📸️snapshot/${JSON_LEAF}`]: doc("framework/p/snapshot.json", object("PS")),
  [`${m("p")}/🔺️diff/📝️text/${JSON_LEAF}`]: doc("framework/p/diff/text.json", object("PD")),
  [`${m("p")}/💡️inferences/${JSON_LEAF}`]: doc("framework/other/inferences.json", object("PI")),
  [`${m("p")}/${MUT}/${JSON_LEAF}`]: doc("framework/p/other.json", { oneOf: [] }),
  [`${m("q")}/${JSON_LEAF}`]: doc("framework/p/schema.json", object("Q")),
  [`${m("r")}/${JSON_LEAF}`]: doc("framework/r/schema.json", object("R")),
  [`${m("r")}/📸️snapshot/${JSON_LEAF}`]: doc(null, object("RS")),
  [`${m("s")}/${JSON_LEAF}`]: doc("framework/s/schema.json", { ...object("S"), properties: { a: { $ref: `${BASE}framework/r/schema.json` } }, $defs: { Same: object("Same") } }),
  [`${m("s")}/📸️snapshot/${JSON_LEAF}`]: doc("framework/s/snapshot.json", { ...object("SS"), $defs: { Same: object("Same2") } }),
  [`${m("t")}/${JSON_LEAF}`]: doc("framework/t/schema.json", object("T")),
  [`${m("t")}/${MUT}/${JSON_LEAF}`]: doc("framework/t/mutations.json", { oneOf: [] }),
  [`${m("t")}/${MUT}/set-name/${JSON_LEAF}`]: pretty({ semanticKind: "set-name" }),
  [`${m("t")}/${MUT}/set-name/${FACET}/${JSON_LEAF}`]: doc("framework/t/mutation/set-name/schema.json", object("SetName")),
  [`${m("t")}/${MUT}/bad-id/${JSON_LEAF}`]: pretty({ semanticKind: "bad-id" }),
  [`${m("t")}/${MUT}/bad-id/${FACET}/${JSON_LEAF}`]: doc("framework/t/wrong.json", object("BadId")),
  [`${m("t")}/${MUT}/absent/${JSON_LEAF}`]: pretty({ semanticKind: "absent" }),
  [`${m("t")}/${MUT}/unrelated/${JSON_LEAF}`]: pretty({ other: 1 }),
  [`${m("u")}/${JSON_LEAF}`]: doc("framework/u/schema.json", object("U")),
  [`${m("u")}/${MUT}/${JSON_LEAF}`]: doc("framework/u/wrong-aggregate.json", { oneOf: [] }),
});

add("owner levels and levels excluded", {
  ["random/dir/" + FACET + "/" + JSON_LEAF]: doc("random/dir/schema.json", object("Random")),
  [`${m("viaref")}/${JSON_LEAF}`]: doc("framework/viaref/schema.json", { ...object("ViaRef"), properties: { r: { $ref: `${BASE}random/dir/schema.json` } } }),
  [FACET + "/" + JSON_LEAF]: doc("framework/root/schema.json", object("RootLevel")),
  [`${MOD}/nested/${FACET}/inner/${FACET}/${JSON_LEAF}`]: doc("framework/nested/inner/schema.json", object("Inner")),
  [`${MOD}/nested/${FACET}/${JSON_LEAF}`]: doc("framework/nested/schema.json", object("Nested")),
  [`${MOD}/nested/${FACET}/${RUST}`]: "pub struct Nested {}\n",
  [`${MOD}/📦️packages/${FACET}/${JSON_LEAF}`]: doc("framework/packages/schema.json", object("Excluded")),
  [`✏️s/🔌️plugins/demo/${FACET}/${JSON_LEAF}`]: doc("app/demo/schema.json", object("Plugin")),
  [`✏️s/🔌️plugins/demo/✏️editor/🎚️config/${FACET}/${JSON_LEAF}`]: doc("app/demo/config.json", object("Config")),
  [`${MOD}/📜️wit/${FACET}/${JSON_LEAF}`]: doc("framework/wit/schema.json", object("Wit")),
});

add("rust macros and incompleteness", {
  [`${m("macros")}/${JSON_LEAF}`]: doc("framework/macros/schema.json", { title: "Mac", type: "object", $defs: { Plain: object("Plain"), PlainDelta: object("x"), PlainRemoval: object("x"), RowPatch: object("x"), RowPatchInsertion: object("x"), Hidden: object("x"), InString: object("x"), Structy: object("x") } }),
  [`${m("macros")}/${RUST}`]: `use x;\nlist_delta! { pub PlainDelta of Plain { removal: PlainRemoval, insertion: Missing } }\nrow_patch!(RowPatch { #[doc = "x"] modification: RowPatchInsertion });\n// list_delta! { Hidden { } }\nconst S: &str = "struct InString";\npub struct Structy;\n`,
  [`${m("macros")}/${TS}`]: "export {};\n",
  [`${m("macros")}/${GQL}`]: "",
  [`${m("restrict")}/${JSON_LEAF}`]: doc("framework/restrict/schema.json", { title: "Res", type: "object", $defs: { OnlyJson: { type: "object", "x-semio-formats": [F.json] }, Both: { type: "object" } } }),
  [`${m("restrict")}/${RUST}`]: "pub struct Both;\n",
  [`${m("wit")}/${JSON_LEAF}`]: doc("framework/wit2/schema.json", object("W")),
});

const nonSchemaJson = pretty({ hello: "world" });
add("fixtures corpora and inert data", {
  [`${MOD}/fx/🧪️tests/specimen.json`]: pretty({ input: { type: "object" } }),
  [`${MOD}/fx/🧪️tests/embedded.json`]: pretty({ cases: [{ schema: { type: "string" }, valid: true }] }),
  [`${MOD}/fx/🧪️tests/authority.json`]: doc("framework/fx/other.json", object("Authority")),
  [`${MOD}/fx/🧪️tests/plain.json`]: nonSchemaJson,
  [`${MOD}/fx/🧪️tests/🧫️fixtures/x/${FACET}/${JSON_LEAF}`]: doc("framework/fx/x.json", object("InFixture")),
  [`${MOD}/fx/🧪️tests/🧫️fixtures/a.schema.json`]: doc(null, object("Dotted")),
  [`${MOD}/fx/🧪️tests/🧫️fixtures/inert/${JSON_LEAF}`]: pretty({ inertSchemaData: ["declared.json"] }),
  [`${MOD}/fx/🧪️tests/🧫️fixtures/inert/declared.json`]: doc(null, object("Declared")),
  [`${MOD}/fx/🧪️tests/🧫️fixtures/inert/undeclared.json`]: doc(null, object("Undeclared")),
  [`${MOD}/fx/🧪️tests/🧫️fixtures/inert/${FACET}/${JSON_LEAF}`]: doc("framework/fx/inert.json", object("InertContract")),
  [`${MOD}/fx2/${FACET}/${JSON_LEAF}`]: doc("framework/fx2/schema.json", { title: "Fx2Cases", type: "object", properties: { cases: { const: [{ input: 1, expected: 2 }] } }, $defs: { LiveVectors: { type: "object", properties: { rows: { type: "array", items: { type: "object", properties: { input: { type: "string" }, expected: { type: "string" } } } } } }, Ordinary: object("Ordinary"), OtherReport: { type: "object", properties: { expected: { type: "string" }, cases: { type: "array", items: { type: "object", properties: { input: { type: "string" }, expected: { type: "string" } } } } } } } }),
  [`${MOD}/fx3/spec/other.json`]: doc("framework/fx3/loose.json", { title: "LooseCases", type: "object", properties: { vectors: { const: [{ input: 1, expect: 2 }] } }, $defs: { SomeVectors: { type: "object", properties: { expect: { type: "string" } } } } }),
  [`${MOD}/fx3/spec/plain.json`]: nonSchemaJson,
  [`${MOD}/fx3/spec/typed.json`]: pretty({ type: "object", properties: { a: { type: "string" } } }),
  [`${MOD}/fx3/spec/dialect.json`]: pretty({ $schema: "https://json-schema.org/draft/2020-12/schema" }),
  [`${MOD}/fx3/spec/defs.json`]: pretty({ $defs: { A: { type: "string" } } }),
});

add("walk exclusions", {
  [`${m("walk")}/${JSON_LEAF}`]: doc("framework/walk/schema.json", object("Walk")),
  [`.hidden/${FACET}/${JSON_LEAF}`]: doc("framework/hidden/schema.json", object("Hidden")),
  [`node_modules/pkg/${FACET}/${JSON_LEAF}`]: doc("framework/nm/schema.json", object("NM")),
  [`target-x/${FACET}/${JSON_LEAF}`]: doc("framework/target/schema.json", object("Target")),
  [`compose/${FACET}/${JSON_LEAF}`]: doc("framework/compose/schema.json", object("Compose")),
  [`temp/compose/${FACET}/${JSON_LEAF}`]: doc("framework/temp/schema.json", object("TempCompose")),
  [`vendored/sub/${FACET}/${JSON_LEAF}`]: doc("framework/vendored/schema.json", object("Vendored")),
  [".gitmodules"]: "[submodule \"vendored\"]\n\tpath = vendored/sub\n\turl = x\n[submodule \"y\"]\n  path=./other/dir/\n",
  [`${MOD}/old/🧬️contracts/x.json`]: pretty({ a: 1 }),
  [`${MOD}/old/🧬️contracts/deep/y.json`]: pretty({ a: 1 }),
  [`${MOD}/old/${FACET}.json`]: pretty({ a: 1 }),
  [`${MOD}/old/z.schema.json`]: pretty({ a: 1 }),
});

// verify and entries against dumps
const verifyFiles = alpha;
const dumpOf = (entries: unknown[], contractId = "schema-export-registry-entries-v1") => ({ contractId, generator: "oracle", entries });
const e = (scope: string, exp: string, format: string) => ({ scope, export: exp, format });
add("verify with registry dumps", verifyFiles, [
  { args: ["generate"] }, { args: ["docs"] },
  { args: ["verify"], dump: dumpOf([e("framework.alpha", "Alpha", "rust"), e("framework.alpha", "Alpha", "typescript"), e("framework.alpha", "Alpha", "graphql"), e("framework.alpha", "Alpha", "protobuf"), e("framework.alpha", "Alpha", "jsonschema")]) },
  { args: ["verify", "--rust-entries-complete"], dump: dumpOf([e("framework.alpha", "Alpha", "rust"), e("framework.alpha", "Beta", "bogus"), e("framework.zzz", "X", "rust"), e("framework.alpha", "Nope", "rust"), e("framework.alpha", "Alpha", "wit")]) },
  { args: ["verify"], dump: dumpOf([], "other-contract") },
  { args: ["verify"], dump: dumpOf([]) },
]);
add("verify with a stale catalog", verifyFiles, [
  { args: ["generate"] }, { args: ["docs"] }, { args: ["generate", "--check"] },
  { args: ["verify", "--rust-entries"] }, { args: ["verify"], dump: dumpOf([e("framework.alpha", "Alpha", "rust")]) },
  { args: ["generate", "--check"], fileSetup: { [`${m("alpha")}/${RUST}`]: "pub struct Alpha {}\npub struct Added {}\n" } },
  { args: ["verify"], dump: dumpOf([e("framework.alpha", "Alpha", "rust")]) },
  { args: ["generate"], fileSetup: { [`${m("gamma")}/${JSON_LEAF}`]: doc("framework/gamma/schema.json", object("Gamma")) } },
  { args: ["generate", "--check"] },
  { args: ["verify"], dump: dumpOf([]) },
]);

const outPath = process.argv[2]!;

const listFiles = (root: string, prefix = ""): Record<string, string> => {
  const files: Record<string, string> = {};
  for (const entry of readdirSync(join(root, prefix), { withFileTypes: true })) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isSymbolicLink()) continue;
    if (entry.isDirectory()) Object.assign(files, listFiles(root, rel));
    else if (entry.isFile()) files[rel] = readFileSync(join(root, rel), "utf8");
  }
  return files;
};

class ExitSignal { constructor(readonly code: number) {} }
const TEST_DOMAIN = taxonomy.testDomainPath as string;

async function runCommand(root: string, args: string[], dump?: unknown) {
  const script = Object.create(SchemaScript.prototype) as any;
  script.root = root; script.repoRoot = root; script.invocation = {};
  const out: string[] = [], err: string[] = [];
  const log = console.log, error = console.error, exit = process.exit;
  console.log = (...parts: unknown[]) => { out.push(parts.join(" ")); };
  console.error = (...parts: unknown[]) => { err.push(parts.join(" ")); };
  (process as any).exit = (code?: number) => { throw new ExitSignal(code ?? 0); };
  process.exitCode = 0;
  let code: number | undefined;
  try {
    if (args[0] === "verify") await script.verify(args.slice(1), dump);
    else await script.run(args);
  } catch (error_) {
    if (error_ instanceof ExitSignal) code = error_.code;
    else { err.push((error_ as Error).message); code = 1; }
  } finally { console.log = log; console.error = error; (process as any).exit = exit; }
  const exitCode = code ?? (typeof process.exitCode === "number" ? process.exitCode : 0);
  process.exitCode = 0;
  return { stdout: out, stderr: err, exitCode };
}

const inventoryOf = (root: string) => {
  const inv = catalogMod.inventorySchemaScopes(root, taxonomy);
  return {
    catalog: catalogMod.renderSchemaCatalog(inv.catalog),
    document: catalogMod.renderSchemaCatalogDocument(inv.catalog),
    diagnostics: inv.diagnostics, placement: inv.placement, definitionModules: inv.definitionModules,
    modules: inv.modules.map((x: any) => ({ modulePath: x.modulePath, ownerPath: x.ownerPath, level: x.level, facetKindId: x.facetKindId, scopeId: x.scopeId })),
  };
};

const recorded: unknown[] = [];
for (const item of cases) {
  const root = mkdtempSync(join(tmpdir(), "catalog-oracle-"));
  try {
    mkdirSync(join(root, LIBRARY), { recursive: true });
    for (const [rel, text] of Object.entries(item.files)) { mkdirSync(dirname(join(root, rel)), { recursive: true }); writeFileSync(join(root, rel), text); }
    if (item.testDomain) { mkdirSync(dirname(join(root, TEST_DOMAIN)), { recursive: true }); symlinkSync(`${REAL}/${TEST_DOMAIN}`, join(root, TEST_DOMAIN)); }
    const inventory = inventoryOf(root);
    const runs: unknown[] = [];
    for (const run of item.runs) {
      for (const [rel, text] of Object.entries(run.fileSetup ?? {})) { mkdirSync(dirname(join(root, rel)), { recursive: true }); writeFileSync(join(root, rel), text); }
      const before = listFiles(root);
      const result = await runCommand(root, run.args, run.dump);
      const after = listFiles(root);
      const written: Record<string, string> = {};
      for (const [rel, text] of Object.entries(after)) if (before[rel] !== text) written[rel] = text;
      runs.push({ args: run.args, ...(run.dump === undefined ? {} : { dump: run.dump }), ...(run.fileSetup === undefined ? {} : { fileSetup: run.fileSetup }), ...result, written });
    }
    recorded.push({ name: item.name, files: item.files, testDomain: item.testDomain ?? false, inventory, runs });
  } finally { rmSync(root, { recursive: true, force: true }); }
}
const sharedModule = await import(`${REAL}/${TEST_DOMAIN}/📦️packages/🟦️typescript/🟦️.ts`);
writeFileSync(outPath, JSON.stringify({ version: 1, generatedBy: "workspace-port-c-catalog-oracle.ts (bun, TypeScript SchemaScript and inventory)", sharedCodes: [...sharedModule.SCHEMA_DIAGNOSTIC_CODES], cases: recorded }, null, 2) + "\n");
console.log(`recorded ${recorded.length} cases -> ${outPath}`);
