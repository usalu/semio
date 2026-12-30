import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { readJobEvidence, validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";
import vectors from "./accessibility-field-journey-vectors.json" with { type: "json" };

const args = ["--site", "candidate", "--run", "candidate", "--gates", "accessibility-fields"];
const job = { name: "accessibility-fields-en", script: "sweep-accessibility-fields.ts", args: ["en"], env: {} };
const source = Buffer.from("%PDF source fixture");
const saved = Buffer.from("%PDF edited fixture");
const proof = (bytes, fields) => ({ readers: ["pypdf", "MuPDF"], fields, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") });
function journey() {
  return [
    { step: "en: accessibility title, language and alternative text save and reopen", pass: true,
      evidence: { source: proof(source, vectors.source), saved: proof(saved, vectors.en), window: "pdf.accessibility-1", reopened: true } },
    { step: "en accessibility fields: no console errors beyond known noise", pass: true, evidence: { faults: [], intended: [] } },
  ];
}
test("accessibility field editing is a sealed bilingual opt-in", () => {
  assert.throws(() => plan(args), /site-seal/);
  const sealed = plan([...args, "--site-seal", "release.json"]);
  assert.deepEqual(sealed.jobs.map(row => [row.name, row.script, row.args]), [
    ["accessibility-fields-en", "sweep-accessibility-fields.ts", ["en"]],
    ["accessibility-fields-de", "sweep-accessibility-fields.ts", ["de"]],
  ]);
});

test("evidence requires exact fields, two independent readers, reopen and console", () => {
  assert.equal(validateJobEvidence(job, journey()).pass, true);
  const invalid = [
    value => { value[0].evidence.saved.fields = vectors.source; },
    value => { value[0].evidence.saved.readers = ["pypdf"]; },
    value => { value[0].evidence.reopened = false; },
    value => { value[1].pass = false; },
    value => { value[0].evidence.saved.sha256 = value[0].evidence.source.sha256; },
  ];
  for (const change of invalid) {
    const value = journey();
    change(value);
    assert.equal(validateJobEvidence(job, value).pass, false);
  }
});

test("artifact evidence binds both exact source and saved PDFs", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  const folder = await mkdtemp(join(parent, "accessibility-field-evidence-"));
  const directory = join(folder, job.name);
  try {
    await mkdir(directory);
    await writeFile(join(directory, "journey.json"), JSON.stringify(journey()));
    await writeFile(join(directory, "en-accessible-source.pdf"), source);
    await writeFile(join(directory, "en-accessible-saved.pdf"), saved);
    assert.equal((await readJobEvidence(folder, job)).pass, true);
    await writeFile(join(directory, "en-accessible-source.pdf"), Buffer.alloc(source.length));
    assert.equal((await readJobEvidence(folder, job)).pass, false);
    await writeFile(join(directory, "en-accessible-source.pdf"), source);
    await rm(join(directory, "en-accessible-saved.pdf"));
    assert.equal((await readJobEvidence(folder, job)).pass, false);
  } finally { await rm(folder, {recursive: true, force: true}); }
});
