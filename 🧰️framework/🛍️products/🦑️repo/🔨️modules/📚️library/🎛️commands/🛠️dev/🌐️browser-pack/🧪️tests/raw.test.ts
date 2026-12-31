import { test, expect } from "bun:test";
import { mkdtemp, mkdir, writeFile, readFile, lstat, rm, symlink } from "node:fs/promises";
import { join } from "node:path";
import vectors from "./raw-vectors.json" with { type: "json" };
import Ajv from "ajv";
import schema from "../🧬️raw/🔣️.json" with { type: "json" };
import { exportRawViteArtifactV1 } from "../📤️raw/🟦️.ts";

const ticket = process.env.SEMIO_TICKET_DIR ?? join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated");
test("raw export is declared, hashed, and cleaned on failure", async () => {
 await mkdir(ticket, { recursive: true }); const root=await mkdtemp(join(ticket,"raw-"));
 try {
  const source=join(root,"source"), output=join(root,"output"); await mkdir(join(source,"assets"),{recursive:true});
  await writeFile(join(source,"index.html"),"hello"); await writeFile(join(source,"assets","a.js"),"world"); await writeFile(join(source,"extra"),"omit");
  const signal=new AbortController().signal; let checks=0;
  const withReader=async (run:any) => {const result=await run({path:source,owner:"os-dev:bim:react",files:["index.html","assets/a.js"],control:{signal},recheck:async()=>{checks++}}); checks++; return result;};
  const receipt=await exportRawViteArtifactV1(root,source,output,"bim",withReader,signal);
  expect(new Ajv({strict:true}).validate(schema,receipt)).toBe(true);
  expect(receipt.files).toEqual(vectors.map(({path,size,sha256})=>({path,size,sha256})).sort((a,b)=>Buffer.from(a.path).compare(Buffer.from(b.path))));
  expect(JSON.parse(await readFile(output+".json","utf8"))).toEqual(receipt); expect(await readFile(join(output,"index.html"),"utf8")).toBe("hello");
  expect(await lstat(join(output,"extra")).catch(()=>null)).toBeNull(); expect(checks).toBeGreaterThan(1);
  const cadOutput = join(root, "cad-output");
  const cadReader: Parameters<typeof exportRawViteArtifactV1>[4] = async run =>
    await run({ path: source, owner: "os-dev:local-site:cad:react", files: ["index.html"], control: { signal }, recheck: async () => {} });
  const cad = await exportRawViteArtifactV1(root, source, cadOutput, "cad", cadReader, signal);
  expect(new Ajv({ strict: true }).validate(schema, cad)).toBe(true);
  await expect(exportRawViteArtifactV1(root, source, join(root, "wrong-owner"), "bim", cadReader, signal)).rejects.toThrow("Original bim Vite reader required");

  await expect(exportRawViteArtifactV1(root,source,output,"bim",withReader,signal)).rejects.toThrow();
  const failed=join(root,"failed"); await expect(exportRawViteArtifactV1(root,source,failed,"bim",async run=>{await run({path:source,owner:"os-dev:bim:react",files:["index.html"],control:{signal},recheck:async()=>{}});throw Error("final recheck")},signal)).rejects.toThrow("final recheck");
  expect(await lstat(failed).catch(()=>null)).toBeNull(); expect(await lstat(failed+".json").catch(()=>null)).toBeNull();
  const occupied=join(root,"occupied"); await writeFile(occupied+".json","keep"); await expect(exportRawViteArtifactV1(root,source,occupied,"bim",withReader,signal)).rejects.toThrow(); expect(await readFile(occupied+".json","utf8")).toBe("keep"); expect(await lstat(occupied).catch(()=>null)).toBeNull();
  const aborted=join(root,"aborted"), controller=new AbortController(); controller.abort(); await expect(exportRawViteArtifactV1(root,source,aborted,"bim",withReader,controller.signal)).rejects.toThrow(); expect(await lstat(aborted).catch(()=>null)).toBeNull();
  await symlink(join(source,"index.html"),join(source,"symlink")); await expect(exportRawViteArtifactV1(root,source,join(root,"bad-link"),"bim",async run=>run({path:source,owner:"os-dev:bim:react",files:["symlink"],control:{signal},recheck:async()=>{}}),signal)).rejects.toThrow(); expect(await lstat(join(root,"bad-link")).catch(()=>null)).toBeNull();
  await symlink(source,join(root,"link")); await expect(exportRawViteArtifactV1(root,source,join(root,"link","bad"),"bim",withReader,signal)).rejects.toThrow();
  await expect(exportRawViteArtifactV1(root,source,join(root,"unsafe"),"bim",async run=>run({path:source,owner:"os-dev:bim:react",files:["../escape"],control:{signal},recheck:async()=>{}}),signal)).rejects.toThrow();
 } finally { await rm(root,{recursive:true,force:true}); }
});
