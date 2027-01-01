import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chmod, mkdir, mkdtemp, readFile, rm, symlink, unlink, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { assertBrowserSuiteDependenciesV1, browserSuiteIdentityV1, captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, process.argv.includes("--never") ? "unused" : String.fromCodePoint(0x1f5d1, 0xfe0f) + "generated");

test("suite captures the exact authored closure and loads the copied runner", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    const identity = await browserSuiteIdentityV1();
    const bytes = Buffer.from(JSON.stringify(identity.manifest, null, 2) + "\n");
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(identity.digest);
    expect(identity.manifest.files.map(row => row.path)).toContain("bim_oracle_paths.py");
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    expect(suite.digest).toBe(identity.digest);
    expect(suite.manifest).toEqual(identity.manifest);
    expect(await suite.verify()).toBe(true);
    const runner = await import(suite.root + "/bim-acceptance-runner.mjs");
    expect((await runner.expectedGapChecksV1("gaps-files")).some(row => row.check === "surface-role-round-trip")).toBe(true);
    const views = await runner.expectedGapChecksV1("gaps-views");
    expect(views.filter(row => /^(?:plan|section)-outline-keyboard(?:-de)?$/u.test(row.check)).map(row => row.check).sort()).toEqual(["plan-outline-keyboard", "plan-outline-keyboard-de", "section-outline-keyboard", "section-outline-keyboard-de"]);
    expect(await readFile(join(suite.root, "bim-acceptance-gaps.ts"))).toEqual(await readFile(join(ticket, "bim-acceptance-gaps.ts")));
    expect(await readFile(join(suite.root, "bim-section-outline-acceptance.ts"))).toEqual(await readFile(join(ticket, "bim-section-outline-acceptance.ts")));
    expect((await readFile(join(suite.root, "bim-acceptance-gaps.ts"), "utf8"))).toContain("const releasePointerGuard = await watchSectionPointerV1(driver.page)");
    await suite.close();
    await expect(suite.verify()).rejects.toThrow("closed");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("capsule detects modified and injected executable bytes", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    const path = join(suite.root, "bim-smoke-mode.mjs"), original = await readFile(path);
    await chmod(path, 0o644); await writeFile(path, "export const changed = true;"); await chmod(path, 0o444);
    await expect(suite.verify()).rejects.toThrow("changed");
    await chmod(path, 0o644); await writeFile(path, original); await chmod(path, 0o444);
    await chmod(suite.root, 0o755); await writeFile(join(suite.root, "injected.mjs"), ""); await chmod(suite.root, 0o555);
    await expect(suite.verify()).rejects.toThrow("Unexpected suite entry");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("capsule detects candidate link replacement", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    const capsule = resolve(suite.root, "../../../../../../.."), link = join(capsule, "node_modules");
    await chmod(capsule, 0o755); await unlink(link);
    await symlink(resolve("."), link, process.platform === "win32" ? "junction" : "dir");
    await chmod(capsule, 0o555);
    await expect(suite.verify()).rejects.toThrow("candidate link changed");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("closure rejects unknown local JavaScript and Python imports", () => {
  const item = (path: string, value: string) => [{ path, bytes: Buffer.from(value) }];
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-browser-smoke.ts", 'import "./unreviewed.mjs";'))).toThrow("Unreviewed");
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-world-format-oracle.py", "from bim_unreviewed import run"))).toThrow("Unreviewed Python");
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-world-format-oracle.py", "from bim_oracle_paths import bim_model_oracle_root"))).not.toThrow();
});

test("an aborted capture creates no executable capsule", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(captureBrowserSuiteV1({ folder: generated, sourceRoot: resolve("."), signal: controller.signal })).rejects.toThrow();
});

test("upgrade capsule refuses a missing or altered producer helper",async()=>{
 await mkdir(generated,{recursive:true});
 const folder=await mkdtemp(join(generated,"bt-"));let suite;
 try {
  suite=await captureBrowserSuiteV1({folder,sourceRoot:resolve(".")});
  expect(suite.manifest.files.map(row=>row.path)).toContain("site/upgrade-wall.mjs");
  const runner=await import(suite.root+"/site/upgrade-proof-run.mjs");
  expect(typeof runner.runUpgradeProofV1).toBe("function");
  const path=join(suite.root,"site","upgrade-wall.mjs"),parent=dirname(path),bytes=await readFile(path);
  await chmod(path,0o644);await writeFile(path,"export const forged = true;");await chmod(path,0o444);
  await expect(suite.verify()).rejects.toThrow("changed");
  await chmod(parent,0o755);await unlink(path);await chmod(parent,0o555);
  await expect(suite.verify()).rejects.toThrow();
  await chmod(parent,0o755);await writeFile(path,bytes);await chmod(path,0o444);await chmod(parent,0o555);
  expect(await suite.verify()).toBe(true);
 } finally {await suite?.close();await rm(folder,{recursive:true,force:true});}
});

test("capsule holds a distinct authenticated runtime throughout its lifetime",async()=>{
 await mkdir(generated,{recursive:true});const folder=await mkdtemp(join(generated,"br-")),runtimeRoot=join(folder,"runtime"),candidate=await import("node:fs/promises").then(x=>x.realpath(resolve(".")));let active=true,checks=0,suite:any;
 try {
  await mkdir(runtimeRoot);for(const name of ["🧰️framework","✏️s","🌎️hub","node_modules"])await symlink(await import("node:fs/promises").then(x=>x.realpath(join(candidate,name))),join(runtimeRoot,name),process.platform==="win32"?"junction":"dir");
  const runtime={sourceRoot:candidate,root:runtimeRoot,verify:async()=>{checks++;if(!active)throw Error("runtime revoked");}};
  suite=await captureBrowserSuiteV1({folder,sourceRoot:candidate,runtime});
  expect(suite.runtimeRoot).toBe(runtimeRoot);expect(checks).toBeGreaterThan(0);expect(await suite.verify()).toBe(true);
  active=false;await expect(suite.verify()).rejects.toThrow("runtime revoked");
  await expect(captureBrowserSuiteV1({folder,sourceRoot:candidate,runtime:{...runtime,sourceRoot:runtimeRoot}})).rejects.toThrow("runtime source");
 } finally {await suite?.close();await rm(folder,{recursive:true,force:true});}
});

test("schedule profile preserves reviewed placement and shared active-import check", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    const identity = await browserSuiteIdentityV1({ profile: "schedule-outline" });
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve("."), profile: "schedule-outline" });
    expect(suite.digest).toBe(identity.digest);
    const gaps = await readFile(join(suite.root, "bim-acceptance-gaps.ts"), "utf8");
    expect(gaps).toContain("sheet-first-schedule-place");
    expect(gaps).toContain('await activeImportWorkbenchV1(driver.page, taskId, context.waits * 5000)');
    expect(await readFile(join(suite.root, "bim-import-active-workbench.ts"))).toEqual(await readFile(join(ticket, "bim-import-active-workbench.ts")));
    const runner = await import(suite.root + "/bim-acceptance-runner.mjs");
    const checks = await runner.expectedGapChecksV1("gaps-views", undefined, "schedule-outline");
    expect(checks.filter(row => row.check.startsWith("sheet-first-schedule-place")).map(row => row.check)).toEqual(["sheet-first-schedule-place", "sheet-first-schedule-place-de"]);
    expect(await suite.verify()).toBe(true);
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});
