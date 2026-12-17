import { expect, test } from "bun:test";
import Ajv from "ajv";
import {resolve} from "node:path";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import { readSourceCutViteChannelV1 } from "../🟦️.ts";

test("Vite accepts only the parent's exact source cut", async () => {
  const valid = new Ajv().compile(schema); const channel = {name:"playground-cut-v1",endpoint:"http://127.0.0.1:12345/cut",secret:"b".repeat(64)};
  const cut=resolve("authority-fixture/cut"),live=resolve("authority-fixture/live"),execution=resolve("authority-fixture",fixture.root.slice(1));
  for (const row of fixture.cases) { const data={version:1,sourceRoot:cut,executionRoot:resolve("authority-fixture",row.root.slice(1)),workspaceRoot:live,sourceDigest:fixture.digest,engineFacet:"renderer"}; expect(valid(data)).toBe(true); const bytes=JSON.stringify(data); let calls=0; const transport:typeof fetch = async (url, init) => { calls++; expect(url).toBe(channel.endpoint); expect((init?.headers as Record<string,string>)["x-semio-cut-secret"]).toBe(channel.secret); return new Response(bytes,{status:row.status,headers:{"content-length":String(Buffer.byteLength(bytes))}}); }; const pending=readSourceCutViteChannelV1(channel,execution,transport); if(row.valid) expect(await pending).toEqual({version:1,sourceRoot:cut,sourceDigest:fixture.digest,workspaceRoot:live,engineFacet:"renderer"}); else await expect(pending).rejects.toThrow(); expect(calls).toBe(1); }
});

test("Vite refuses an unrooted or noncanonical retained source",async()=>{
 const channel={name:"playground-cut-v1",endpoint:"http://127.0.0.1:12345/cut",secret:"b".repeat(64)};
 const execution=resolve("authority-fixture/execution"),live=resolve("authority-fixture/live");for(const sourceRoot of ["relative/cut",resolve("authority-fixture/cut")+"/../other"]){const bytes=JSON.stringify({version:1,sourceRoot,executionRoot:execution,workspaceRoot:live,sourceDigest:fixture.digest,engineFacet:"renderer"});const transport:typeof fetch=async()=>new Response(bytes,{headers:{"content-length":String(Buffer.byteLength(bytes))}});await expect(readSourceCutViteChannelV1(channel,execution,transport)).rejects.toThrow();}
});

test("authenticated XLSX scope requires renderer facet and reaches Vite",async()=>{
 const channel={name:"playground-cut-v1",endpoint:"http://127.0.0.1:12345/cut",secret:"b".repeat(64)},execution=resolve("authority-fixture/execution"),sourceRoot=resolve("authority-fixture/cut"),workspaceRoot=resolve("authority-fixture/live");
 for(const engineFacet of ["renderer","default"]){const data={version:1,sourceRoot,executionRoot:execution,workspaceRoot,sourceDigest:fixture.digest,engineFacet,sourceCutComponent:"xlsx"},bytes=JSON.stringify(data),transport:typeof fetch=async()=>new Response(bytes,{headers:{"content-length":String(Buffer.byteLength(bytes))}}),pending=readSourceCutViteChannelV1(channel,execution,transport);if(engineFacet==="renderer")expect((await pending).sourceCutComponent).toBe("xlsx");else await expect(pending).rejects.toThrow();}
});
