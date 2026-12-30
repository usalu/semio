import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { capturedCaseFailureV1, matchesEvaluatedScalarV1, writeRunnableProofV1 } from "./runnable-proof.ts";
import fixture from "./runnable-proof.json" with { type: "json" };

test("only the pinned, error-free English candidate first visit produces proof", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "runnable-proof-"));
  try {
    for (const row of fixture.cases) {
      const area = join(dir, row.id), candidate = join(area, "candidate"), reportRoot = join(area, "report");
      await mkdir(candidate, { recursive: true });
      await mkdir(reportRoot, { recursive: true });
      const manifestPath = join(candidate, "manifest.json"), screenshotPath = join(reportRoot, "first-visit-en.png"), reportPath = join(reportRoot, "report.json");
      await writeFile(manifestPath, fixture.manifest);
      await writeFile(reportPath, JSON.stringify({ cases: [row] }));
      if (row.screenshot) await writeFile(screenshotPath, "image");
      const sha = createHash("sha256").update(fixture.manifest).digest("hex");
      if (row.changed) await writeFile(manifestPath, fixture.manifest + "changed");
      const binding = row.binding ? {candidate, release:"fixture-release", manifestPath, receiptSha256:sha} : undefined;
      const result = await writeRunnableProofV1({binding, entry:row, reportRoot, screenshotPath, reportPath, browserChannel:"chrome", screenshotCaptured:row.screenshot});
      expect(result !== undefined).toBe(row.written);
      if (result) {
        const receipt = JSON.parse(await readFile(result, "utf8"));
        expect(receipt).toMatchObject({candidate, release:"fixture-release", receiptSha256:sha, case:"first-visit", language:"en", screenshotPath, reportPath, browserChannel:"chrome"});
        expect(receipt.screenshotSha256).toBe(createHash("sha256").update(await readFile(screenshotPath)).digest("hex"));
        expect(Number.isFinite(Date.parse(receipt.completedAt))).toBe(true);
        expect(await writeRunnableProofV1({binding, entry:{...row,status:"failed"}, reportRoot, screenshotPath, reportPath, browserChannel:"chrome", screenshotCaptured:true})).toBeUndefined();
        expect(JSON.parse(await readFile(result, "utf8"))).toEqual(receipt);
      }
    }
  } finally { await rm(dir, {recursive:true,force:true}); }
});

test("a scalar proof requires the evaluated output segment", () => {
  for (const { result, port, value, text, matches } of fixture.evaluatedOutput) {
    expect(matchesEvaluatedScalarV1(text, result, port, value)).toBe(matches);
  }
});

test("a captured case requires an image and no runtime or request failures", () => {
  const db = new Database(":memory:");
  try {
    const expected = db.query(`
      SELECT CASE
        WHEN json_array_length(?1) + json_array_length(?2) > 0 THEN 'page or site request error after interaction'
        WHEN NOT ?3 THEN 'acceptance screenshot unavailable'
      END AS failure
    `);
    for (const { screenshot, errors, requestFailures } of fixture.cases) {
      const row = expected.get(JSON.stringify(errors), JSON.stringify(requestFailures), Number(screenshot)) as { failure: string | null };
      expect(capturedCaseFailureV1(screenshot, errors, requestFailures) ?? null).toBe(row.failure);
    }
  } finally { db.close(); }
});
