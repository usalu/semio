import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import Ajv from "ajv";

const mutations = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any//🧬️schema/🧬️mutations/";
const retainedOutput = mutations + "🧳️native-singletons/📊️outputs/";
const deriveOutput = mutations + "✨️derive/📊️outputs/";
const reference = mutations + "🔋️model/";
const rustSources = [retainedOutput + "🦀️.rs", retainedOutput + "tests.rs", deriveOutput + "🦀️.rs"];
for (const mutation of ["📊️add-output-variable", "📉️remove-output-variable"]) {
  for (const leaf of ["🦀️.rs", "🔺️diff/🦀️.rs", "↩️inverse/🦀️.rs", "🧪️tests/⛔️refuses/🦀️.rs"]) {
    rustSources.push(reference + mutation + "/" + leaf);
  }
}
rustSources.push(reference + "📉️remove-output-variable/🧪️tests/✅️drops/🦀️.rs",
  mutations + "🧪️tests/🔬️middle-row-laws/🦀️.rs", mutations + "🧪️tests/🔬️fixtures/🧵️probe-corpus/🦀️.rs");

type Row = {name: string; key: string; reporting_frequency: string};
type Operation = {name: string; key: string; reportingFrequency: string; index?: number | null};
type Case = {id: string; insert: boolean; before: Row[]; payload: Operation; outcome: string; after?: Row[]; inverse?: Operation};
const law = JSON.parse(readFileSync(retainedOutput + "🔣️.json", "utf8")) as {identity: string[]; cases: Case[]};
const validate = new Ajv().compile({
  type: "object",
  additionalProperties: false,
  required: ["name", "key", "reportingFrequency"],
  properties: {
    name: {type: "string"},
    key: {type: "string"},
    reportingFrequency: {enum: ["Timestep", "Hourly", "Daily", "Monthly", "RunPeriod"]},
    index: {type: ["integer", "null"], minimum: 0},
  },
});

test("funded reporting fixture matches independent relational identity and inverse ranks", () => {
  expect(law.identity).toEqual(["name", "key", "reporting_frequency"]);
  using db = new Database(":memory:");
  db.run("CREATE TABLE registrations (rank REAL PRIMARY KEY, name TEXT, key TEXT, reporting_frequency TEXT, UNIQUE(name,key,reporting_frequency))");
  const insert = db.query("INSERT INTO registrations VALUES (?, ?, ?, ?)");
  const found = db.query("SELECT rank FROM registrations WHERE name=? AND key=? AND reporting_frequency=?");
  const remove = db.query("DELETE FROM registrations WHERE name=? AND key=? AND reporting_frequency=?");
  const ordered = db.query("SELECT name,key,reporting_frequency FROM registrations ORDER BY rank");
  for (const row of law.cases) {
    expect(validate(row.payload)).toBe(true);
    db.run("DELETE FROM registrations");
    row.before.forEach((value, index) => insert.run(index, value.name, value.key, value.reporting_frequency));
    const {name, key, reportingFrequency, index} = row.payload;
    const match = found.get(name, key, reportingFrequency) as {rank: number} | null;
    let outcome = "changed";
    if (row.insert) {
      const rank = index ?? row.before.length;
      if (!name.trim()) outcome = "invalid";
      else if (match) outcome = "duplicate";
      else if (rank > row.before.length) outcome = "missing";
      else insert.run(rank - 0.5, name, key, reportingFrequency);
    } else if (match) {
      expect({name, key, reportingFrequency, index: match.rank}).toEqual(row.inverse);
      remove.run(name, key, reportingFrequency);
    } else outcome = "missing";
    expect(outcome).toBe(row.outcome);
    expect(ordered.all()).toEqual(row.after ?? row.before);
  }
  expect(validate({name: "Temperature", key: "*"})).toBe(false);
});

test("mounted reference schema uses the same complete identity", async () => {
  const add = await Bun.file(reference + "📊️add-output-variable/🧬️schema/🔣️.json").json();
  const remove = await Bun.file(reference + "📉️remove-output-variable/🧬️schema/🔣️.json").json();
  for (const operation of [add, remove]) expect(operation["x-semio-energy-operation"].identity).toEqual(law.identity);
  const validate = new Ajv({strict: false}).compile(remove);
  expect(validate({mutation: "removeOutputVariable", name: "Temperature", key: "Zone", reportingFrequency: "Daily"})).toBe(true);
  expect(validate({mutation: "removeOutputVariable", name: "Temperature", key: "Zone"})).toBe(false);
  const ts = await import("typescript");
  const source = readFileSync(reference + "🟦️.ts", "utf8");
  const result = ts.transpileModule(source, {reportDiagnostics: true, compilerOptions: {target: ts.ScriptTarget.ESNext}});
  expect(result.diagnostics?.filter(item => item.category === ts.DiagnosticCategory.Error) ?? []).toEqual([]);
});

test("mounted Rust owners parse and the cadence comparison has its own demand", async () => {
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const name of rustSources) {
      const source = readFileSync(name, "utf8");
      const tree = parser.parse(source);
      expect(tree.rootNode.hasError()).toBe(false);
      if (name.includes("native-singletons") && !name.endsWith("tests.rs")) {
        expect(source).toContain('5=>Ok((Self::cadence_scan_demand(),1))');
        expect(source).toContain('progress=receipt(Self::cadence_scan_demand());');
      }
      tree.delete();
    }
  } finally { parser.delete(); }
});

test("the mounted retained and derive packages fit their test source boundaries", async () => {
  const {createRustSourceAnalysisV1, readRustSourceClosureV1, rustEmbeddedCeilingV1, rustSourceCountsV1} =
    await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
  const {effectiveCargoSourceBoundaryV1} =
    await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts");
  const {default: policy} =
    await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json", {with: {type: "json"}});
  const root = process.cwd();
  const manifests = ["🧳️native-singletons", "✨️derive"]
    .map(owner => mutations + owner + "/📦️packages/🦀️rust/Cargo.toml");
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "proc_macro", "test", "debug_assertions", "target_endian=little", "panic=abort", ...["8", "16", "32", "64", "ptr"].map(size => "target_has_atomic=" + size)];
  for (const manifest of manifests) {
    const doc = Bun.TOML.parse(readFileSync(manifest, "utf8")) as any;
    const directory = dirname(resolve(root, manifest));
    const input = await readRustSourceClosureV1([resolve(directory, doc.lib.path)], root, cfg, async name => {
      try { return readFileSync(name); } catch { return null; }
    }, {manifestDirectory: directory, generated() {}, compilerGenerated() {}}, createRustSourceAnalysisV1(), false);
    const counts = rustSourceCountsV1(input);
    const maximum = effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as Parameters<typeof effectiveCargoSourceBoundaryV1>[0],
      doc.package.metadata?.semio?.["rust-source-boundary"], {
        manifest, packageName: doc.package.name, target: doc.lib.name ?? doc.package.name.replaceAll("-", "_"), kind: "test",
      });
    expect(counts.bytes).toBeLessThanOrEqual(maximum.maxSourceBytes);
    expect(counts.lines).toBeLessThanOrEqual(maximum.maxActiveLines);
    expect(counts.files).toBeLessThanOrEqual(maximum.maxSourceFiles);
    expect(counts.embedded.bytes).toBeLessThanOrEqual(rustEmbeddedCeilingV1.bytes);
    expect(counts.embedded.files).toBeLessThanOrEqual(rustEmbeddedCeilingV1.files);
    console.log(doc.package.name, counts);
  }
});
