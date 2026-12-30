import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import { readJobEvidence, validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";

const args = ["--site", "candidate", "--run", "comments-job", "--gates", "comments-pagination"];
const ranges = [[0, 39], [40, 79], [80, 83], [40, 79], [44, 83]];

function witness(locale, bytes) {
  const title = locale === "en" ? "Comments" : "Kommentare";
  return [{
    step: locale + ": comments pagination and page reanchor",
    pass: true,
    evidence: {
      phase: "complete", error: "", opened: true, selected: true, selectedText: "Comment 0 83",
      fixture: { sha256: createHash("sha256").update(bytes).digest("hex"), bytes: bytes.length, pages: 2, count: 84, slot83: 167, readers: ["pypdf", "pymupdf"] },
      windows: ranges.map(([first, last]) => ({
        first, last, count: last - first + 1,
        firstText: "Comment 0 " + first, lastText: "Comment 0 " + last,
        summary: title + ": 84 · " + (first + 1) + "–" + (last + 1),
      })),
      firstPreviousDisabled: true, lastNextDisabled: true, page2: true,
    },
  }, {
    step: locale + " comments pagination: no console errors beyond known noise", pass: true, evidence: { faults: [], intended: [] },
  }];
}

test("comments pagination is scheduled per locale and requires a release seal", () => {
  assert.throws(() => plan(args), /require --site-seal/u);
  const selected = plan([...args, "--site-seal", "seal.json"]);
  assert.deepEqual(selected.jobs.map(({ name, script, args }) => [name, script, args]), [
    ["comments-pagination-en", "comments-pagination-journey.ts", ["en"]],
    ["comments-pagination-de", "comments-pagination-journey.ts", ["de"]],
  ]);
});

test("sealed acceptance binds exact locale verdicts to that job's fixture", async () => {
  const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "comments-sealed-"));
  const bytes = Buffer.from("bounded comments fixture");
  try {
    for (const job of plan([...args, "--site-seal", "seal.json"]).jobs) {
      const [locale] = job.args;
      const data = witness(locale, bytes);
      assert.equal(validateJobEvidence(job, data).pass, true);
      assert.equal(validateJobEvidence(job, witness(locale === "en" ? "de" : "en", bytes)).pass, false);
      data[1].evidence.intended = undefined;
      assert.equal(validateJobEvidence(job, data).pass, false);
      const jobDir = join(dir, job.name);
      await mkdir(jobDir);
      await writeFile(join(jobDir, "journey.json"), JSON.stringify(witness(locale, bytes)));
      const fixture = join(jobDir, locale + "-comments.pdf");
      await writeFile(fixture, bytes);
      assert.equal((await readJobEvidence(dir, job)).pass, true);
      await writeFile(fixture, Buffer.alloc(bytes.length));
      assert.equal((await readJobEvidence(dir, job)).reason, "invalid-comments-pagination-artifact");
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
