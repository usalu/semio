import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import { readSourceCutViteChannelV1 } from "../🟦️.ts";

test("Vite accepts only the parent's exact source cut", async () => {
  const valid = new Ajv().compile(schema); const channel = {name:"playground-cut-v1",endpoint:"http://127.0.0.1:12345/cut",secret:"b".repeat(64)};
  for (const row of fixture.cases) { const data={version:1,sourceRoot:"/cut",executionRoot:row.root,workspaceRoot:"/live",sourceDigest:fixture.digest,engineFacet:"renderer"}; expect(valid(data)).toBe(true); const bytes=JSON.stringify(data); let calls=0; const transport:typeof fetch = async (url, init) => { calls++; expect(url).toBe(channel.endpoint); expect((init?.headers as Record<string,string>)["x-semio-cut-secret"]).toBe(channel.secret); return new Response(bytes,{status:row.status,headers:{"content-length":String(Buffer.byteLength(bytes))}}); }; const pending=readSourceCutViteChannelV1(channel,fixture.root,transport); if(row.valid) expect(await pending).toEqual({version:1,sourceDigest:fixture.digest,workspaceRoot:"/live",engineFacet:"renderer"}); else await expect(pending).rejects.toThrow(); expect(calls).toBe(1); }
});
