/** 🧪️ Tests the command-local native pin without running a release. */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync,chmodSync}from"node:fs";
import{join}from"node:path";
import{releaseFrontendV1}from"./exec-release-command.ts";

test("the command uses only the validated pair and keeps the logical command unchanged",()=>{
 const base=join(import.meta.dir,"🗑️generated");mkdirSync(base,{recursive:true});const home=mkdtempSync(join(base,"frontend-")),id="a".repeat(64),directory=join(home,".local/share/semio/repo/g",id);
 const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
 try{
  mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"repo"),"frontend");chmodSync(join(directory,"repo"),0o700);
  writeFileSync(join(directory,"release-source.json"),"release");
  const pair={version:1,platform:"darwin",frontend:hash("frontend"),release:hash("release")};writeFileSync(join(directory,"pair.json"),JSON.stringify(pair));
  const logical=join(home,".local/bin/repo"),env={PATH:"/usr/bin",SEMIO_RELEASE_FRONTEND_ID:id,SEMIO_RELEASE_FRONTEND_SHA256:pair.frontend,SEMIO_RELEASE_SOURCE_SHA256:pair.release};
  const selected=releaseFrontendV1(logical,env,home);
  expect(selected.binary).toBe(join(directory,"repo"));
  expect(selected.environment.SEMIO_REPO_BINARY).toBe(selected.binary);
  expect(selected.environment.PATH).toBe(directory+":/usr/bin");
  expect(logical).toBe(join(home,".local/bin/repo"));
  expect(()=>releaseFrontendV1(join(home,"other"),env,home)).toThrow();
  writeFileSync(join(directory,"repo"),"tampered");
  expect(()=>releaseFrontendV1(logical,env,home)).toThrow();
  expect(()=>releaseFrontendV1(logical,{SEMIO_RELEASE_FRONTEND_ID:id},home)).toThrow();
  expect(releaseFrontendV1(logical,{PATH:"/usr/bin"},home).binary).toBe(logical);
 }finally{rmSync(home,{recursive:true,force:true});}
});
