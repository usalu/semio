import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join, relative, resolve} from "node:path";
import ts from "typescript";
import rows from "./🔣️.json" with {type:"json"};
import {browserWasmToolingRequiredV1, prepareBrowserWasmToolingV1} from "./🟦️.ts";
import {selectRendererDeliveriesV1} from "../🧱️stages/🕸️renderer/🟦️.ts";

test("engine demand selects the declared browser WASM prerequisite", async () => {
  using db = new Database(":memory:");
  const oracle = db.query("select (?1 > 0) or exists (select 1 from json_each(?2)) as needed");
  for (const row of rows) {
    const needed = browserWasmToolingRequiredV1(row.missingSources, row.missingRenderer);
    expect(needed, row.name).toBe(row.required);
    expect(Number(needed), row.name).toBe((oracle.get(row.missingSources, JSON.stringify(row.missingRenderer)) as {needed:number}).needed);
    const calls: string[] = [];
    await prepareBrowserWasmToolingV1(needed, async () => { calls.push("binding"); }, async () => { calls.push("optimizer"); });
    expect(calls, row.name).toEqual(needed ? ["binding", "optimizer"] : []);
  }
});

test("preparation refusal stops the route", async () => {
  const refused = Error("cancelled");
  await expect(prepareBrowserWasmToolingV1(true, async () => { throw refused; }, async () => { throw Error("unexpected optimizer"); })).rejects.toBe(refused);
});



test("optimizer refusal propagates after binding preparation", async () => {
  const refused = Error("optimizer refused"), calls: string[] = [];
  await expect(prepareBrowserWasmToolingV1(true, async () => { calls.push("binding"); }, async () => { calls.push("optimizer"); throw refused; })).rejects.toBe(refused);
  expect(calls).toEqual(["binding", "optimizer"]);
});

test("the playground owner passes the exact original control to native preparation", async () => {
  const text = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const tree = ts.createSourceFile("playground.ts", text, ts.ScriptTarget.Latest, true);
  const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "preparePlaygroundBrowserWasmV1");
  if (!fn) throw Error("Actual playground tooling owner required");
  const code = ts.transpileModule(fn.getText(tree).replace(/\bimport\(/gu, "load(") + ";return preparePlaygroundBrowserWasmV1;", {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  for (const row of rows) {
    const original = {}, control = {}, calls: unknown[] = [];
    const load = async () => ({NativeDependenciesScript: class {
      constructor(root: string, repo: string, invocation: unknown) { expect([root, repo, invocation]).toEqual(["/workspace", "/workspace", original]); }
      async runWithControl(args: string[], received: unknown) { calls.push([args, received]); }
    }, withRepositoryToolingStoreV1: async (root: unknown, invocation: unknown, received: unknown, body: (store: unknown) => Promise<void>) => { expect([root, invocation, received]).toEqual(["/workspace", original, control]); await body("store"); }, prepareBinaryen: async (root: unknown, store: unknown) => { calls.push(["binaryen", root, store]); }});
    const run = new Function("playgroundCatalog", "refuseDevV1", "frameworkOsEngineBindingsV1", "relative", "resolve", "missingFilesV1", "join", "playgroundPhysicalKindV1", "repositoryCachePartitionRootDataV1", "frameworkOsEngineDeliveriesV1", "selectRendererDeliveriesV1", "rendererEngineMissingV1", "browserWasmToolingRequiredV1", "load", "scriptCompilerAdmissionControlV1", "prepareBrowserWasmToolingV1", code)(
      () => [{variant:"fixture",engines:Array(row.missingSources).fill("/workspace/engine")}], () => Error("catalog"), () => ({directory:"engine",files:["file"]}), relative, resolve, () => ["file"], join, () => "file", () => "/products", () => row.missingRenderer.map(id => ({id,root:id,files:[]})), selectRendererDeliveriesV1, () => true, browserWasmToolingRequiredV1, load, () => control, prepareBrowserWasmToolingV1);
    await run("/workspace", original, "fixture", "prototype", "play");
    expect(calls, row.name).toEqual(row.required ? [[["browser-wasm"], control], ["binaryen", "/workspace", "store"]] : []);
  }
});
