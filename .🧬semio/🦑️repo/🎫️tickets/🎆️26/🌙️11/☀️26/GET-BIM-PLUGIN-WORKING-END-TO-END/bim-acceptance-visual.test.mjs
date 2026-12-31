import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import { acceptanceEvidenceV1, collectVisualReviewV1, expectedGapChecksV1 } from "./bim-acceptance-runner.mjs";

const origin = "http://127.0.0.1:7010", group = "gaps-views";
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4AWP8DwQMQMDEAAUAPfgEADYYS7QAAAAASUVORK5CYII=", "base64");
const review = { check: "preview", group, status: "look", look: "Check the highlighted selection.", screenshot: "01-preview.png" };
const automated = { check: "selection", group, status: "ok", look: null, screenshot: null };
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));

async function withEvidence(body) {
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "visual-"));
  const save = (checks, url = origin) => writeFile(join(dir, "acceptance-gaps.json"), JSON.stringify({ url, checks }));
  try { await body(dir, save); } finally { await rm(dir, { recursive: true, force: true }); }
}

test("unreviewed visual work is distinct from automated acceptance", async () => {
  await withEvidence(async (dir, save) => {
    await save([review, automated]);
    await writeFile(join(dir, review.screenshot), png);
    const rows = await collectVisualReviewV1(dir, group, origin, undefined, [{check:"preview",look:review.look},{check:"selection",look:null}]);
    assert.deepEqual(rows, [{
      check: review.check, group, look: review.look, screenshot: join(dir, review.screenshot),
      sha256: createHash("sha256").update(png).digest("hex"),
    }]);
    assert.match(acceptanceEvidenceV1(dir, [{ name: group }], rows.length), /^Automated acceptance passed.*1 visual check pending/u);
    assert.match(acceptanceEvidenceV1(dir, [{ name: group }]), /^Acceptance passed/u);
  });
});

test("refuses failed, foreign or unavailable visual evidence from a successful child", async () => {
  await withEvidence(async (dir, save) => {
    const read = () => collectVisualReviewV1(dir, group, origin, undefined, [{check:"preview",look:review.look}]);
    await save([review], "http://127.0.0.1:7011");
    await assert.rejects(read, /Gap report origin/u);
    await save([{ ...review, group: "gaps-groups" }]);
    await assert.rejects(read, /Gap report check/u);
    await save([{ ...review, status: "failed" }]);
    await assert.rejects(read, /Gap report check/u);
    await save([{ ...review, screenshot: "../elsewhere.png" }]);
    await assert.rejects(read, /Missing visual evidence/u);
    await save([review]);
    await assert.rejects(read, /Missing visual evidence/u);
    await writeFile(join(dir, review.screenshot), "not a screenshot");
    await assert.rejects(read, /Invalid PNG/u);
  });
});

test("gap proof requires the exact English and German scenario checks", async () => {
  await withEvidence(async (dir, save) => {
    const expected = await expectedGapChecksV1(group, "");
    const vector = await Bun.file(new URL("./bim-gap-coverage.vectors.json", import.meta.url)).json();
    assert.equal(vector.group, group);
    const ids = expected.map(row => row.check);
    assert.deepEqual(ids, vector.checks);
    using db = new Database(":memory:");
    const complete = db.query("SELECT (SELECT count(*) FROM json_each(?1)) = (SELECT count(*) FROM json_each(?2)) AND NOT EXISTS (SELECT value FROM json_each(?2) EXCEPT SELECT value FROM json_each(?1)) AND (SELECT count(DISTINCT value) FROM json_each(?1)) = (SELECT count(*) FROM json_each(?1)) AS ok");
    assert.ok(ids.includes("sheet-displayed-ceiling-plan"));
    assert.ok(ids.some(id => id.endsWith("-de")));
    const rows = expected.map(({check, look}) => ({ check, group, status: look === null ? "ok" : "look", look, screenshot: look === null ? null : "00-" + check + ".png" }));
    for (const row of rows) if (row.screenshot) await writeFile(join(dir, row.screenshot), png);
    const read = () => collectVisualReviewV1(dir, group, origin, undefined, expected);
    for (const [cases, valid] of [[rows, true], [rows.filter(row => row.check !== "sheet-displayed-ceiling-plan"), false], [rows.filter(row => !row.check.endsWith("-de")), false], [[...rows, rows[0]], false], [[...rows, { ...automated, check: "unexpected" }], false]]) {
      assert.equal(Boolean(complete.get(JSON.stringify(cases.map(row => row.check)), JSON.stringify(ids)).ok), valid);
      await save(cases);
      if (valid) assert.deepEqual((await read()).map(row=>row.check), rows.filter(row=>row.status==="look").map(row=>row.check));
      else await assert.rejects(read, /Gap report (coverage|check)/u);
    }
    assert.deepEqual((await expectedGapChecksV1("gaps-editing", "wall-semantic-preview")).map(row=>row.check), ["wall-semantic-preview", "wall-semantic-preview-de"]);
  });
});

test("a required rendered check cannot be reported as automated", async () => {
  await withEvidence(async (dir, save) => {
    const expected = await expectedGapChecksV1("gaps-views", "outliner-open-view");
    const rows = expected.map(({check}) => ({check, group, status: "ok", look: null, screenshot: null}));
    await save(rows);
    await assert.rejects(collectVisualReviewV1(dir, group, origin, undefined, expected), /required visual review/u);
  });
});

test("the localized visual requirement and review prompt are canonical", async () => {
  await withEvidence(async (dir, save) => {
    const expected = await expectedGapChecksV1(group, "snap-toggles");
    assert.deepEqual(expected.map(row => row.check), ["snap-toggles", "snap-toggles-de"]);
    const rows = expected.map(({check, look}) => ({check, look, group, status: "look", screenshot: "00-" + check + ".png"}));
    const read = () => collectVisualReviewV1(dir, group, origin, undefined, expected);
    await save([rows[0], {...rows[1], status: "ok", look: null, screenshot: null}]);
    await assert.rejects(read, /required visual review for snap-toggles-de/u);
    await save([rows[0], {...rows[1], look: "An unrelated screenshot."}]);
    await assert.rejects(read, /required visual review for snap-toggles-de/u);
    for (const row of rows) await writeFile(join(dir, row.screenshot), png);
    await save(rows);
    assert.deepEqual((await read()).map(({check,look}) => ({check,look})), expected);
  });
});

test("Pages requires the editor-viewer round trip in both locales", async () => {
  const vector = await Bun.file(new URL("./bim-gap-coverage.vectors.json", import.meta.url)).json();
  const { group: roleGroup, checks } = vector.roles;
  const expected = await expectedGapChecksV1(roleGroup, "");
  const names = expected.map(row => row.check);
  assert.deepEqual(names.filter(name => checks.includes(name)), checks);
  await withEvidence(async (dir, save) => {
    const rows = expected.map(({check, look}) => ({ check, group: roleGroup, status: look === null ? "ok" : "look", look, screenshot: look === null ? null : "00-" + check + ".png" }));
    for (const row of rows) if (row.screenshot) await writeFile(join(dir, row.screenshot), png);
    using db = new Database(":memory:");
    const missing = db.query("SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)");
    await save(rows);
    await collectVisualReviewV1(dir, roleGroup, origin, undefined, expected);
    for (const check of checks) {
      const incomplete = rows.filter(row => row.check !== check);
      assert.deepEqual(missing.all(JSON.stringify(checks), JSON.stringify(incomplete.map(row=>row.check))), [{value:check}]);
      await save(incomplete);
      await assert.rejects(collectVisualReviewV1(dir, roleGroup, origin, undefined, expected), /Gap report coverage differs/u);
    }
  });
});
