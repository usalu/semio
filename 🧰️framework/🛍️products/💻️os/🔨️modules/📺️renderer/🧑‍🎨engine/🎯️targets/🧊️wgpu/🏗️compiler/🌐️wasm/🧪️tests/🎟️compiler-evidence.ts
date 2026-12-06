import { expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { rendererWasmPublicationV1, retainRendererCompilerObservationV1 } from "../📦️publication/🟦️.ts";

test("renderer cuts have distinct exact publication directories",()=>{
 const root=resolve("products"),base={version:1,owner:"renderer",mode:"prototype"},digest="a".repeat(64),live=rendererWasmPublicationV1(root,base),cut=rendererWasmPublicationV1(root,{...base,sourceDigest:digest});
 expect(cut.directory).not.toBe(live.directory);expect(cut.directory).toContain(digest);expect(rendererWasmPublicationV1(root,{...base,sourceDigest:"b".repeat(64)}).directory).not.toBe(cut.directory);
 for(const sourceDigest of ["a".repeat(63),"A".repeat(64),"../outside"])expect(()=>rendererWasmPublicationV1(root,{...base,sourceDigest})).toThrow();
});

test("renderer retains the exact observed compiler proof beyond lane retirement", async () => {
 const fixture = await Bun.file(new URL("./🔣️compiler-evidence.json", import.meta.url)).json();
 const base = resolve(process.env.WGPU_TEST_TEMP_ROOT ?? tmpdir()); mkdirSync(base, {recursive:true});
 const root = mkdtempSync(join(base,"wgpu-proof-"));
 try {
  const source=join(root,"lane.json"), retained=join(root,"compiler.json"); writeFileSync(source,fixture.observation);
  expect(retainRendererCompilerObservationV1(retained,readFileSync(source,"utf8"),fixture.sha256)).toEqual({path:retained,sha256:fixture.sha256});
  rmSync(source); expect(readFileSync(retained,"utf8")).toBe(fixture.observation);
  expect(()=>retainRendererCompilerObservationV1(retained,fixture.observation,fixture.sha256)).toThrow();
  expect(()=>retainRendererCompilerObservationV1(join(root,"wrong.json"),fixture.observation,"0".repeat(64))).toThrow();
 } finally { rmSync(root,{recursive:true,force:true}); }
});
