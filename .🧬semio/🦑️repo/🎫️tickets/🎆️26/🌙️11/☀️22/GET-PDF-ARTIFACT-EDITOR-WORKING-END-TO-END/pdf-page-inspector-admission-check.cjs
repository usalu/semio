const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const { DatabaseSync } = require("node:sqlite");

const { cases } = require("./pdf-page-inspector-admission-cases.json");
const model = fs.readFileSync(path.join(__dirname, "pdf-page-inspector-admission-model.rs"), "utf8");
const db = new DatabaseSync(":memory:");
const compare = db.prepare(`
  WITH RECURSIVE moves(step, page, hi, lo) AS (
    VALUES (0, $page, $hi, $lo)
    UNION ALL
    SELECT moves.step + 1, incoming.value,
      hi + (page <> incoming.value AND lo = 4294967295 AND hi < 4294967295),
      CASE WHEN page = incoming.value OR (hi = 4294967295 AND lo = 4294967295) THEN lo
           WHEN lo = 4294967295 THEN 0
           ELSE lo + 1 END
    FROM moves JOIN json_each($navigation) AS incoming ON incoming.key = moves.step
  )
  SELECT CAST($instance = $rendered_instance AND $document = $rendered_document AND $revision = $rendered_revision
    AND $artifact_generation = $rendered_artifact_generation AND page = $rendered_page AND hi = $rendered_hi AND lo = $rendered_lo
    AND (hi < 4294967295 OR lo < 4294967295) AS INTEGER) AS accepted
  FROM moves ORDER BY step DESC LIMIT 1
`);

const lanes = value => [Number(BigInt(value) >> 32n), Number(BigInt(value) & 0xFFFFFFFFn)];
const rustValue = value => `InspectorPage { instance: ${value.instance}, document: ${JSON.stringify(value.document)}, revision: [${Array.from(Buffer.from(value.revision, "hex"))}], artifact_generation: ${value.artifactGeneration}, page: ${value.page}, epoch: ${value.epoch} }`;
const rustChecks = [];
for (const { name, initial, navigate, rendered, admit } of cases) {
  const [hi, lo] = lanes(initial.epoch);
  const [renderedHi, renderedLo] = rendered ? lanes(rendered.epoch) : [-1, -1];
  const { accepted } = compare.get({
    page: initial.page, hi, lo, navigation: JSON.stringify(navigate),
    instance: initial.instance, document: initial.document, revision: initial.revision, artifact_generation: initial.artifactGeneration,
    rendered_instance: rendered?.instance ?? -1, rendered_document: rendered?.document ?? "", rendered_revision: rendered?.revision ?? "",
    rendered_artifact_generation: rendered?.artifactGeneration ?? "", rendered_page: rendered?.page ?? -1,
    rendered_hi: renderedHi, rendered_lo: renderedLo,
  });
  assert.equal(Boolean(accepted), admit, name);
  rustChecks.push(`let mut current = ${rustValue(initial)};`, ...navigate.map(page => `current.navigate(${page});`),
    `assert_eq!(current.accepts(${rendered ? "Some(" + rustValue(rendered) + ")" : "None"}), ${admit}, ${JSON.stringify(name)});`);
}
db.close();

const tmp = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "adia-"));
try {
  const file = path.join(tmp, "law.rs");
  const bin = path.join(tmp, process.platform === "win32" ? "law.exe" : "law");
  const output = spawn => ((spawn.error ? spawn.error.message + "\n" : "") + spawn.stderr + spawn.stdout).trim();
  const run = text => {
    fs.writeFileSync(file, text + "\nfn main() {\n" + rustChecks.join("\n") + "\n}\n");
    const result = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", file, "-o", bin], { encoding: "utf8", timeout: 60000 });
    assert.equal(result.status, 0, output(result));
    return spawnSync(bin, { encoding: "utf8", timeout: 3000 });
  };
  if (process.argv[2] === "--negative") {
    const weak = "self.epoch != u64::MAX && rendered == Some(*self)";
    assert.ok(model.includes(weak));
    const failed = run(model.replace(weak, "rendered.is_some_and(|seen| seen.instance == self.instance && seen.document == self.document && seen.revision == self.revision && seen.artifact_generation == self.artifact_generation && seen.page == self.page)"));
    assert.notEqual(failed.status, 0);
    assert.match(output(failed), /A to B to A/);
    console.log("The page-only authority fails after returning to the same page.");
  } else {
    const result = run(model);
    assert.equal(result.status, 0, output(result));
    console.log(`${cases.length} actor admission cases match the SQLite transition oracle.`);
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
