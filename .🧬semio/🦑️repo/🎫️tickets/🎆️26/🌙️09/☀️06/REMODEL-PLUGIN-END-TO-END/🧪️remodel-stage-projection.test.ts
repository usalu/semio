import {expect, mock, test} from "bun:test";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import cases from "./🧫️remodel-stage-projection.json";

const os = resolve("🧰️framework/🛍️products/💻️os/🔨️modules");
const stage = os + "/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts";
const held = { origin: "held session" };
const product = { signal: new AbortController().signal };
const sha = "abcd".repeat(16);
let rows: {variant:string;devContribution?:string}[];
const products = mock(async (_workspace, _store, _invocation, _control, body) =>
  body({root:"/receipt-bound-products",storage:{},control:product},product));
const candidate = mock(async (_options, body) =>
  body({path:"/candidate",receiptSha256:sha,files:[],recheck:async()=>{}},product));

mock.module(os + "/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts",()=>({
  withLocalSiteSessionV1:async (_workspace,_invocation,_variant,body)=>body({}, {playgrounds:rows}, held),
}));
mock.module(os + "/🧑‍💻dev/🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts",()=>({withLocalBundleSiteCandidateV1:candidate}));
mock.module(os + "/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts",()=>({readSitePromotionCandidateV1:async()=>{}}));
mock.module("@semio-tech/repo-lib/storage",()=>({withRepositoryCacheStoreV1:products}));
mock.module("@semio-tech/repo-lib/dev",()=>({viteStorageLayoutV1:()=>({output:"/output"})}));
mock.module("@semio-tech/repo-lib/artifacts",()=>({
  withArtifactScratchV1:async (_options,body)=>body({}),
  withRepositoryArtifactDestinationV1:async (_options,body)=>body({}),
  stageRepositoryArtifacts:async()=>{},
}));

const {stageLocalSiteCandidateV1}=await import(stage);

test("staging selects the contribution inside the verified session without reading an ambient catalog",async()=>{
  const db=new Database(":memory:");
  try {
    const oracle=db.query("select json_extract(value,'$.devContribution') as source from json_each(?1) where json_extract(value,'$.variant')=?2");
    for (const entry of cases) {
      rows=entry.rows;
      expect((oracle.get(JSON.stringify(rows),entry.variant) as {source:string|null}|null)?.source??null).toBe(entry.contribution);
      products.mockClear();
      candidate.mockClear();
      const attempt=stageLocalSiteCandidateV1("/workspace",entry.variant,{});
      if(entry.contribution===null){
        await expect(attempt).rejects.toThrow("no development contribution");
        expect(products).not.toHaveBeenCalled();
        expect(candidate).not.toHaveBeenCalled();
      }else{
        expect(await attempt).toEqual({version:1,owner:"os-dev:local-site-candidate:remodel:react",variant:"remodel",path:`/output/${sha}/candidate`,receiptSha256:sha});
        expect(products.mock.calls[0]?.[3]).toBe(held);
        expect(candidate.mock.calls[0]?.[0].contribution).toBe(entry.contribution);
      }
    }
  }finally{db.close();}
});
