import { expect, test } from "bun:test";
import Ajv from "ajv";
import { defineCatalogV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "../📖️texts/🔣️.json";
import { ownProcessIdentityV1 } from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { writeHealthV1 } from "../../🛡️resilience/🟦️.ts";
import { replicaFindingNoticeV1, replicaNoticeV1, runReplicaCommandV1 } from "../⌨️command/🟦️.ts";
import fixture from "./🧫️fixtures/status-findings.json";

test("status finding guidance matches the actionable finding in both languages", () => {
 expect(() => defineCatalogV1(texts)).not.toThrow();
 const ajv=new Ajv();
 const validate=ajv.compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["kind","origin","en","de","command"],properties:{kind:{type:"string"},origin:{type:"string"},en:{type:"string"},de:{type:"string"},command:{type:["string","null"]}},additionalProperties:false}}},additionalProperties:false});
 expect(validate(fixture)).toBe(true);
 for(const row of fixture.cases){
  const finding={...row,version:1 as const,reason:"fixture",count:2,sinceMs:0,sample:[]};
  const oracle=ajv.compile(row.command===null?{type:"string",not:{pattern:"repo replica confirm"}}:{type:"string",pattern:row.command});
  for(const lang of ["en","de"] as const){
   const notice=replicaFindingNoticeV1(finding,lang);
   const text=replicaNoticeV1(lang,notice.key,notice.variables);
   expect(text).toContain(row[lang]);
   expect(oracle(text)).toBe(true);
   if(row.kind==="publish-paused")expect(text).not.toContain("--origin=");
  }
 }
});


test("status renders the actual stored finding without advising confirmation", async () => {
 const scratch=await mkdtemp(join(resolve(process.env.SEMIO_TICKET_DIR ?? tmpdir()),"finding-status-"));
 try {
  const worktree=join(scratch,"worktree"),store=join(scratch,"store"),cache=join(worktree,".cache","f");
  await mkdir(cache,{recursive:true}); await mkdir(store,{recursive:true});
  await writeFile(join(cache,"machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"0123456789abcdef0123456789abcdef"}));
  const boot=join(cache,"boot"); await mkdir(boot);
  await writeFile(join(boot,"beat.json"),JSON.stringify({version:1,...ownProcessIdentityV1(),parent:process.ppid,startedMs:Date.now(),wallMs:Date.now(),phase:"run",base:worktree,source:"worktree",lagMs:0}));
  const row=fixture.cases[0]!;
  await writeHealthV1(worktree,{version:1,wallMs:Date.now(),pid:1,code:"0".repeat(64),store:"ok",storeSinceMs:0,pending:null,failures:[],trust:{scope:"shared-source",verifiedMs:null,lostMs:null,lostKind:null},findings:[{version:1,kind:row.kind,origin:row.origin,reason:"fixture",count:2,sinceMs:0,sample:[],en:row.en,de:row.de}]});
  for(const lang of ["en","de"] as const){
   const lines:string[]=[];
   const result=await runReplicaCommandV1(["status","--worktree",worktree,"--store",store,"--language",lang],{root:worktree,environment:{},signal:new AbortController().signal,write:()=>{},notice:line=>lines.push(line)});
   expect(result.exitCode).toBe(0);
   const finding=lines.find(line=>line.includes(row.kind));
   expect(finding).toContain(row[lang]);
   expect(finding).not.toContain("repo replica confirm");
  }
 } finally { await rm(scratch,{recursive:true,force:true}); }
});
