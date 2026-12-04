import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { SqliteDatabaseV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import { validateTaxonomyTree } from "../../🗿️taxonomy-validation/🟦️.ts";
import fixture from "../🧫️fixtures/🗿️artifact-root-ownership/🔣️.json" with { type: "json" };

test("artifact-root findings occur once independently of subset count", () => {
  const capture = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!capture) throw new Error("SEMIO_TEST_ARTIFACT_DIR must name a ticket output directory");
  const db = new SqliteDatabaseV1(":memory:");
  const run = mkdtempSync(join(capture, "taxonomy-"));
  try {
    db.run("CREATE TABLE required (path TEXT PRIMARY KEY)");
    db.run("CREATE TABLE actual (path TEXT PRIMARY KEY)");
    for (const row of fixture.cases) {
      db.run("DELETE FROM required");
      db.run("DELETE FROM actual");
      const root = join(run, row.id), artifact = join(root, "🗿️artifacts/🧪️artifact");
      for (const path of row.directories) mkdirSync(join(artifact, path), { recursive: true });
      for (const path of row.files) {
        db.run("INSERT INTO actual VALUES (?1)", [path]);
        const dest = join(artifact, path);
        mkdirSync(dirname(dest), { recursive: true });
        writeFileSync(dest, "");
      }
      for (const path of row.required) db.run("INSERT INTO required VALUES (?1)", [path]);
      const expected = (db.query("SELECT path FROM required WHERE path NOT IN (SELECT path FROM actual) ORDER BY path").all() as { path: string }[]).map(({ path }) => path);
      const findings = validateTaxonomyTree(root, row.id);
      const prefix = row.id + ': artifact "🧪️artifact"';
      const rootFindings = findings.filter((finding) => finding.startsWith(prefix) && !finding.startsWith(prefix + " subset") && finding.includes(" is missing "));
      expect(rootFindings.map((finding) => finding.split(" is missing ")[1]).sort(), row.id).toEqual(expected);
      expect(findings.filter((finding) => finding.includes("has a forbidden ⚙️engine/"))).toHaveLength(row.subsetEngine ? 1 : 0);
      expect(findings.filter((finding) => finding.includes("📚️examples has no example slug"))).toHaveLength(row.subsetExamples ? 1 : 0);
    }
  } finally {
    db.close();
    rmSync(run, { recursive: true, force: true });
  }
});
