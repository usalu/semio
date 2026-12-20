import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
setDefaultTimeout(60_000);
import {spawnSync} from "node:child_process";
import {generateKeyPairSync} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {healCollectBlockedV1,healCollectSummaryV1,healFaultsV1,healActivityV1,healProgressingV1,healDigestKindV1,healDirectModeV1,healShapeRefusedV1,healAcquireLeaseV1,healAssigneesV1,healDirectPlanV1,healDirectV1,healEnrolledV1,healPinnedBootVersionV1,healUnmeshedV1,healWakeV1,healHistoryV1,healStalledV1,healLeaseVerdictV1,healNoticeV1,healPinnedV1,healPlanV1,healPolicyV1,healReleaseLeaseV1,healRoundV1 as healRoundUnsignedV1,healSchemaV1,healStorePathsV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

import {meshEntrySignV1} from "../../🕸️mesh/🧭️reach/🟨️.mjs";
import {directiveVerdictV1} from "../../../🛟️supervisor/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-heal-"));scratch.push(path);return path;};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},healSchemaV1).validate(value).length===0;

test("the fixture is valid against the schema and plans, lease verdicts and assignments give its expectations",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.plan)expect(healPlanV1(row)).toEqual(row.expected);
 for(const row of fixture.lease)expect(healLeaseVerdictV1(row.lease,row.nowMs,row.self)).toBe(row.expected);
 for(const row of fixture.assign)expect(healAssigneesV1(row.target,row.healers,row.count)).toEqual(row.expected);
});

test("the shape refusal of a mode order and the direct mode of the fixture are given by the rules",()=>{
 for(const row of fixture.shapeRefused)expect(healShapeRefusedV1(row.order??undefined,row.outcome??undefined)).toBe(row.expected);
 const now=Date.now();
 for(const row of fixture.directMode){
  const plan=healDirectPlanV1({unmeshed:[{originId:"g1-m16",reason:"no-roster-entry",attestAgeMs:row.ageMs,clockAgeMs:row.ageMs,digest:row.digest,shapeRefused:row.shapeRefused}],pinned:row.pinned,healers:["g1-server"],self:"g1-server",history:{},nowMs:now,budget:1});
  expect(plan.map(step=>step.mode)).toEqual([row.expected]);
 }
});

test("the shape refusal is read from the order and the outcome files of the origin folder",()=>{
 const store=temporary(),now=Date.now(),folder=join(store,"v1","origins","g1-m02");
 enroll(store,"g1-m02",{wallMs:now});
 writeFileSync(join(folder,"supervisor-restart.json"),JSON.stringify({sequence:9,mode:"adopt-store"}));
 expect(healEnrolledV1(store,now)[0].shapeRefused).toBe(false);
 writeFileSync(join(folder,"supervisor-outcome.json"),JSON.stringify({state:"refused",reason:"shape",sequence:9}));
 expect(healEnrolledV1(store,now)[0].shapeRefused).toBe(true);
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");
 expect(run.status).toBe(0);
});

test("every planned reason is a known notice with an English and a German text",()=>{
 for(const row of fixture.plan)for(const step of row.expected){const notice=healNoticeV1(step.reason.key,step.reason.params);expect(notice.en).not.toMatch(/\{[a-z]+\}/u);expect(notice.de).not.toMatch(/\{[a-z]+\}/u);}
});

test("of many healers racing for one lease exactly one holds it, and only the holder releases it",async()=>{
 const store=temporary(),now=Date.now();
 const results=await Promise.all(Array.from({length:8},(_,index)=>healAcquireLeaseV1(store,"g1-m02",`g1-h${index}`,"restart-replica",now,healPolicyV1,150)));
 const won=results.filter(row=>row.ok);
 expect(won.length).toBe(1);
 const holder=JSON.parse(readFileSync(healStorePathsV1(store).lease("g1-m02"),"utf8"));
 expect(results.filter(row=>!row.ok).every(row=>row.holder===holder.holder)).toBe(true);
 healReleaseLeaseV1(store,"g1-m02","not-the-token");
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-late","wake",now,healPolicyV1,10)).ok).toBe(false);
 healReleaseLeaseV1(store,"g1-m02",won[0].token);
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-late","wake",now,healPolicyV1,10)).ok).toBe(true);
 expect((await healAcquireLeaseV1(store,"g1-m02","g1-other","wake",now+healPolicyV1.leaseMilliseconds+1,healPolicyV1,10)).ok).toBe(true);
});

test("the pinned snapshot is the first complete pin; a bridge pin is skipped for the newest complete snapshot",()=>{
 const store=temporary(),code=join(store,"v1","bootstrap","code"),module="🧰️framework/m";
 const seal=(digest:string,createdMs:number,complete:boolean)=>{mkdirSync(join(code,digest),{recursive:true});writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({digest,createdMs,moduleRoot:module,files:complete?[{path:`${module}/🔁️replica/📜️script.ts`,sha256:"0".repeat(64)}]:[]}));utimesSync(join(code,digest),1,1);};
 const [a,b,c]=["a","b","c"].map(letter=>letter.repeat(64));
 seal(a,1,true);seal(b,3,false);seal(c,2,true);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":b}}));
 expect(healPinnedV1(store)).toBe(c);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":a}}));
 expect(healPinnedV1(store)).toBe(a);
});

const originKeys:Record<string,string>={},identities=new Map<string,string>();
const entry=(originId:string,changes:Record<string,unknown>={})=>{
 if(!identities.has(originId)){const pair=generateKeyPairSync("ed25519");originKeys[originId]=pair.publicKey.export({format:"der",type:"spki"}).toString("base64url");identities.set(originId,pair.privateKey.export({format:"der",type:"pkcs8"}).toString("base64url"));}
 const body={version:1,originId,platform:"macos",user:"u",port:22977,addresses:["10.0.0.9"],macs:["3c:9c:0f:81:4c:aa"],userKeys:[],hostKeys:[],sequence:1,wallMs:Date.now(),...changes};
 return {...body,signature:meshEntrySignV1(body,identities.get(originId)!)};
};
const healRoundV1=(input:Parameters<typeof healRoundUnsignedV1>[0])=>healRoundUnsignedV1({originKeys,...input});

test("a round resumes a paused agent and restarts a silent replica through the mesh, audits before and after, and respects the cool-down next round",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=(name:string)=>join(store,"v1","origins",name);
 mkdirSync(origin("g1-m02"),{recursive:true});mkdirSync(origin("g1-m03"),{recursive:true});
 writeFileSync(join(origin("g1-m02"),"attest.json"),JSON.stringify({wallMs:now-10_000,daemonDigest:""}));
 writeFileSync(join(origin("g1-m03"),"attest.json"),JSON.stringify({wallMs:now-3_600_000,daemonDigest:""}));
 const calls:string[]=[];
 const status=(stopped:object[])=>({status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:14,replicaPid:1,stopped,zombies:[]}}});
 const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{calls.push(`${input.peer.originId} ${input.verb} ${input.args.join(" ")}`.trim());if(input.verb==="status")return input.peer.originId==="g1-m02"?status([{pid:4242,ppid:1,comm:"claude",stoppedForMs:120_000},{pid:4343,ppid:1,comm:"Safari",stoppedForMs:120_000}]):status([]);return {status:0,answer:{ok:true,result:{verb:input.verb}}};};
 const round=()=>healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),entry("g1-m02"),entry("g1-m03")],revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs:now});
 const first=await round();
 expect(calls).toEqual(["g1-m02 status","g1-m03 status","g1-m02 resume 4242 4343","g1-m03 restart-replica"]);
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m02 resume-agents started","g1-m02 resume-agents done","g1-m03 restart-replica started","g1-m03 restart-replica done"]);
 expect(first.rows[0].notice.de.length).toBeGreaterThan(0);
 const local=readFileSync(join(directory,"heal.jsonl"),"utf8"),shared=readFileSync(healStorePathsV1(store).audit("g1-server"),"utf8");
 expect(local).toBe(shared);
 for(const row of local.trimEnd().split("\n"))expect(validate("AuditRow",JSON.parse(row))).toBe(true);
 expect(healHistoryV1(directory,now).hourCount).toBe(2);
 calls.length=0;
 const second=await round();
 expect(calls).toEqual(["g1-m02 status","g1-m03 status"]);
 expect(second.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m03 escalate started","g1-m03 escalate failed"]);
});

test("a failing mesh call is audited as failed, a held lease as held, and the lease is released after an action",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m05");
 mkdirSync(origin,{recursive:true});writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:now-7_200_000,daemonDigest:""}));
 const roster=[entry("g1-server"),entry("g1-m05")],revocations={version:1,entries:[]};
 const failing=async(input:{verb:string})=>input.verb==="status"?{status:0,answer:{ok:true,result:{version:1,platform:"linux",wallMs:now,uptimeSeconds:1,load:0,diskFreeBytes:null,bootVersion:null,replicaPid:null,stopped:[],zombies:[]}}}:{status:1,answer:{ok:false,notice:{en:"no replica daemon pid",de:"keine PID"}}};
 const failed=await healRoundV1({storeRoot:store,self:"g1-server",directory,roster,revocations,pinned:null,call:failing,settleMs:10,nowMs:now});
 expect(failed.rows.map(row=>row.outcome)).toEqual(["started","failed"]);
 expect(failed.rows[1].notice.en).toContain("no replica daemon pid");
 rmSync(healStorePathsV1(store).audit("g1-server"),{force:true});
 await healAcquireLeaseV1(store,"g1-m05","g1-m01","restart-replica",now,healPolicyV1,10);
 const held=await healRoundV1({storeRoot:store,self:"g1-server",directory:temporary(),roster,revocations,pinned:null,call:failing,settleMs:10,nowMs:now});
 expect(held.rows.map(row=>`${row.outcome} ${row.notice.en.includes("g1-m01")}`)).toEqual(["held true"]);
});

test("an unreachable peer with a stale attestation is woken, a fresh one is left alone",async()=>{
 const store=temporary(),now=Date.now(),write=(name:string,ageMs:number)=>{mkdirSync(join(store,"v1","origins",name),{recursive:true});writeFileSync(join(store,"v1","origins",name,"attest.json"),JSON.stringify({wallMs:now-ageMs,daemonDigest:""}));};
 write("g1-m06",3_600_000);write("g1-m07",60_000);
 const round=await healRoundV1({storeRoot:store,self:"g1-server",directory:temporary(),roster:[entry("g1-server"),entry("g1-m06"),entry("g1-m07")],revocations:{version:1,entries:[]},pinned:null,call:async()=>({status:255,answer:undefined,error:"timeout"}),settleMs:10,nowMs:now});
 expect(round.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m06 wake started","g1-m06 wake done","g1-m06 operator refused"]);
 expect(round.targets.map(row=>row.reachable)).toEqual([false,false]);
});

test("the boot version of the pinned snapshot is read from its sealed boot program, and is null without one",()=>{
 const store=temporary(),code=join(store,"v1","bootstrap","code"),digest="d".repeat(64),module="🧰️framework/m",boot=`${module}/🔁️replica/🥾️entry/🟨️.mjs`;
 mkdirSync(join(code,digest,"files",module,"🔁️replica","🥾️entry"),{recursive:true});
 writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({digest,createdMs:1,moduleRoot:module,files:[{path:boot,sha256:"0".repeat(64)}]}));
 writeFileSync(join(code,digest,"files",boot),"/** boot */\nexport const bootVersionV1=25;\n");
 expect(healPinnedBootVersionV1(store,digest)).toBe(25);
 expect(healPinnedBootVersionV1(store,"e".repeat(64))).toBeNull();
 expect(healPinnedBootVersionV1(store,null)).toBeNull();
});

const policy=healPolicyV1.actions["direct-restart"],DAY=86_400_000;
const enroll=(store:string,name:string,attest:object|null,addresses:object|null=null)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});if(attest!==null)writeFileSync(join(folder,"attest.json"),JSON.stringify(attest));if(addresses!==null)writeFileSync(join(folder,"addresses.json"),JSON.stringify(addresses));};

test("a round adopts the pinned snapshot on a retired peer whose upgrade waits and on one without a record and an older boot, and never touches its retirement",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=(name:string)=>join(store,"v1","origins",name),pinned="a".repeat(64),retired=JSON.stringify({version:1,originId:"x",by:"g1-server",hlc:"1-000000-g1-server",wallMs:1,reason:"stale",retired:true});
 for(const name of ["g1-m02","g1-m03"]){
  mkdirSync(origin(name),{recursive:true});
  writeFileSync(join(origin(name),"attest.json"),JSON.stringify({wallMs:now-1000,daemonDigest:"b".repeat(64)}));
  writeFileSync(join(origin(name),"retired.json"),retired.replace('"x"',`"${name}"`));
  if(name==="g1-m02")writeFileSync(join(origin(name),"newer-code.json"),JSON.stringify({state:"waiting",atMs:now-2*3_600_000}));
 }
 const snapshot=join(store,"v1","bootstrap","code",pinned);mkdirSync(join(snapshot,"files"),{recursive:true});writeFileSync(join(snapshot,"files","a.txt"),"a");writeFileSync(join(snapshot,"sealed.json"),JSON.stringify({version:1,digest:pinned,createdMs:now,moduleRoot:"m",files:[{path:"a.txt",bytes:1,sha256:"ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb"}]}));
 const before=["g1-m02","g1-m03"].map(name=>readFileSync(join(origin(name),"retired.json"),"utf8")),calls:string[]=[];
 const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{calls.push(`${input.peer.originId} ${input.verb} ${input.args.map(arg=>arg.slice(0,4)).join(" ")}`.trim());if(input.verb==="status")return {status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:input.peer.originId==="g1-m02"?25:18,replicaPid:1,stopped:[],zombies:[]}}};return {status:0,answer:{ok:true,result:{verb:input.verb}}};};
 const round=await healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),entry("g1-m02"),entry("g1-m03")],revocations:{version:1,entries:[]},pinned,pinnedBootVersion:25,call,settleMs:10,nowMs:now});
 expect(round.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m02 adopt-code started","g1-m02 adopt-code done","g1-m03 adopt-code started","g1-m03 adopt-code done"]);
 expect(round.rows[2].notice.key).toBe("heal.adopt-boot");
 expect(calls).toEqual(["g1-m02 status","g1-m03 status","g1-m02 adopt aaaa","g1-m03 adopt aaaa"]);
 expect(["g1-m02","g1-m03"].map(name=>readFileSync(join(origin(name),"retired.json"),"utf8"))).toEqual(before);
 expect(round.targets.map(row=>row.retired)).toEqual([true,true]);
});

test("a wake with only the placeholder or other unusable addresses is refused with a typed notice once per cool-down and never recorded as done; a usable address among them is the only one sent",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now();
 mkdirSync(join(store,"v1","origins","g1-m06"),{recursive:true});writeFileSync(join(store,"v1","origins","g1-m06","attest.json"),JSON.stringify({wallMs:now-3_600_000,daemonDigest:""}));
 const placeholder=entry("g1-m06",{macs:["02:00:00:00:00:00"]}),down=async()=>({status:255,answer:undefined,error:"timeout"});
 const round=()=>healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),placeholder],revocations:{version:1,entries:[]},pinned:null,call:down,settleMs:10,nowMs:now});
 const first=await round();
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m06 wake refused","g1-m06 operator refused"]);
 expect(first.rows[0].notice.key).toBe("heal.wake-placeholder");
 expect(first.rows[0].notice.en).toContain("02:00:00:00:00:00");expect(first.rows[0].notice.de).toContain("Platzhalter");
 expect(validate("AuditRow",first.rows[0])).toBe(true);
 expect((await round()).rows).toEqual([]);
 expect(readFileSync(join(directory,"heal.jsonl"),"utf8")).not.toContain('"outcome":"done"');
 expect(await healWakeV1(["02:00:00:00:00:00","0a:11:22:33:44:55","ff:ff:ff:ff:ff:ff","00:00:00:00:00:00","nonsense"])).toEqual([false,false,false,false,false]);
});

test("the enrollment is read from the origin folders of the store: fresh attestation or address row, valid origin names only",()=>{
 const store=temporary(),now=Date.now();
 enroll(store,"g1-m02",{wallMs:now-60_000,hlc:`${now-7_200_000}-000033-g1-m02`});
 enroll(store,"g1-m07",null,{observedAtMs:now-1000});
 enroll(store,"g1-m09",{wallMs:now-15*DAY});
 enroll(store,"Not_An_Origin",{wallMs:now});
 mkdirSync(join(store,"v1","origins","g1-m11"),{recursive:true});
 expect(healEnrolledV1(store,now)).toEqual([{originId:"g1-m02",shapeRefused:false,digest:null,attestAgeMs:60_000,clockAgeMs:7_200_000,activity:null},{originId:"g1-m07",shapeRefused:false,digest:null,attestAgeMs:null,clockAgeMs:null,activity:null}]);
});

test("an enrolled origin without a usable roster entry, or with one nobody refreshes, is unmeshed",()=>{
 const now=Date.now(),row=(originId:string)=>({originId,attestAgeMs:1000,clockAgeMs:1000});
 const roster=[{...entry("g1-m03"),wallMs:now-1000},{...entry("g1-m15"),wallMs:now-policy.entryStaleMilliseconds-1}];
 expect(healUnmeshedV1([row("g1-m02"),row("g1-m03"),row("g1-m15")],roster,now).map(item=>`${item.originId} ${item.reason}`)).toEqual(["g1-m02 no-roster-entry","g1-m15 stale-entry"]);
});

test("the direct plan restarts only stuck, assigned, allowed, cooled-down origins the mesh plan leaves alone, freshest first, within the budget",()=>{
 const now=Date.now(),healers=["g1-server"],row=(originId:string,attestAgeMs:number|null,clockAgeMs:number|null)=>({originId,reason:"no-roster-entry" as const,attestAgeMs,clockAgeMs});
 const input={unmeshed:[row("g1-m02",policy.attestStaleMilliseconds,null),row("g1-m07",null,null),row("g1-m11",1000,policy.hlcStaleMilliseconds),row("g1-m16",1000,1000),row("g1-m17",5000,policy.hlcStaleMilliseconds),row("g1-m18",5000,policy.hlcStaleMilliseconds)],healers,self:"g1-server",history:{"g1-m17|direct-restart":now-1000} as Record<string,number>,nowMs:now,budget:10,busy:["g1-m18"]};
 const plan=healDirectPlanV1(input);
 expect(plan.map(step=>step.peer)).toEqual(["g1-m11","g1-m02","g1-m07"]);
 expect(plan[0]).toMatchObject({action:"direct-restart",args:[],reason:{key:"heal.direct-restart",params:{peer:"g1-m11",why:"no-roster-entry",minutes:"60"}}});
 expect(healDirectPlanV1({...input,budget:2}).map(step=>step.peer)).toEqual(["g1-m11","g1-m02"]);
 expect(healDirectPlanV1({...input,budget:0})).toEqual([]);
 expect(healDirectPlanV1({...input,healers:["g1-server","g1-m01","g1-m03","g1-m04"],self:"g1-m04"}).length).toBeLessThan(plan.length+1);
 expect(healDirectPlanV1({...input,self:"g1-m11",healers:["g1-m11"]}).some(step=>step.peer==="g1-m11")).toBe(false);
 const disabled={...healPolicyV1,actions:{...healPolicyV1.actions,"direct-restart":{...policy,enabled:false}}};
 expect(healDirectPlanV1(input,disabled)).toEqual([]);
});

test("the directed order is a closed order the boot stage accepts, once, and a second order runs after the first",()=>{
 const store=temporary(),now=1_796_994_312_000,file=join(store,"v1","origins","g1-m02","supervisor-restart.json");
 mkdirSync(join(store,"v1","origins","g1-m02"),{recursive:true});
 const first=healDirectV1(store,"g1-m02","heal-g1-server",now,"x".repeat(900));
 expect(first).toBe(1_796_994_312);
 const written=JSON.parse(readFileSync(file,"utf8"));
 expect(written.reason.length).toBe(500);
 expect(directiveVerdictV1(written,"g1-m02",0).kind).toBe("due");
 expect(directiveVerdictV1(written,"g1-m02",first).kind).toBe("idle");
 expect(directiveVerdictV1(written,"g1-m03",0)).toEqual({kind:"refused",why:"origin"});
 expect(healDirectV1(store,"g1-m02","heal-g1-server",now,"again")).toBe(first+1);
 expect(directiveVerdictV1(JSON.parse(readFileSync(file,"utf8")),"g1-m02",first).kind).toBe("due");
});

test("a round orders a restart through the store for a stuck enrolled origin without a mesh entry, audits it, and leaves it alone during the cool-down",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),file=join(store,"v1","origins","g1-m02","supervisor-restart.json");
 enroll(store,"g1-m02",{wallMs:now-5000,hlc:`${now-7_200_000}-000033-g1-m02`,daemonDigest:""});
 enroll(store,"g1-m16",{wallMs:now-5000,hlc:`${now-5000}-000033-g1-m16`,daemonDigest:""});
 const round=()=>healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server")],revocations:{version:1,entries:[]},pinned:null,call:async()=>({status:255,answer:undefined,error:"none"}),settleMs:10,nowMs:now});
 const first=await round();
 expect(first.unmeshed.map(row=>`${row.originId} ${row.reason}`)).toEqual(["g1-m02 no-roster-entry","g1-m16 no-roster-entry"]);
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m02 direct-restart started","g1-m02 direct-restart done"]);
 for(const row of first.rows)expect(validate("AuditRow",row)).toBe(true);
 expect(first.rows[0].notice.de).toContain("Boot-Stufe");
 const order=JSON.parse(readFileSync(file,"utf8"));
 expect(order).toMatchObject({originId:"g1-m02",by:"heal-g1-server",drainMs:policy.drainMilliseconds});
 expect(directiveVerdictV1(order,"g1-m02",0).kind).toBe("due");
 expect((await round()).rows).toEqual([]);
});

test("a peer out of progress for the staleness horizon or never attested is restarted receive-only, a younger one plainly",()=>{
 const now=Date.now(),horizon=policy.rebaselineAfterMilliseconds,row=(originId:string,attestAgeMs:number|null,clockAgeMs:number|null)=>({originId,reason:"no-roster-entry" as const,attestAgeMs,clockAgeMs});
 expect(horizon).toBeGreaterThan(policy.hlcStaleMilliseconds);
 expect([null,horizon-1,horizon,9175*60_000].map(age=>healDirectModeV1(age))).toEqual(["rebaseline","restart","rebaseline","rebaseline"]);
 const plan=healDirectPlanV1({unmeshed:[row("g1-m13",9175*60_000,9175*60_000),row("g1-m11",1000,policy.hlcStaleMilliseconds),row("g1-m07",null,null)],healers:["g1-server"],self:"g1-server",history:{},nowMs:now,budget:10});
 expect(Object.fromEntries(plan.map(step=>[step.peer,[step.mode,step.reason.key]]))).toEqual({"g1-m11":["restart","heal.direct-restart"],"g1-m13":["rebaseline","heal.direct-rebaseline"],"g1-m07":["rebaseline","heal.direct-rebaseline"]});
 expect(healNoticeV1("heal.direct-rebaseline",{peer:"g1-m13",why:"x",minutes:"9175"}).de).toContain("g1-m13");
});

test("a peer that runs other code than the pinned one and made no progress for the adopt horizon is ordered to adopt the store, one on the pinned code is not",()=>{
 const now=Date.now(),horizon=policy.adoptStoreAfterMilliseconds,row=(originId:string,age:number,digest:string)=>({originId,reason:"no-roster-entry" as const,attestAgeMs:age,clockAgeMs:age,digest});
 expect(horizon).toBeGreaterThan(policy.hlcStaleMilliseconds-1);
 expect([[horizon,true],[horizon-1,true],[horizon,false],[null,true]].map(([age,behind])=>healDirectModeV1(age as number|null,undefined,behind as boolean))).toEqual(["adopt-store","restart","restart","rebaseline"]);
 const plan=healDirectPlanV1({unmeshed:[row("g1-m16",horizon,"old"),row("g1-m03",horizon,"pin")],pinned:"pin",healers:["g1-server"],self:"g1-server",history:{},nowMs:now,budget:10});
 expect(Object.fromEntries(plan.map(step=>[step.peer,step.mode]))).toEqual({"g1-m16":"adopt-store","g1-m03":"restart"});
 expect(healNoticeV1("heal.direct-adopt-store",{peer:"g1-m16",why:"x",minutes:"60"}).de).toContain("grünen Code");
});

test("the rebaseline order is a closed order of the boot stage and a plain restart names no mode",()=>{
 const store=temporary(),now=1_796_994_312_000,file=join(store,"v1","origins","g1-m13","supervisor-restart.json");
 mkdirSync(join(store,"v1","origins","g1-m13"),{recursive:true});
 healDirectV1(store,"g1-m13","heal-g1-server",now,"stale",healPolicyV1,"rebaseline");
 const order=JSON.parse(readFileSync(file,"utf8"));
 expect(order.mode).toBe("rebaseline");expect(directiveVerdictV1(order,"g1-m13",0).kind).toBe("due");
 healDirectV1(store,"g1-m13","heal-g1-server",now,"stuck");
 expect(JSON.parse(readFileSync(file,"utf8")).mode).toBeUndefined();
});

test("a snapshot sealed less than the stable time ago is never the pin, so a store that publishes every few minutes does not move every worker's target",()=>{
 const store=temporary(),code=join(store,"v1","bootstrap","code"),module="🧰️framework/m",now=10_000_000;
 const seal=(digest:string,createdMs:number)=>{mkdirSync(join(code,digest),{recursive:true});writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({digest,createdMs,moduleRoot:module,files:[{path:`${module}/🔁️replica/📜️script.ts`,sha256:"0".repeat(64),bytes:1,executable:false}]}));utimesSync(join(code,digest),createdMs/1000,createdMs/1000);};
 const [old,young]=["d","e"].map(letter=>letter.repeat(64));
 seal(old,now-healPolicyV1.pinStableMilliseconds-1);seal(young,now-60_000);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":young}}));
 expect(healPinnedV1(store,now)).toBe(old);
 expect(healPinnedV1(store,now+healPolicyV1.pinStableMilliseconds)).toBe(young);
});

test("a snapshot sealed from an old capture but landed in the store just now is not the pin, and the kind of a daemon digest is read from its sealed snapshot",()=>{
 const store=temporary(),code=join(store,"v1","bootstrap","code"),module="🧰️framework/m",now=Date.now();
 const seal=(digest:string,createdMs:number,landedMs:number,files:string[])=>{mkdirSync(join(code,digest),{recursive:true});writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({digest,createdMs,moduleRoot:module,files:files.map(path=>({path,sha256:"0".repeat(64),bytes:1,executable:false}))}));utimesSync(join(code,digest),landedMs/1000,landedMs/1000);};
 const [stable,fresh,binary]=["1","2","3"].map(letter=>letter.repeat(64)),script=`${module}/🔁️replica/📜️script.ts`;
 seal(stable,now-3_600_000,now-3_000_000,[script]);
 seal(fresh,now-2_400_000,now-60_000,[script]);
 seal(binary,now-3_600_000,now-3_600_000,["bin/repo-darwin-aarch64"]);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({pins:{"1":fresh}}));
 expect(healPinnedV1(store,now)).toBe(stable);
 expect(healPinnedV1(store,now+healPolicyV1.pinStableMilliseconds)).toBe(fresh);
 expect([stable,binary,"4".repeat(64),"x"].map(digest=>healDigestKindV1(store,digest))).toEqual(["script","native","unknown","unknown"]);
});

test("an action another healer started on a peer counts in the cool-down of every healer",()=>{
 const store=temporary(),directory=temporary(),now=Date.now();
 const row=(healer:string,action:string,atMs:number)=>JSON.stringify({version:1,atMs,healer,peer:"g1-m08",action,outcome:"started",notice:{key:"heal.x",params:{},en:"x",de:"x"}})+"\n";
 mkdirSync(dirname(healStorePathsV1(store).audit("g1-m17")),{recursive:true});
 writeFileSync(healStorePathsV1(store).audit("g1-m17"),row("g1-m17","restart-replica",now-60_000));
 expect(healHistoryV1(directory,now).history["g1-m08|restart-replica"]).toBeUndefined();
 expect(healHistoryV1(directory,now,store).history["g1-m08|restart-replica"]).toBe(now-60_000);
 expect(healHistoryV1(directory,now,store).hourCount).toBe(0);
});

test("the stall of a loop is read from its own activity record in its own clock: the later of the stage entry and the last progress to the record's own wallMs",()=>{
 const record={version:1,originId:"g1-m08",wallMs:2_000_000,sinceMs:500_000,progressMs:900_000};
 expect(healStalledV1(record,"g1-m08")).toBe(1_100_000);
 expect(healStalledV1({...record,progressMs:1_999_000},"g1-m08")).toBe(1_000);
 expect(healStalledV1(record,"g1-m09")).toBeNull();
 expect(healStalledV1(undefined,"g1-m08")).toBeNull();
 expect(healStalledV1({...record,wallMs:"x"},"g1-m08")).toBeNull();
});

test("an unmeshed machine in its first pass whose activity is fresh and advances gets no directed restart, one that stands still or has an old record does",()=>{
 const limit=1_200_000,now=1_800_000_000_000,activity={version:1,originId:"g1-m02",wallMs:now-4000,sinceMs:now-900_000,progressMs:now-30_000};
 expect(healActivityV1(activity,"g1-m02",now)).toEqual({ageMs:4000,stalledMs:0+(activity.wallMs-activity.progressMs)});
 expect(healActivityV1(activity,"g1-m09",now)).toBeNull();
 expect(healProgressingV1({ageMs:4000,stalledMs:60_000},limit)).toBe(true);
 expect(healProgressingV1({ageMs:4000,stalledMs:limit},limit)).toBe(false);
 expect(healProgressingV1({ageMs:limit,stalledMs:0},limit)).toBe(false);
 expect(healProgressingV1(null,limit)).toBe(false);
 const policy=healPolicyV1,row=(originId:string,progress:{ageMs:number;stalledMs:number}|null)=>({originId,attestAgeMs:null,clockAgeMs:null,activity:progress,reason:"no-roster-entry"});
 const plan=healDirectPlanV1({nowMs:now,self:"g1-server",budget:5,busy:[],history:{},healers:["g1-server"],unmeshed:[row("g1-m02",{ageMs:4000,stalledMs:60_000}),row("g1-m03",{ageMs:4000,stalledMs:limit+1}),row("g1-m04",null)]} as never,policy);
 expect(plan.map(step=>step.peer).sort()).toEqual(["g1-m03","g1-m04"]);
});

test("a boot fault of an origin younger than an hour raises a notice in both languages, an old or foreign one does not",()=>{
 const store=mkdtempSync(join(tmpdir(),"healer-fault-")),now=1_800_000_000_000,put=(name:string,body:object)=>{mkdirSync(join(store,"v1","origins",name),{recursive:true});writeFileSync(join(store,"v1","origins",name,"boot-fault.json"),JSON.stringify(body));};
 put("g1-m08",{version:1,originId:"g1-m08",count:4,reason:"exit 137 (the event loop was blocked for 121 s)",wallMs:now-120_000});
 put("g1-m09",{version:1,originId:"g1-m09",count:3,reason:"x",wallMs:now-7_200_000});
 put("g1-m10",{version:1,originId:"g1-m99",count:3,reason:"x",wallMs:now});
 const rows=healFaultsV1(store,now);
 expect(rows.map(row=>row.peer)).toEqual(["g1-m08"]);
 expect(rows[0]!.notice.en).toContain("4 times in a row");expect(rows[0]!.notice.de).toContain("4 Mal hintereinander");expect(rows[0]!.notice.en).toContain("blocked for 121 s");
 rmSync(store,{recursive:true,force:true});
});

test("a collect that stays below the floor is a failure that names the freed bytes and what blocks it",()=>{
 const text=healCollectBlockedV1({freedBytes:1_073_741_824,freeBeforeBytes:3_650_722_201,freeAfterBytes:4_724_464_025,floorBytes:25_769_803_776,blocked:[{name:"replica-state",bytes:21_474_836_480,reason:"census-only"},{name:"os-swap",bytes:3_221_225_472,reason:"census-only"}]});
 expect(text).toBe("freed 1.0 GiB, free 3.4 -> 4.4 GiB of floor 24.0 GiB; blocked by: replica-state 20.0 GiB (census-only), os-swap 3.0 GiB (census-only)");
 expect(healCollectBlockedV1({freedBytes:0,freeBeforeBytes:null,freeAfterBytes:null,floorBytes:1,blocked:[]})).toContain("nothing named");
});

test("a dry run plans without a lease, a mesh action, an audit file or a row in the store, a real round afterwards still acts",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m05");
 mkdirSync(origin,{recursive:true});writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:now-7_200_000,daemonDigest:""}));
 const calls:string[]=[];
 const call=async(input:{verb:string})=>{calls.push(input.verb);return input.verb==="status"?{status:0,answer:{ok:true,result:{version:1,platform:"linux",wallMs:now,uptimeSeconds:1,load:0,diskFreeBytes:null,bootVersion:null,replicaPid:null,stopped:[],zombies:[]}}}:{status:0,answer:{ok:true,result:{dry:true}}};};
 const input={storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),entry("g1-m05")],revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs:now};
 const dry=await healRoundV1({...input,dryRun:true});
 expect(dry.rows.map(row=>`${row.action} ${row.outcome}`)).toEqual(["restart-replica planned"]);
 expect(calls).toEqual(["status"]);
 expect(existsSync(healStorePathsV1(store).audit("g1-server"))).toBe(false);
 expect(existsSync(join(directory,"heal.jsonl"))).toBe(false);
 expect(existsSync(healStorePathsV1(store).lease("g1-m05"))).toBe(false);
 const real=await healRoundV1(input);
 expect(real.rows.map(row=>row.outcome)).toEqual(["started","done"]);
});

test("a failed collect-disk keeps a bounded bilingual reason and a summary of what was freed and what blocks the rest",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m07");
 mkdirSync(origin,{recursive:true});writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:now-10_000,daemonDigest:""}));
 const blocked=Array.from({length:9},(_,index)=>({name:`category-${index}`,bytes:1_073_741_824*(9-index),reason:"census-only"}));
 const call=async(input:{verb:string})=>input.verb==="status"?{status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:0,diskFreeBytes:1_073_741_824,bootVersion:1,replicaPid:1,stopped:[],zombies:[]}}}:{status:0,answer:{ok:true,result:{floorBytes:25_769_803_776,freeBeforeBytes:1_073_741_824,freeAfterBytes:1_073_741_824,freedBytes:0,reached:false,steps:[{tier:1,name:"run-logs",bytes:5,files:1},{tier:2,name:"entry-code",bytes:0,files:0}],blocked}}};
 const round=await healRoundV1({storeRoot:store,self:"g1-server",directory,roster:[entry("g1-server"),entry("g1-m07")],revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs:now});
 const failed=round.rows.find(row=>row.action==="collect-disk"&&row.outcome==="failed")!;
 expect(failed.detail.reason.en).toContain("blocked by: category-0");
 expect(failed.detail.reason.de).toContain("fehlgeschlagen");
 expect(failed.detail.reason.en.length).toBeLessThanOrEqual(400);
 expect(failed.detail.collect.blocked.length).toBe(4);
 expect(failed.detail.collect.steps).toEqual([{name:"run-logs",tier:1,bytes:5}]);
 expect(healCollectSummaryV1({}).blocked).toEqual([]);
});
