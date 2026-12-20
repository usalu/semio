/** 📣️ Contract: every unpublished local edit the engines log becomes one fleet blocker per path through the blockers domain with a bilingual fix suggestion; the lines the TypeScript engine writes validate against the closed schema (Ajv), the fold per path, the request and the deduplication follow the log, and a failing submission is swallowed and said in both languages.
 * @see ../🟦️.ts @see ../🧬️schema/🔣️.json */
import Ajv from "ajv";
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Blockers} from "../../../../🚧️blockers/🟦️.ts";
import {UNPUBLISHED_EDIT_POLICY_V1} from "../../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,watchUnpublishedV1,type ReplicaV1} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {createRealUnpublishedEditReporterV1,createUnpublishedEditReporterV1,foldUnpublishedEditsV1,parseUnpublishedEditsV1,unpublishedEditRequestV1,type UnpublishedEditV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`unpublished-report-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const row=(path:string,local:string,winner:string|null,atMs=1797430900000):UnpublishedEditV1=>({version:1,path,reason:"held-back",local:{sha256:local.repeat(64),mtimeMs:atMs-400000},winner:winner===null?null:{sha256:winner.repeat(64),origin:"g1-m14",hlc:`${atMs-900000}-000000-g1-m14`},sinceMs:atMs-300000,atMs});
const validator=()=>new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/UnpublishedEdit"});

test("the closed record validates with Ajv, a foreign or torn line is skipped and the newest records remain",()=>{
 const check=validator(),good=row("src/a.ts","a","b");
 expect(check(good)).toBe(true);
 expect(check({...good,extra:1})).toBe(false);
 expect(check({...good,reason:"other"})).toBe(false);
 expect(check({...good,local:{sha256:"nope",mtimeMs:1}})).toBe(false);
 const text=[JSON.stringify(good),"{\"version\":1,\"path\":","not json",JSON.stringify({...good,version:2}),JSON.stringify(row("src/b.ts","c",null))].join("\n");
 expect(parseUnpublishedEditsV1(text).map(each=>each.path)).toEqual(["src/a.ts","src/b.ts"]);
});

test("the request names the path only in its summary, lists both languages in the detail and carries the fleet scoped fix suggestion",()=>{
 const rows=[row("src/a.ts","a","b"),row("src/a.ts","c","b",1797431900000)],request=unpublishedEditRequestV1("src/a.ts",rows);
 expect(request.summary).toBe("Local edit of src/a.ts stays unpublished");
 expect(request.agent).toBe("fleet-replica-unpublished");
 expect(request.severity).toBe("degrading");
 expect(request.suggestion?.scope).toBe("fleet");
 expect(request.suggestion?.kind).toBe("fix");
 expect(request.suggestion?.summary).toContain("repo replica quarantine --reassert");
 expect(request.suggestion?.summary).toContain(" / ");
 expect(request.detail).toContain("differs from winner");
 expect(request.detail).toContain("weicht vom Gewinner");
 expect(request.detail).toContain("g1-m14");
 expect(request.evidence).toEqual([UNPUBLISHED_EDIT_POLICY_V1.logPath]);
 expect([...foldUnpublishedEditsV1(rows)].map(([path,held])=>[path,held.length])).toEqual([["src/a.ts",2]]);
});

test("a repeated log reports each path once, a new digest reports again, and a failing submission is swallowed and said in both languages",()=>{
 const rows=[row("src/a.ts","a","b"),row("src/b.ts","c","d")],sent:string[]=[],said:string[]=[];
 const good=createUnpublishedEditReporterV1({read:()=>rows,say:line=>said.push(line),schedule:run=>run(),submit:request=>{sent.push(request.summary);}});
 good();good();
 expect(sent).toHaveLength(2);
 const more=[...rows,row("src/a.ts","e","b",1797432000000)],again=createUnpublishedEditReporterV1({read:()=>more,say:line=>said.push(line),schedule:run=>run(),submit:request=>{sent.push(request.summary);}});
 again();
 expect(sent).toHaveLength(4);
 const bad=createUnpublishedEditReporterV1({read:()=>rows,say:line=>said.push(line),schedule:run=>run(),submit:()=>{throw Error("disk full");}});
 expect(()=>bad()).not.toThrow();
 expect(said.some(line=>line.includes("disk full")&&line.includes(" / ")&&line.includes("unveröffentlichten"))).toBe(true);
});

test("a line the TypeScript engine writes validates against the schema and becomes a blocker of the blockers domain",async()=>{
 const store=temp("store"),clock={now:Date.now()},roots={a:temp("a"),b:temp("b")},path="🎣️tiers/🩹️edit.patch";
 const open=(worktree:string,originId:string):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},()=>{});
 const a=await open(roots.a,"a"),b=await open(roots.b,"b");
 try{
  mkdirSync(join(roots.a,"🎣️tiers"),{recursive:true});writeFileSync(join(roots.a,path),"head\n");await publishOnceV1(a);await followOnceV1(b);
  clock.now+=1000;const file=join(roots.b,path);writeFileSync(file,"a newer local edit\n");utimesSync(file,(clock.now+5000)/1000,(clock.now+5000)/1000);
  const result={scanned:1,published:0,deleted:0,touched:0,bytes:0,retry:[path]};
  await watchUnpublishedV1(b,[path],result);clock.now+=UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds;await watchUnpublishedV1(b,[path],result);
  const lines=readFileSync(join(roots.b,...UNPUBLISHED_EDIT_POLICY_V1.logPath.split("/")),"utf8").split("\n").filter(line=>line!=="");
  expect(lines).toHaveLength(1);
  expect(validator()(JSON.parse(lines[0]!))).toBe(true);
  createRealUnpublishedEditReporterV1({root:roots.b,origin:"b",say:()=>{}})();
  await new Promise(done=>setTimeout(done,200));
  const list=new Blockers(roots.b,"b").list({},Date.now()).blockers;
  expect(list.map(each=>each.summary)).toEqual([`Local edit of ${path} stays unpublished`]);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);
