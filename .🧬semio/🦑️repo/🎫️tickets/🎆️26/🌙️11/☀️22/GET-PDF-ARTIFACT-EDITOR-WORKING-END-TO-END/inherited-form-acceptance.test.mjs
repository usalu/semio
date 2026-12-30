import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import { readJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";

const args = ["--site", "candidate", "--run", "inherited", "--gates", "inherited-form"];
const bytes = Object.fromEntries(["fixture", "saved", "resaved"].map(key => [key, Buffer.from(key)]));
function proof(key, value) {
  return {
    sha256: createHash("sha256").update(bytes[key]).digest("hex"), bytes: bytes[key].length, pages: 1,
    readers: ["pypdf", "pymupdf"], widgets: [
      { slot: 0, name: "parent.locked", flags: 1, value: "Locked original" },
      { slot: 1, name: "parent.editable", flags: 0, value },
    ],
  };
}

test("sealed inherited-form acceptance binds both saved documents and their original fixture", async () => {
  assert.throws(() => plan(args), /require --site-seal/u);
  const selected = plan([...args, "--site-seal", "seal.json"]);
  assert.deepEqual(selected.jobs.map(job => job.name), ["inherited-form-en", "inherited-form-de"]);
  const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "inherited-acceptance-"));
  try {
    for (const job of selected.jobs) {
      const [locale] = job.args;
      const label = locale === "en" ? "Field value (read only)" : "Feldwert (schreibgeschützt)";
      const locked = { identity: "p0:a0", label, value: "Locked original", editable: false };
      const rows = [{
        step: locale + ": inherited form flags save and reopen", pass: true,
        evidence: {
          phase: "complete", error: "", reopened: true, readOnly: locked, readOnlyAfter: locked,
          editable: { identity: "p0:a1", initial: "Editable original", editable: true },
          editableAfter: { identity: "p0:a1", value: "Edited sibling", editable: true },
          fixture: proof("fixture", "Editable original"), saved: proof("saved", "Edited sibling"),
          resaved: proof("resaved", "Edited sibling"),
        },
      }, {
        step: locale + " inherited form: no console errors beyond known noise", pass: true, evidence: { faults: [], intended: [] },
      }];
      const prefix = "inherited-form-" + locale;
      const folder = join(dir, job.name);
      await mkdir(folder);
      await writeFile(join(folder, prefix + "-input.pdf"), bytes.fixture);
      await writeFile(join(folder, prefix + ".pdf"), bytes.saved);
      await writeFile(join(folder, prefix + "-reopened.pdf"), bytes.resaved);
      await writeFile(join(folder, "journey.json"), JSON.stringify(rows));
      assert.equal((await readJobEvidence(dir, job)).pass, true);
      await writeFile(join(folder, prefix + "-reopened.pdf"), Buffer.alloc(bytes.resaved.length));
      assert.equal((await readJobEvidence(dir, job)).reason, "invalid-inherited-form-artifact");
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
