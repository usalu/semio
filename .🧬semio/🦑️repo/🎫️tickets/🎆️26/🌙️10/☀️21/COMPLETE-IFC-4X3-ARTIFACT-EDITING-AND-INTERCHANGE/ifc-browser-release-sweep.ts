import { existsSync } from "node:fs";
import { mkdir, readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import manifest from "./ifc-browser-suite.json";
import { createHash } from "node:crypto";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const candidate = process.argv[2] ? resolve(process.argv[2]) : undefined;
if (!candidate || !existsSync(resolve(candidate, "index.html")) || !existsSync(resolve(candidate, "edition-worker.js"))) {
  throw new Error("Provide an emitted IFC Pages proof directory");
}
const tests = manifest.files.map(name => resolve(import.meta.dirname, name));
if (new Set(tests).size !== tests.length || tests.some(file => dirname(file) !== import.meta.dirname || !file.endsWith(".test.ts") || !existsSync(file))) {
  throw new Error("The IFC release regression inventory contains bad test paths");
}
const [slice, expected] = process.argv.slice(3);
let selected = tests;
const fingerprint = async () => {
  const hash = createHash("sha256").update(JSON.stringify(manifest));
  for (const test of tests) hash.update(createHash("sha256").update(await readFile(test)).digest());
  return hash.digest("hex");
};
let caseManifest: string | undefined;
if (slice !== undefined) {
  const match = /^(0|[1-9][0-9]*)\/([1-9][0-9]*)$/u.exec(slice);
  if (!match || !/^[a-f0-9]{64}$/u.test(expected ?? "")) throw new Error("Provide a zero-based slice index/total and the pinned inventory");
  const index = Number(match[1]), total = Number(match[2]);
  if (index >= total || total > tests.length) throw new Error("Invalid IFC release regression slice");
  if ((await inspectStandaloneIfcPages(candidate)).sha256 !== expected) throw new Error("Candidate inventory changed");
  const start = Math.floor(index * tests.length / total), end = Math.floor((index + 1) * tests.length / total);
  selected = tests.slice(start, end);
  caseManifest = await fingerprint();
}
const captureDirectory = process.env.IFC_CAPTURE_DIR;
if (captureDirectory) await mkdir(resolve(captureDirectory), { recursive: true });
const run = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "test", ...selected], {
  env: { ...process.env, IFC_POC_TEST_DIR: candidate },
  stdin: "inherit", stdout: "inherit", stderr: "inherit",
});
const exit = await run.exited;
if (exit === 0 && slice !== undefined) {
  if ((await inspectStandaloneIfcPages(candidate)).sha256 !== expected) throw new Error("Candidate inventory changed during the slice");
  if (await fingerprint() !== caseManifest) throw new Error("Regression case sources changed during the slice");
  console.log(JSON.stringify({ slice, candidate, manifestSha256: expected, caseManifest, cases: selected.map(file => file.slice(import.meta.dirname.length + 1)) }));
}
process.exit(exit);
