import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { expect, test } from "bun:test";
import fixture from "./graph-custody.json";
import { graphReceiptCompleteV1, graphPackageValidV1, waitForGraphReceiptV1 } from "./graph-custody.ts";

test("only the exact successful Graph producer receipt is admitted", () => {
 for (const row of fixture.rows) {
  const receipt = {id: row.run, command: row.command, state: row.state, ...(row.exitCode === undefined ? {} : {exitCode: row.exitCode})};
  expect(graphReceiptCompleteV1(fixture.rows[0]!.run, receipt)).toBe(row.valid);
 }
 expect(graphReceiptCompleteV1("bad-id", {id:"bad-id", command:fixture.rows[0]!.command, state:"finished", exitCode:0})).toBe(false);
});

test("package admission requires the declared owner, files and real wasm header", () => {
 const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml:wasm-package";
 const manifest = {version:1,owner,files:["package.json","framework_os_node_graph.js","framework_os_node_graph_bg.wasm"]};
 const core = Uint8Array.from([0,97,115,109,1,0,0,0]);
 expect(WebAssembly.validate(core)).toBe(true);
 expect(graphPackageValidV1(manifest, core)).toBe(true);
 expect(graphPackageValidV1({...manifest,owner:"other"}, core)).toBe(false);
 expect(graphPackageValidV1({...manifest,files:[]}, core)).toBe(false);
 expect(graphPackageValidV1(manifest, Uint8Array.from([0,97,115,109,2,0,0,0]))).toBe(false);
});

test("same owner gate rejects unrelated successful receipts before accepting a complete package", async () => {
 const base = join(import.meta.dir, "🗑️generated"); await mkdir(base, {recursive:true});
 const root = await mkdtemp(join(base,"graph-proof-"));
 try {
  const row = fixture.rows[0]!, id = row.run, run = join(root,".cache/f/runs",id), pkg = join(root,".cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196");
  await mkdir(run,{recursive:true}); await mkdir(pkg,{recursive:true});
  const save = (command:string) => writeFile(join(run,"run.json"),JSON.stringify({id,command,state:"finished",exitCode:0}));
  const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml:wasm-package";
  await writeFile(join(pkg,".semio-artifact.json"),JSON.stringify({version:1,owner,files:["package.json","framework_os_node_graph.js","framework_os_node_graph_bg.wasm"]}));
  await writeFile(join(pkg,"framework_os_node_graph_bg.wasm"),Uint8Array.from([0,97,115,109,1,0,0,0]));
  await save(fixture.rows[4]!.command);
  await expect(waitForGraphReceiptV1(root,id,new AbortController().signal)).rejects.toThrow("Exact NodeGraph build owner required");
  await save(row.command);
  await expect(waitForGraphReceiptV1(root,id,new AbortController().signal)).resolves.toBeUndefined();
  await writeFile(join(pkg,"framework_os_node_graph_bg.wasm"),"bad");
  await expect(waitForGraphReceiptV1(root,id,new AbortController().signal)).rejects.toThrow("incomplete or invalid");
 } finally { await rm(root,{recursive:true,force:true}); }
});

test("direct and recorded Graph routes share the same gate before full build", async () => {
 const coordinator = await readFile(join(import.meta.dir, "current-forms-release.ts"), "utf8");
 const recorder = await readFile(join(import.meta.dir, "record-node-graph.ts"), "utf8");
 const selection = coordinator.indexOf("const graphOwner = graphFile ? await waitForGraphOwner(graphFile) : graph!");
 const verify = coordinator.indexOf("await waitForGraphReceiptV1(workspace, graphOwner, cancel.signal)");
 const build = coordinator.indexOf("await step(\"Forms static React build\"");
 expect(selection).toBeGreaterThan(-1); expect(verify).toBeGreaterThan(selection); expect(build).toBeGreaterThan(verify);
 expect(recorder).toContain("await waitForGraphReceiptV1(process.cwd(), id, signal)");
});
