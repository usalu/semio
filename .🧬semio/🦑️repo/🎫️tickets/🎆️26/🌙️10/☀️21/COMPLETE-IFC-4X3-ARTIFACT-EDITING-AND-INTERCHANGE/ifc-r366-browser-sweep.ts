/** 🧪 Qualifies R366 against the frozen baseline and the new face-panel contract. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename, dirname, relative, resolve, sep } from "node:path";
import ts from "typescript";
import { browserSuiteFiles, browserSuiteFingerprint } from "./ifc-browser-suite-evidence.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const root = import.meta.dirname;
const baseline = "7cccaa6e0c9917ede9030a30daefbf7c857a516142d0a7a76b0d298cc3ee4e0f";
const replaced = resolve(root, "ifc-cap-panel-browser.test.ts");
const added = ["ifc-authored-cap-mobile-browser.test.ts", "ifc-authored-cap-generic-browser.test.ts"]
  .map(file => resolve(root, file));
assert.equal(browserSuiteFiles.filter(file => file === replaced).length, 1);
export const r366BrowserFiles = browserSuiteFiles.flatMap(file => file === replaced ? added : [file]);
assert.equal(r366BrowserFiles.length, 404);
assert.equal(new Set(r366BrowserFiles).size, r366BrowserFiles.length);

/** 🧾 Binds the baseline test sources, replacement cases, and their helper closure. */
export async function r366BrowserFingerprint(): Promise<string> {
  assert.equal(await browserSuiteFingerprint(), baseline);
  const hash = createHash("sha256").update(baseline).update(JSON.stringify(r366BrowserFiles.map(basenameSafe)));
  const seen = new Set<string>();
  const pending = [...added, import.meta.path];
  for (const file of pending) {
    if (seen.has(file)) continue;
    assert.ok(file.startsWith(root + sep), file);
    seen.add(file);
    const data = await readFile(file);
    hash.update(JSON.stringify(relative(root, file).split(sep).join("/")));
    hash.update(createHash("sha256").update(data).digest());
    if (!file.endsWith(".ts")) continue;
    for (const dependency of ts.preProcessFile(data.toString("utf8"), true, true).importedFiles) {
      if (dependency.fileName.startsWith("./")) pending.push(resolve(dirname(file), dependency.fileName));
    }
  }
  return hash.digest("hex");
}

const basenameSafe = (file: string) => basename(file);

if (import.meta.main) {
  const [directory, expected] = Bun.argv.slice(2);
  if (directory === "--fingerprint") {
    console.log(JSON.stringify({ cases: r366BrowserFiles.length, caseManifest: await r366BrowserFingerprint() }));
  } else {
    assert.ok(directory);
    assert.match(expected ?? "", /^[0-9a-f]{64}$/u);
    const candidate = resolve(directory), count = 14;
    const caseManifest = await r366BrowserFingerprint();
    assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
    const outcomes: number[] = [];
    for (let index = 0; index < count; index++) {
      const start = Math.floor(index * r366BrowserFiles.length / count);
      const end = Math.floor((index + 1) * r366BrowserFiles.length / count);
      const files = r366BrowserFiles.slice(start, end);
      assert.equal(await r366BrowserFingerprint(), caseManifest);
      const run = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "test", ...files], {
        env: { ...process.env, IFC_POC_TEST_DIR: candidate, IFC_POC_TEST_MANIFEST: expected! },
        stdin: "inherit", stdout: "inherit", stderr: "inherit",
      });
      const exit = await run.exited;
      outcomes.push(exit);
      assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
      assert.equal(await r366BrowserFingerprint(), caseManifest);
      console.log(JSON.stringify({ slice: index + "/" + count, candidate, manifestSha256: expected,
        caseManifest, cases: files.map(basenameSafe), exit }));
      if (exit === 130 || exit === 137 || exit === 143) process.exit(exit);
    }
    console.log(JSON.stringify({ candidate, manifestSha256: expected, caseManifest, outcomes }));
    process.exitCode = outcomes.some(exit => exit !== 0) ? 1 : 0;
  }
}
