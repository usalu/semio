/** 🏛️ Contract: a stale put that a peer applied while the authority keeps its own file is answered with a proper put of the authority content on the stale content (`reassert-authority`), so the peer converges without a nudge of the file; the verdict, the drop directory and the rate limit are played from the language-agnostic fixture against an independent Python oracle.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,readEventsV1,writeBlobV1} from "../../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,reassertAuthorityV1} from "../../🟦️.ts";
import {AUTHORITY_POLICY_V1,authorityDirectoryV1,authorityVerdictV1,pendingAuthorityRequestsV1,takeAuthorityRequestsV1,writeAuthorityBatchV1,type AuthorityRequestV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-authority-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🏛️authority/notes.txt";

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every case has the verdict of the fixture",()=>{
 for(const row of fixture.cases)expect(authorityVerdictV1({path:row.path,sha256:row.sha256,base:row.base,file:row.file,head:row.head}),JSON.stringify(row)).toBe(row.expected);
});

test("the independent Python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"check"],{encoding:"utf8"});
 expect(run.stdout).toContain("0 mismatches");expect(run.status).toBe(0);
});

test("the drop directory hands out at most perTurn requests per interval, oldest batch first, and rewrites the rest",()=>{
 const tree=temp("drop"),now=1_000_000_000_000,rows:AuthorityRequestV1[]=[];
 for(let index=0;index<AUTHORITY_POLICY_V1.perTurn+7;index++)rows.push({version:1,path:`d/${index}.txt`,sha256:sha(`a${index}`),base:sha(`b${index}`),hlc:`${now}-000000-old`,origin:"good",atMs:now});
 const name=writeAuthorityBatchV1(tree,rows)!;
 expect(existsSync(join(authorityDirectoryV1(tree),name))).toBe(true);
 expect(pendingAuthorityRequestsV1(tree)).toBe(rows.length);
 const first=takeAuthorityRequestsV1(tree,now);
 expect(first.length).toBe(AUTHORITY_POLICY_V1.perTurn);expect(first[0]!.path).toBe("d/0.txt");
 expect(takeAuthorityRequestsV1(tree,now+1)).toEqual([]);
 const second=takeAuthorityRequestsV1(tree,now+AUTHORITY_POLICY_V1.intervalMilliseconds);
 expect(second.map(row=>row.path)).toEqual(["d/50.txt","d/51.txt","d/52.txt","d/53.txt","d/54.txt","d/55.txt","d/56.txt"]);
 expect(readdirSync(authorityDirectoryV1(tree))).toEqual([]);
 writeAuthorityBatchV1(tree,[{...rows[0]!,atMs:now-AUTHORITY_POLICY_V1.maximumAgeMilliseconds-1}]);
 expect(takeAuthorityRequestsV1(tree,now+10*AUTHORITY_POLICY_V1.intervalMilliseconds)).toEqual([]);
});

test("a stale put that a peer applied is answered by the authority with a put on the stale content and the peer converges",async()=>{
 const store=temp("store"),authorityTree=temp("authority"),peerTree=temp("peer"),source=temp("blobs"),now=Date.now();
 const blob=async(text:string,origin:string):Promise<string>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);return sha(text);};
 const open=(worktree:string,originId:string)=>openReplicaV1({worktree,storeRoot:store,originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},()=>{});
 mkdirSync(join(authorityTree,"🏛️authority"),{recursive:true});
 writeFileSync(join(authorityTree,path),"authoritative\n");
 const authority=await open(authorityTree,"auth"),peer=await open(peerTree,"peer");
 try{
  await publishOnceV1(authority);
  await followOnceV1(peer);
  expect(readFileSync(join(peerTree,path),"utf8")).toBe("authoritative\n");
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+120_000,counter:0},"good"),operation:"put",path,sha256:await blob("stale\n","good"),bytes:6,executable:false,kind:"file" as const,base:sha("authoritative\n")}]);
  await followOnceV1(peer);
  expect(readFileSync(join(peerTree,path),"utf8")).toBe("stale\n");
  expect(readFileSync(join(authorityTree,path),"utf8")).toBe("authoritative\n");
  const request=(over:Partial<AuthorityRequestV1>={}):AuthorityRequestV1=>({version:1,path,sha256:sha("authoritative\n"),base:sha("stale\n"),hlc:formatHlcV1({ms:now+120_000,counter:0},"good"),origin:"good",atMs:now,...over});
  const edited=await reassertAuthorityV1(authority,[request({sha256:sha("other\n")})]);
  expect(edited.republished).toBe(0);expect(edited.skipped).toEqual({moved:1});
  const answered=await reassertAuthorityV1(authority,[request()]);
  expect(answered.republished).toBe(1);expect(answered.retry).toEqual([]);
  const events=(await readEventsV1(store,"auth",undefined)).events.filter(event=>event.path===path);
  const last=events[events.length-1]!;
  expect(last.operation).toBe("put");expect(last.sha256).toBe(sha("authoritative\n"));expect(last.base).toBe(sha("stale\n"));expect(last.reassert).toBeUndefined();
  await followOnceV1(peer);
  expect(readFileSync(join(peerTree,path),"utf8")).toBe("authoritative\n");
  expect(readFileSync(join(authorityTree,path),"utf8")).toBe("authoritative\n");
  const again=await reassertAuthorityV1(authority,[request()]);
  expect(again.republished).toBe(1);
 }finally{await closeReplicaV1(authority);await closeReplicaV1(peer);}
},120_000);
