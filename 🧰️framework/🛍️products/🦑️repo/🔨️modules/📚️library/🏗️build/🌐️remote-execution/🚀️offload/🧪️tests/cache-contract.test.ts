import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {openOffloadSessionV1} from "../🟦️.ts";

test("an incomplete cache contract is a no-endpoint decline that names what is missing, never a no-credential one",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-contract-"));
 try{
  const base={SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root};
  const none=await openOffloadSessionV1({root,workspace:root,environment:base});
  expect(none).toMatchObject({decline:"no-endpoint"});
  expect((none as {detail:string}).detail).toBe("cache contract incomplete: endpoint -, instance -");
 }finally{rmSync(root,{recursive:true,force:true});}
});
