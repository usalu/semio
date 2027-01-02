import { expect, test } from "bun:test";
import { chmod, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { captureScopedBrowserSuiteV1 } from "./bim-scoped-browser-suite.ts";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";
import { sectionPaginationProofV1, sectionScopeFilesV1 } from "./bim-section-pagination-proof.ts";

const generated = join(import.meta.dirname, "🗑️generated");
const sourceRoot = process.cwd();
const paths = ["section.mjs", "oracle.mjs"];

test("scoped execution captures its dependency bytes and exact runtime junctions", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "scope-test-"));
  try {
    await writeFile(join(folder, paths[0]!), 'import "./oracle.mjs";\n');
    await writeFile(join(folder, paths[1]!), 'import "./bim-editor-driver.ts";\n');
    const suite = await captureScopedBrowserSuiteV1({ folder, sourceRoot, supportRoot: folder, paths });
    try {
      expect(suite.manifest.files.map(row => row.path)).toContain("bim-acceptance-runner.mjs");
      expect(suite.manifest.files.slice(-2).map(row => row.path)).toEqual(paths);
      expect(await realpath(join(suite.root, "../../../../../../../node_modules"))).toBe(await realpath(join(sourceRoot, "node_modules")));
      await writeFile(join(folder, paths[1]!), 'throw Error("workspace changed");\n');
      expect(await readFile(join(suite.root, paths[1]!), "utf8")).toContain("bim-editor-driver");
      expect(await suite.verify()).toBe(true);
    } finally { await suite.close(); }
    await expect(suite.verify()).rejects.toThrow("closed");
    await expect(realpath(suite.root)).rejects.toThrow();
    await expect(captureScopedBrowserSuiteV1({ folder, sourceRoot, supportRoot: folder, paths: [paths[0]!] })).rejects.toThrow("Unreviewed suite dependency");
    await expect(captureScopedBrowserSuiteV1({ folder, sourceRoot, supportRoot: folder, paths: ["../section.mjs"] })).rejects.toThrow("Invalid scoped suite path");
  } finally { await rm(folder, { recursive: true, force: true }); }
}, 30_000);

test("the real Section runner and inputs resolve only from the scoped suite", async () => {
  const suite = await captureScopedBrowserSuiteV1({ folder: generated, sourceRoot, supportRoot: import.meta.dirname, paths: sectionScopeFilesV1 });
  try {
    expect(suite.manifest.files.slice(-sectionScopeFilesV1.length).map(row => row.path)).toEqual([...sectionScopeFilesV1]);
    const runner = await import(pathToFileURL(join(suite.root, "bim-acceptance-runner.mjs")).href);
    const mounted = await import(pathToFileURL(join(suite.root, "bim-section-pagination-mounted.ts")).href);
    expect(typeof runner.runAcceptanceSessionV1).toBe("function");
    expect(typeof mounted.sectionPaginationMountedAcceptanceV1).toBe("function");
    expect(await suite.verify()).toBe(true);
  } finally { await suite.close(); }
}, 30_000);

test("Section refuses a missing final-source receipt before launch", async () => {
  await expect(sectionPaginationProofV1("1".repeat(64), "2".repeat(64), new AbortController().signal))
    .rejects.toThrow("requires an existing sealed candidate");
});

test("a scoped run refuses altered captured bytes and preaborted capture", async () => {
  const controller = new AbortController();
  const options = { folder: generated, sourceRoot, supportRoot: import.meta.dirname, paths: sectionScopeFilesV1 };
  const suite = await captureScopedBrowserSuiteV1(options);
  try {
    const script = join(suite.root, sectionScopeFilesV1[0]);
    const original = await readFile(script, "utf8");
    await chmod(script, 0o600);
    await writeFile(script, (original[0] === "!" ? "?" : "!") + original.slice(1));
    await chmod(script, 0o444);
    await expect(suite.verify()).rejects.toThrow("Scoped suite bytes differ");
  } finally { await suite.close(); }
  controller.abort(new Error("capture cancelled before allocation"));
  await expect(captureScopedBrowserSuiteV1({ ...options, signal: controller.signal })).rejects.toThrow("capture cancelled before allocation");
}, 30_000);

test("a scoped candidate proof refuses a scenario script missing from its captured input list", async () => {
  await expect(runBimScopedCandidateProofV1("1".repeat(64), "2".repeat(64), new AbortController().signal,
    { name: "section-pagination", files: [], checkResults: value => value })).rejects.toThrow("entry script must be captured");
});
