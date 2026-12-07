/** 🖥️ Exercises the supplied standalone dashboard on a genuine Windows pseudo console. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtempSync,readFileSync,rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter,dirname,join,resolve } from "node:path";
import { spawnSync } from "node:child_process";

const root=resolve(import.meta.dir), products=join(root,"win-pty");
const hashes=JSON.parse(readFileSync(join(products,"hashes.json"),"utf8"));
const artifacts=mkdtempSync(join(tmpdir(),"semio-pty-"));
test("Windows ConPTY keyboard preview and public MCP receipt",()=>{
 expect(process.platform).toBe("win32");
 expect(process.arch).toBe("x64");
 try{
  for(const [name,sha] of Object.entries(hashes)){
   const digest=createHash("sha256").update(readFileSync(join(products,name))).digest("hex");
   expect(digest).toBe(sha);
  }
  const manifest=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/📦️packages/🦀️rust");
  const env={...process.env,CARGO_MANIFEST_DIR:manifest,SEMIO_WORKSPACE_ROOT:root,SEMIO_TEST_ARTIFACT_DIR:artifacts,
   SEMIO_TEST_CLI:join(products,"semio.exe"),SEMIO_TOOL_REPO:join(products,"repo.exe"),
   PATH:[dirname(process.execPath),process.env.PATH??""].join(delimiter)};
  for(const name of ["a_person_can_preview_a_file_through_the_actual_native_repo_gate","an_agent_test_is_visible_read_only_after_dashboard_reattachment"]){
   const result=spawnSync(join(products,"journeys.exe"),[name,"--exact","--nocapture"],{cwd:manifest,env,timeout:58_000,encoding:"utf8"});
   process.stderr.write((result.stdout??"")+(result.stderr??""));
   expect(result.error).toBeUndefined();
   expect(result.status).toBe(0);
   expect(result.stdout).toContain("1 passed");
  }
 }finally{rmSync(artifacts,{recursive:true,force:true,maxRetries:5,retryDelay:200});}
},135_000);
