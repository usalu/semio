import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import cases from "./upgrade-path-budget.cases.json";
import { createBimUpgradeProofLocationV1, runBimCandidateEvidenceV1 } from "./bim-candidate-evidence.ts";
import { createUpgradeRunV1 } from "./site/upgrade-proof-run.mjs";

test("isolated upgrade profiles leave room for browser descendants", () => {
  const producer = readFileSync(join(import.meta.dirname, "bim-candidate-evidence.ts"), "utf8");
  const runner = readFileSync(join(import.meta.dirname, "site/upgrade.mjs"), "utf8");
  expect(producer).toContain("candidate,work,proof");
  expect(runner).toContain("join(work, `p-${language}`)");
  const generated = join(import.meta.dirname, "🗑️generated");
  const a = createUpgradeRunV1(generated), b = createUpgradeRunV1(generated);
  try {
    expect(a.root).not.toBe(b.root);
    expect(existsSync(a.root)).toBe(true);
    expect(a.committed).not.toBe(a.current);
    using db = new Database(":memory:");
    const within = db.query("select ?1 <= ?2 as valid");
    for (const root of [a.committed, a.current, b.committed, b.current]) {
      for (const language of ["en", "de"]) {
        for (const descendant of cases.descendants) {
          const path = join(root, "p-" + language, descendant).normalize("NFD");
          expect(within.get(path.length, cases.maxUnits)).toEqual({ valid: 1 });
        }
      }
    }
  } finally {
    rmSync(a.root, { recursive: true, force: true });
    rmSync(b.root, { recursive: true, force: true });
  }
});

test("the upgrade producer receives a path accepted by the evidence checkpoint", async () => {
  const root = join(import.meta.dirname, "🗑️generated");
  const { work, proof } = await createBimUpgradeProofLocationV1(root);
  try {
    expect(work).toBe(root);
    const paths = {
      browser: join(work, "test", "pages-browser-proof.json"),
      speed: join(work, "test", "pages-speed-proof.json"),
      upgrade: proof,
    };
    const source = Buffer.from("{}");
    const pin = "f".repeat(64);
    const result = await runBimCandidateEvidenceV1({ root, buildPin: pin, candidatePin: pin, suitePin: pin, baselinePin: pin, signal: new AbortController().signal }, {
      async read(path) { return Object.values(paths).includes(path) ? source : undefined; },
      async publish() {},
      async produce(phase) { return paths[phase]; },
      async verify(phase) { return phase === "browser" ? true : undefined; },
    });
    expect(result.upgrade.path).toBe(proof);
  } finally {
    rmSync(dirname(proof), { recursive: true, force: true });
  }
});
