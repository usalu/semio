import {afterEach,expect,test} from "bun:test";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {heldReleasePolicyV1,heldReleaseSchemaV1} from "../🟨️.mjs";
import {authorityDirectoryV1,takeAuthorityRequestsV1} from "../../../../🏛️authority/🟨️.mjs";
import {healRebaselineOffendersV1,healAuditFileV1} from "../../🟨️.mjs";
import {heldRestoreBlindVerdictV1,heldRestoreHistoryV1,heldRestoreJournalV1,heldRestoreProofV1,heldRestoreRoundV1,heldRestoreVerdictV1} from "../↩️restore/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

const setup=()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-held-restore-"));scratch.push(root);
 const worktree=join(root,"tree"),storeRoot=join(root,"store");mkdirSync(worktree,{recursive:true});
 const blob=(text:string)=>{const digest=sha(text),dir=join(storeRoot,"v1","blobs",digest.slice(0,2));mkdirSync(dir,{recursive:true});writeFileSync(join(dir,digest),text);return digest;};
 const file=(path:string,text:string)=>{mkdirSync(join(worktree,path,".."),{recursive:true});writeFileSync(join(worktree,path),text);};
 let clock=Date.now()-100_000;
 const put=(origin:string,path:string,text:string,extra:object={})=>{
  const dir=join(storeRoot,"v1","origins",origin,"segments");mkdirSync(dir,{recursive:true});
  const hlc=`${clock++}-000000-${origin}`;appendFileSync(join(dir,"000000000001.jsonl"),`${JSON.stringify({version:1,hlc,operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,kind:"file",...extra})}\n`);return hlc;
 };
 const audited:any[]=[],input=(extra:object={})=>({worktree,storeRoot,self:"g1-server",audit:(entry:any)=>audited.push(entry),ignored:(paths:string[])=>new Set(paths.filter(path=>path.startsWith("ignored/"))),...extra});
 const regress=(path:string,older:string,newer:string,by="g1-m07",head="g1-m08")=>{file(path,older);put("g1-m03",path,older);put(head,path,newer,{base:sha(older)});blob(newer);return put(by,path,older,{reassert:true,base:sha(newer)});};
 return {worktree,storeRoot,blob,file,put,audited,input,regress};
};

test("the restore cases of the fixture are valid against the schema and the verdict gives every expectation",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},heldReleaseSchemaV1).validate(fixture)).toEqual([]);
 for(const row of fixture.restoreCases){const {expected,...input}=row;expect(heldRestoreVerdictV1(input),JSON.stringify(row)).toBe(expected);}
 expect(new Set(fixture.restoreCases.map((row:any)=>row.expected))).toEqual(new Set(heldReleaseSchemaV1.definitions.RestoreVerdict.enum));
});

test("the blind cases of the fixture are valid against the schema and the blind verdict gives every expectation",()=>{
 for(const row of fixture.blindCases){const {expected,...input}=row;expect(heldRestoreBlindVerdictV1(input),JSON.stringify(row)).toBe(expected);}
 expect(new Set(fixture.blindCases.map((row:any)=>row.expected))).toEqual(new Set(heldReleaseSchemaV1.definitions.BlindVerdict.enum));
});

test("the proof reads the newest event, the newer put of another origin and the older put from the journal",()=>{
 const event={origin:"g1-m07",path:"p",hlc:"30-000000-g1-m07",sha256:"a".repeat(64),newer:"b".repeat(64)};
 const row=(hlc:string,origin:string,sha256:string,operation="put")=>({hlc,origin,sha256,operation});
 const entries=[row("10-000000-g1-m03",".","a".repeat(64)),row("20-000000-g1-m08","g1-m08","b".repeat(64)),row("30-000000-g1-m07","g1-m07","a".repeat(64))].map((entry,index)=>index===0?{...entry,origin:"g1-m03"}:entry);
 expect(heldRestoreProofV1(event,entries)).toEqual({latest:true,newerPut:"ok",older:"ok"});
 expect(heldRestoreProofV1(event,[...entries,row("40-000000-g1-m02","g1-m02","c".repeat(64))]).latest).toBe(false);
 expect(heldRestoreProofV1(event,[...entries,row("40-000000-g1-m02","g1-m02","","delete")]).latest).toBe(false);
 expect(heldRestoreProofV1(event,entries.slice(1)).older).toBe("missing");
 expect(heldRestoreProofV1(event,[entries[0],row("20-000000-g1-m07","g1-m07","b".repeat(64)),entries[2]]).newerPut).toBe("missing");
 expect(heldRestoreProofV1(event,entries,"g1-m08").newerPut).toBe("coordinator");
 expect(heldRestoreProofV1(event,undefined)).toEqual({latest:true,newerPut:"missing",older:"missing"});
});

test("the journal cursor reads only new whole reassert events per origin, and a first run starts a bounded number of segments before the newest",()=>{
 const t=setup(),now=Date.now();
 t.regress("a/1.ts","old1","new1");
 const first=heldRestoreJournalV1(t.storeRoot,undefined,now);
 expect(first.events.map(event=>[event.origin,event.path,event.newer===sha("new1")])).toEqual([["g1-m07","a/1.ts",true]]);
 expect(heldRestoreJournalV1(t.storeRoot,first.cursors,now).events).toEqual([]);
 const dir=join(t.storeRoot,"v1","origins","g1-m07","segments");appendFileSync(join(dir,"000000000001.jsonl"),'{"version":1,"hlc":"1-0","reassert":true');
 expect(heldRestoreJournalV1(t.storeRoot,first.cursors,now).events).toEqual([]);
 appendFileSync(join(dir,"000000000001.jsonl"),'}\n');t.regress("a/2.ts","old2","new2");
 expect(heldRestoreJournalV1(t.storeRoot,first.cursors,now).events.map(event=>event.path)).toEqual(["a/2.ts"]);
 writeFileSync(join(dir,"000000000002.jsonl"),`${JSON.stringify({version:1,hlc:`${Date.now()}-000000-g1-m07`,operation:"put",path:"a/3.ts",sha256:"c".repeat(64),bytes:1,kind:"file",reassert:true,base:"d".repeat(64)})}\n`);
 expect(heldRestoreJournalV1(t.storeRoot,first.cursors,now).events.map(event=>event.path)).toEqual(["a/2.ts","a/3.ts"]);
 expect(heldRestoreJournalV1(t.storeRoot,undefined,now+heldReleasePolicyV1.republishAgeMilliseconds*2).events).toEqual([]);
 expect(heldRestoreJournalV1(t.storeRoot,undefined,now,{...heldReleasePolicyV1,maximumJournalBytes:10}).pending).toBeGreaterThan(0);
 expect(heldRestoreHistoryV1(t.storeRoot,["a/1.ts"]).get("a/1.ts")?.length).toBe(3);
});

test("a regression is restored atomically from the blob, audited per stale origin, and a second round rewrites nothing",async()=>{
 const t=setup();
 t.regress("src/a.ts","old a","new a");t.regress("src/b.ts","old b","new b","g1-m17");
 t.regress("Cargo.lock","old lock","new lock");t.regress("ignored/x.ts","old i","new i");
 t.regress("src/moved.ts","old m","new m");t.file("src/moved.ts","someone edited");
 t.regress("src/later.ts","old l","new l");t.put("g1-m02","src/later.ts","even newer",{base:sha("old l")});
 const round=await heldRestoreRoundV1(t.input());
 expect(round.idle).toBe(false);expect(round.read).toBe(6);expect(round.released).toBe(2);
 expect(round.reasons).toEqual({excluded:1,ignored:1,moved:1,superseded:1});
 expect(readFileSync(join(t.worktree,"src/a.ts"),"utf8")).toBe("new a");expect(readFileSync(join(t.worktree,"src/b.ts"),"utf8")).toBe("new b");
 expect(readFileSync(join(t.worktree,"Cargo.lock"),"utf8")).toBe("old lock");expect(readFileSync(join(t.worktree,"src/moved.ts"),"utf8")).toBe("someone edited");expect(readFileSync(join(t.worktree,"src/later.ts"),"utf8")).toBe("old l");
 expect(t.audited.map(entry=>[entry.peer,entry.action,entry.outcome,entry.detail.path]).sort()).toEqual([["g1-m07","restore-reasserted","done","src/a.ts"],["g1-m17","restore-reasserted","done","src/b.ts"]]);
 expect(t.audited[0].notice.en).toContain("a.ts");expect(t.audited[0].notice.de).toContain("a.ts");
 const before=statSync(join(t.worktree,"src/a.ts")),again=await heldRestoreRoundV1(t.input());
 expect(again.read).toBe(0);expect(again.released).toBe(0);expect(t.audited.length).toBe(2);
 expect(statSync(join(t.worktree,"src/a.ts")).ino).toBe(before.ino);expect(statSync(join(t.worktree,"src/a.ts")).mtimeMs).toBe(before.mtimeMs);
 expect(JSON.parse(readFileSync(join(t.worktree,heldReleasePolicyV1.restoreStateFile),"utf8")).restored).toEqual({"g1-m07":1,"g1-m17":1});
});

test("a dry run changes nothing, a cancelled round keeps every event, the work per round is bounded and a non coordinator does nothing",async()=>{
 const t=setup(),policy={...heldReleasePolicyV1,maximumRestores:2};
 for(let index=0;index<5;index++)t.regress(`src/n${index}.ts`,`o${index}`,`n${index}`);
 const dry=await heldRestoreRoundV1(t.input({dryRun:true}));
 expect(dry.released).toBe(5);expect(t.audited).toEqual([]);expect(readFileSync(join(t.worktree,"src/n0.ts"),"utf8")).toBe("o0");expect(() => statSync(join(t.worktree,heldReleasePolicyV1.restoreStateFile))).toThrow();
 expect(await heldRestoreRoundV1(t.input({self:"g1-m03"}))).toEqual({idle:true});
 const controller=new AbortController();controller.abort();
 const cancelled=await heldRestoreRoundV1(t.input({signal:controller.signal}));
 expect(cancelled.released).toBe(0);expect(cancelled.deferred).toBe(5);expect(t.audited).toEqual([]);
 expect((await heldRestoreRoundV1(t.input({policy}))).released).toBe(2);
 expect((await heldRestoreRoundV1(t.input({policy}))).released).toBe(2);
 expect((await heldRestoreRoundV1(t.input({policy}))).released).toBe(1);
 expect(t.audited.length).toBe(5);
 for(let index=0;index<5;index++)expect(readFileSync(join(t.worktree,`src/n${index}.ts`),"utf8")).toBe(`n${index}`);
});

test("a tampered blob is never written and a failing ignore check refuses everything",async()=>{
 const t=setup();t.regress("src/t.ts","old t","new t");
 const digest=sha("new t");writeFileSync(join(t.storeRoot,"v1","blobs",digest.slice(0,2),digest),"tampered");
 const failed=await heldRestoreRoundV1(t.input());
 expect(failed.released).toBe(0);expect(t.audited.map(entry=>entry.outcome)).toEqual(["failed"]);expect(readFileSync(join(t.worktree,"src/t.ts"),"utf8")).toBe("old t");
 const u=setup();u.regress("src/u.ts","old u","new u");
 const refused=await heldRestoreRoundV1(u.input({ignored:()=>{throw Error("git is gone");}}));
 expect(refused.released).toBe(0);expect(refused.reasons).toEqual({ignored:1});
});

test("a newer head that the coordinator itself put is a possibly intended revert and is never undone",async()=>{
 const t=setup();t.regress("src/k.ts","old k","new k","g1-m07","g1-server");
 const round=await heldRestoreRoundV1(t.input());
 expect(round.released).toBe(0);expect(round.reasons).toEqual({intended:1});expect(readFileSync(join(t.worktree,"src/k.ts"),"utf8")).toBe("old k");
});

test("an origin with at least the declared number of restored files inside the window is an offender and stays one while the log holds them",async()=>{
 const t=setup(),policy={...heldReleasePolicyV1,rebaselineAfterRegressions:3};
 for(let index=0;index<2;index++)t.regress(`src/r${index}.ts`,`o${index}`,`n${index}`);
 t.regress("src/s0.ts","so","sn","g1-m17");
 expect((await heldRestoreRoundV1(t.input({policy}))).offenders).toEqual([]);
 t.regress("src/r2.ts","o2","n2");
 const round=await heldRestoreRoundV1(t.input({policy}));
 expect(round.offenders).toEqual([{origin:"g1-m07",count:3}]);
 expect((await heldRestoreRoundV1(t.input({policy}))).offenders).toEqual([{origin:"g1-m07",count:3}]);
 expect((await heldRestoreRoundV1(t.input({policy,nowMs:Date.now()+policy.rebaselineWindowMilliseconds+1000}))).offenders).toEqual([]);
});

test("the healer orders one receive-only rebaseline of an offender under its lease, audited, honouring the cool-down, the roster and a dry run",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-held-rebase-"));scratch.push(root);
 const storeRoot=join(root,"store"),directory=join(root,"mesh");mkdirSync(directory,{recursive:true});
 const calls:any[]=[],call=async(order:any)=>{calls.push([order.peer.originId,order.verb]);return {status:0,answer:{ok:true,result:{restarted:true}}};};
 const base={storeRoot,self:"g1-server",directory,call,roster:[{originId:"g1-m07"},{originId:"g1-m17"}],offenders:[{origin:"g1-server",count:99},{origin:"g1-m99",count:50},{origin:"g1-m07",count:30},{origin:"g1-m17",count:25}],settleMs:1};
 const dry=await healRebaselineOffendersV1({...base,dryRun:true});
 expect(dry.map(row=>[row.peer,row.outcome])).toEqual([["g1-m07","planned"]]);expect(calls).toEqual([]);
 const rows=await healRebaselineOffendersV1(base);
 expect(rows.map(row=>[row.peer,row.action,row.outcome])).toEqual([["g1-m07","rebaseline","started"],["g1-m07","rebaseline","done"]]);
 expect(rows[0].notice.en).toContain("30");expect(rows[0].notice.de).toContain("30");expect(calls).toEqual([["g1-m07","rebaseline"]]);
 const again=await healRebaselineOffendersV1(base);
 expect(again.map(row=>[row.peer,row.outcome])).toEqual([["g1-m17","started"],["g1-m17","done"]]);
 expect(await healRebaselineOffendersV1(base)).toEqual([]);
 healAuditFileV1(storeRoot,"g1-server-held",{version:1});
 expect(readFileSync(join(storeRoot,"v1","fleet","heal","audit","g1-server-held.jsonl"),"utf8")).toBe('{"version":1}\n');
});

const converged=(t:ReturnType<typeof setup>,path:string,stale:string,authoritative:string,by="g1-m07",head="g1-m08")=>{t.file(path,stale);t.put("g1-m03",path,stale);t.put(head,path,authoritative,{base:sha(stale)});t.blob(authoritative);const hlc=t.put(by,path,stale,{reassert:true,base:sha(authoritative)});t.file(path,authoritative);return hlc;};

test("a stale reassert that the peers applied while the coordinator kept its file is answered with one authority republish request and never rewrites the file",async()=>{
 const t=setup();
 const hlc=converged(t,"src/a.ts","stale a","authoritative a");
 const before=statSync(join(t.worktree,"src/a.ts"));
 const round=await heldRestoreRoundV1(t.input());
 expect(round.idle).toBe(false);expect(round.requested).toBe(1);expect(round.released).toBe(0);expect(round.skipped).toBe(0);
 expect(t.audited.map(entry=>[entry.peer,entry.action,entry.outcome,entry.detail.path]))?.toEqual([["g1-m07","restore-reasserted","requested","src/a.ts"]]);
 expect(t.audited[0].notice.en).toContain("a.ts");expect(t.audited[0].notice.de).toContain("a.ts");
 expect(readFileSync(join(t.worktree,"src/a.ts"),"utf8")).toBe("authoritative a");expect(statSync(join(t.worktree,"src/a.ts")).ino).toBe(before.ino);expect(statSync(join(t.worktree,"src/a.ts")).mtimeMs).toBe(before.mtimeMs);
 const taken=takeAuthorityRequestsV1(t.worktree,Date.now());
 expect(taken.map(({atMs,...row})=>row)).toEqual([{version:1,path:"src/a.ts",sha256:sha("authoritative a"),base:sha("stale a"),hlc,origin:"g1-m07"}]);
 const again=await heldRestoreRoundV1(t.input());
 expect(again.read).toBe(0);expect(again.requested).toBe(0);expect(existsSync(authorityDirectoryV1(t.worktree))?takeAuthorityRequestsV1(t.worktree,Date.now()+10_000):[]).toEqual([]);
});

test("a stale event that is no longer the newest of its path, a local unpublished edit and a dry run write no request",async()=>{
 const t=setup();
 converged(t,"src/later.ts","stale l","auth l");t.put("g1-m02","src/later.ts","even newer",{base:sha("auth l")});
 converged(t,"src/edit.ts","stale e","auth e");t.file("src/edit.ts","local unpublished edit");
 converged(t,"src/dry.ts","stale d","auth d");
 const dry=await heldRestoreRoundV1(t.input({dryRun:true}));
 expect(dry.requested).toBe(1);expect(t.audited).toEqual([]);expect(dry.rows.map((row:any)=>[row.outcome,row.detail.path])).toEqual([["planned","src/dry.ts"]]);
 expect(existsSync(authorityDirectoryV1(t.worktree))).toBe(false);
 const round=await heldRestoreRoundV1(t.input());
 expect(round.requested).toBe(1);expect(round.reasons).toEqual({restored:1,moved:1});
 expect(takeAuthorityRequestsV1(t.worktree,Date.now()).map(row=>row.path)).toEqual(["src/dry.ts"]);
});

test("the requests are rate limited per round and by the pending backlog, deferred events survive and a cancelled round writes nothing",async()=>{
 const t=setup(),policy={...heldReleasePolicyV1,maximumRepublishes:2,maximumRepublishPending:3};
 for(let index=0;index<5;index++)converged(t,`src/n${index}.ts`,`s${index}`,`a${index}`);
 const controller=new AbortController();controller.abort();
 const cancelled=await heldRestoreRoundV1(t.input({signal:controller.signal,policy}));
 expect(cancelled.requested).toBe(0);expect(cancelled.deferred).toBe(5);expect(existsSync(authorityDirectoryV1(t.worktree))).toBe(false);
 const first=await heldRestoreRoundV1(t.input({policy}));
 expect(first.requested).toBe(2);expect(first.deferred).toBe(3);
 const second=await heldRestoreRoundV1(t.input({policy}));
 expect(second.requested).toBe(1);expect(second.deferred).toBe(2);
 const drained=takeAuthorityRequestsV1(t.worktree,Date.now(),10);
 expect(drained.length).toBe(3);
 const third=await heldRestoreRoundV1(t.input({policy}));
 expect(third.requested).toBe(2);expect(third.deferred).toBe(0);
 expect(takeAuthorityRequestsV1(t.worktree,Date.now()+10_000,10).map(row=>row.path).sort()).toEqual(["src/n3.ts","src/n4.ts"]);
});

test("a held put that stays refused is answered with a republish too, through the refused rows of the held release, unless a newer event exists",async()=>{
 const t=setup();
 t.file("src/h.ts","coordinator content");t.blob("held stale");
 const hlc=t.put("g1-m17","src/h.ts","held stale",{base:sha("coordinator content")});
 const round=await heldRestoreRoundV1(t.input({refused:[{origin:"g1-m17",path:"src/h.ts",hlc,sha256:sha("held stale"),newer:sha("coordinator content")}]}));
 expect(round.requested).toBe(1);expect(round.read).toBe(1);
 expect(takeAuthorityRequestsV1(t.worktree,Date.now()).map(({atMs,...row})=>row)).toEqual([{version:1,path:"src/h.ts",sha256:sha("coordinator content"),base:sha("held stale"),hlc,origin:"g1-m17"}]);
 t.file("src/k.ts","kept");const old=t.put("g1-m17","src/k.ts","held k",{base:sha("kept")});t.put("g1-m08","src/k.ts","kept");
 const superseded=await heldRestoreRoundV1(t.input({refused:[{origin:"g1-m17",path:"src/k.ts",hlc:old,sha256:sha("held k"),newer:sha("kept")}]}));
 expect(superseded.requested).toBe(0);expect(superseded.reasons).toEqual({restored:1});
});

const blindRegression=(t:ReturnType<typeof setup>,path:string,stale:string,authoritative:string,by="g1-m04",head="g1-server")=>{t.put("g1-m08",path,stale);t.put(head,path,authoritative,{base:sha(stale)});t.blob(authoritative);t.file(path,authoritative);return t.put(by,path,stale,{base:null});};

test("a blind put of old content over the coordinator content that peers applied is answered with one authority republish request (g1-m04 2026-12-19)",async()=>{
 const t=setup(),hlc=blindRegression(t,"src/blind.ts","stale blind","authoritative blind");
 const fresh=heldRestoreJournalV1(t.storeRoot,undefined,Date.now());
 expect(fresh.events.filter((event:any)=>event.blind===true).map((event:any)=>[event.origin,event.path,event.newer])).toEqual([["g1-m04","src/blind.ts",null]]);
 const before=statSync(join(t.worktree,"src/blind.ts"));
 const round=await heldRestoreRoundV1(t.input());
 expect(round.requested).toBe(1);expect(round.released).toBe(0);
 expect(readFileSync(join(t.worktree,"src/blind.ts"),"utf8")).toBe("authoritative blind");expect(statSync(join(t.worktree,"src/blind.ts")).ino).toBe(before.ino);
 expect(takeAuthorityRequestsV1(t.worktree,Date.now()).map(({atMs,...row})=>row)).toEqual([{version:1,path:"src/blind.ts",sha256:sha("authoritative blind"),base:sha("stale blind"),hlc,origin:"g1-m04"}]);
});

test("a blind put that is no regression writes no request: a first put, new content, an applied put, a newer event, an ignored path, a local edit and a lock file",async()=>{
 const t=setup();
 t.file("src/first.ts","first");t.put("g1-m04","src/first.ts","first",{base:null});
 t.file("src/new.ts","coordinator");t.put("g1-server","src/new.ts","coordinator",{base:null});t.put("g1-m04","src/new.ts","brand new work",{base:null});
 t.file("src/applied.ts","same");t.put("g1-m04","src/applied.ts","same",{base:null});
 blindRegression(t,"src/later.ts","stale l","auth l");t.put("g1-m02","src/later.ts","even newer",{base:sha("auth l")});
 blindRegression(t,"ignored/x.ts","stale i","auth i");
 blindRegression(t,"src/edit.ts","stale e","auth e");t.file("src/edit.ts","local unpublished edit");
 blindRegression(t,"Cargo.lock","stale c","auth c");
 const round=await heldRestoreRoundV1(t.input());
 expect(round.requested).toBe(0);expect(round.reasons).toEqual({superseded:1,"no-newer":1,"not-older":1});
 expect(existsSync(authorityDirectoryV1(t.worktree))).toBe(false);
});

test("the blind checks of a round are bounded and the overflow is carried to the next round",async()=>{
 const t=setup(),policy={...heldReleasePolicyV1,maximumBlindChecks:2};
 for(let index=0;index<5;index++)blindRegression(t,`src/b${index}.ts`,`s${index}`,`a${index}`);
 const first=await heldRestoreRoundV1(t.input({policy}));
 expect(first.requested).toBeLessThanOrEqual(2);
 let total=first.requested;
 for(let round=0;round<4;round++)total+=(await heldRestoreRoundV1(t.input({policy}))).requested;
 expect(total).toBe(5);
 expect(takeAuthorityRequestsV1(t.worktree,Date.now()+10_000,10).map(row=>row.path).sort()).toEqual([0,1,2,3,4].map(index=>`src/b${index}.ts`));
});
