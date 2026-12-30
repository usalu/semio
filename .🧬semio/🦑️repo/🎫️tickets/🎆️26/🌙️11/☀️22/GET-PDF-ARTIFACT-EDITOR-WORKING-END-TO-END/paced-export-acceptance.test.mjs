import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import { readJobEvidence, validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";

const args = ["--site", "candidate", "--run", "paced", "--gates", "paced-export"];
const text = "First page\n\f\n\fThird page\n";
const files = { fixture: Buffer.from("fixture"), text: Buffer.from(text), images: Buffer.from("archive") };
const proof = key => ({ sha256: createHash("sha256").update(files[key]).digest("hex"), bytes: files[key].length });

test("release admission requires a seal and exact text and image evidence for each locale", async () => {
  assert.throws(() => plan(args), /require --site-seal/u);
  const jobs = plan([...args, "--site-seal", "seal.json"]).jobs;
  assert.deepEqual(jobs.map(job => job.name), ["paced-export-en", "paced-export-de"]);
  const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "export-acceptance-"));
  try {
    for (const job of jobs) {
      const [locale] = job.args;
      const rows = [{
        step: locale + ": paced text and image exports", pass: true,
        evidence: {
          phase: "complete", error: "", opened: true, textName: "document.txt", imageName: locale === "en" ? "images.zip" : "bilder.zip",
          fixture: { ...proof("fixture"), pages: 3, texts: ["First page", "", "Third page"], images: [["red", "blue", "red"], [], ["blue", "green", "red"]], readers: ["pypdf", "pymupdf"] },
          text: { ...proof("text"), utf8: text, pages: [0, 1, 2] },
          images: { ...proof("images"), entries: [{ name: "image-1-page-1.png", colour: "red" }, { name: "image-2-page-1.png", colour: "blue" }, { name: "image-3-page-3.png", colour: "green" }] },
        },
      }, {
        step: locale + " paced export: no console errors beyond known noise", pass: true, evidence: { faults: [], intended: [] },
      }];
      const folder = join(dir, job.name);
      await mkdir(folder);
      await writeFile(join(folder, locale + "-paced-input.pdf"), files.fixture);
      await writeFile(join(folder, locale + "-paced.txt"), files.text);
      await writeFile(join(folder, locale + "-paced.zip"), files.images);
      await writeFile(join(folder, "journey.json"), JSON.stringify(rows));
      assert.equal((await readJobEvidence(dir, job)).pass, true);
      const altered = structuredClone(rows);
      altered[0].evidence.text.sha256 = "0".repeat(64);
      assert.equal(validateJobEvidence(job, altered).pass, false);
      await writeFile(join(folder, locale + "-paced.zip"), Buffer.alloc(files.images.length));
      assert.equal((await readJobEvidence(dir, job)).reason, "invalid-paced-export-artifact");
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
