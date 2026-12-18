import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {cargoFingerprintV1} from "../../../🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import {cargoFingerprintInWorkerV1} from "../../../🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts";
import fixture from "../../../🏗️build/🧭️invocation/🗓️schedule/🦀️source/🧫️fixtures/🔣️.json" with {type:"json"};

test("MCP fingerprinting leaves the stdio loop responsive and preserves the Cargo identity", async () => {
 const root=mkdtempSync(join(tmpdir(),"mcp-identity-"));
 try {
  for(const [name,value] of Object.entries(fixture.files)){
   const path=join(root,name);
   mkdirSync(dirname(path),{recursive:true});
   writeFileSync(path,value);
  }
  writeFileSync(join(root,"Cargo.toml"),'[workspace]\nmembers = ["crates/a","crates/b"]\n');
  const args=["cargo","--","build","-p","a"];
  const expected=await cargoFingerprintV1(root,root,args,{});
  expect(expected).toMatch(/^[a-f0-9]{64}$/u);
  const controller=new AbortController();
  const work=cargoFingerprintInWorkerV1(root,root,args,{},controller.signal);
  controller.abort(new Error("cancelled"));
  await expect(work).rejects.toThrow("cancelled");
  let tick=false;
  setTimeout(()=>{tick=true;},0);
  expect(await cargoFingerprintInWorkerV1(root,root,args,{})).toBe(expected);
  expect(tick).toBe(true);
 } finally { rmSync(root,{recursive:true,force:true}); }
});
