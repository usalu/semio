import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {heldReleaseCandidatesV1,heldReleaseEventsV1,heldReleaseExcludedV1,heldReleaseNoticeV1,heldReleasePolicyV1,heldReleaseReadRowsV1,heldReleaseRoundV1,heldReleaseSchemaV1,heldReleaseVerdictV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},heldReleaseSchemaV1).validate(value).length===0;

const setup=()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-held-release-"));scratch.push(root);
 const worktree=join(root,"tree"),storeRoot=join(root,"store");
 mkdirSync(join(worktree,".cache","f"),{recursive:true});mkdirSync(join(storeRoot,"v1","blobs"),{recursive:true});
 const held=join(worktree,".cache","f","held-stale.jsonl");writeFileSync(held,"");
 const blob=(text:string)=>{const digest=sha(text),dir=join(storeRoot,"v1","blobs",digest.slice(0,2));mkdirSync(dir,{recursive:true});writeFileSync(join(dir,digest),text);return digest;};
 const file=(path:string,text:string)=>{mkdirSync(join(worktree,path,".."),{recursive:true});writeFileSync(join(worktree,path),text);return sha(text);};
 const row=(origin:string,path:string,next:string,head:string|null,sequence:number,extra:object={})=>{const line={version:1,wallMs:Date.now(),origin,hlc:`${Date.now()}-${String(sequence).padStart(6,"0")}-${origin}`,path,operation:"put",sha256:next,base:null,head,reason:"publish-held",...extra};appendFileSync(held,`${JSON.stringify(line)}\n`);try{events.set(line.hlc,{reassert:false,executable:false,bytes:statSync(join(storeRoot,"v1","blobs",next.slice(0,2),next)).size});}catch{}return line.hlc;};
 const audited:any[]=[],events=new Map<string,any>(),input=(extra:object={})=>({events:(_store:string,_origin:string,hlcs:string[])=>new Map(hlcs.filter(hlc=>events.has(hlc)).map(hlc=>[hlc,events.get(hlc)])),worktree,storeRoot,self:"g1-server",roster:[{originId:"g1-m17"}],call:async()=>({status:1}),directory:"unused",audit:(entry:any)=>audited.push(entry),ignored:(paths:string[])=>new Set(paths.filter(path=>path.startsWith("ignored/"))),listing:async(origin:string,paths:string[])=>new Map(paths.map(path=>[path,sizes.get(`${origin}/${path}`)??-1])),...extra});
 const sizes=new Map<string,number>();
 return {worktree,storeRoot,held,blob,file,row,audited,input,sizes,events};
};

test("the fixture is valid against the schema and the verdict gives its expectation for every case",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.cases){const {expected,...input}=row;expect(heldReleaseVerdictV1(input),JSON.stringify(row)).toBe(expected);}
 expect(new Set(fixture.cases.map((row:any)=>row.expected))).toEqual(new Set(heldReleaseSchemaV1.definitions.Verdict.enum));
});

test("the independent Python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py"),"check"],{encoding:"utf8"});
 expect(run.stdout).toContain("mismatches 0");expect(run.status).toBe(0);
});

test("lock files, closed prefixes and unsafe paths are excluded, ordinary paths are not",()=>{
 for(const path of ["Cargo.lock","a/Cargo.lock","a/x.lock",".git/x",".cache/f/x","../x","/x","a//b","a\\b",""])expect(heldReleaseExcludedV1(path),path).toBe(true);
 for(const path of ["a/b.ts","a/.gitignore","a/locks/x.rs"])expect(heldReleaseExcludedV1(path),path).toBe(false);
});

test("the notices exist in both languages",()=>{
 for(const key of Object.keys(heldReleaseSchemaV1.definitions.Messages.const)){const notice=heldReleaseNoticeV1(key,{peer:"g1-m17",name:"x",bytes:1,error:"e",read:1,released:1,requested:1,deferred:0,skipped:0,pending:0});expect(notice.en).not.toMatch(/\{[a-z]+\}/u);expect(notice.de).not.toMatch(/\{[a-z]+\}/u);expect(notice.en).not.toBe(notice.de);}
});

test("candidates keep the newest row per origin and path and mark the older ones of other origins as superseded",()=>{
 const make=(origin:string,hlc:string)=>({origin,path:"p",hlc,sha256:"a".repeat(64),head:null,wallMs:1});
 const found=heldReleaseCandidatesV1([make("g1-m14","10-000000-g1-m14"),make("g1-m14","12-000000-g1-m14"),make("g1-m17","11-000000-g1-m17")]);
 expect(found.map(row=>[row.origin,row.hlc,row.superseded])).toEqual([["g1-m17","11-000000-g1-m17",true],["g1-m14","12-000000-g1-m14",false]]);
});

test("the cursor reads only whole new lines, starts a first run in the tail, restarts a replaced file and bounds the bytes per round",()=>{
 const t=setup(),now=Date.now(),old=sha("old"),next=sha("new");
 t.row("g1-m17","a/1.ts",next,old,1);t.row("g1-m17","a/2.ts",next,old,2);
 const first=heldReleaseReadRowsV1(t.held,undefined,now);
 expect(first.rows.map(row=>row.path)).toEqual(["a/1.ts","a/2.ts"]);expect(first.pending).toBe(0);
 appendFileSync(t.held,'{"version":1,"partial');
 expect(heldReleaseReadRowsV1(t.held,first.offset,now).rows).toEqual([]);
 appendFileSync(t.held,'"}\n');t.row("g1-m17","a/3.ts",next,old,3);
 const second=heldReleaseReadRowsV1(t.held,first.offset,now);
 expect(second.rows.map(row=>row.path)).toEqual(["a/3.ts"]);
 expect(heldReleaseReadRowsV1(t.held,second.offset,now).rows).toEqual([]);
 writeFileSync(t.held,"");t.row("g1-m17","a/9.ts",next,old,9);
 expect(heldReleaseReadRowsV1(t.held,second.offset,now).rows.map(row=>row.path)).toEqual(["a/9.ts"]);
 const bounded=heldReleaseReadRowsV1(t.held,0,now,{...heldReleasePolicyV1,maximumRowBytes:10});
 expect(bounded.rows).toEqual([]);expect(bounded.pending).toBeGreaterThan(0);
 expect(heldReleaseReadRowsV1(t.held,undefined,now+heldReleasePolicyV1.maximumAgeMilliseconds*2).rows).toEqual([]);
 expect(heldReleaseReadRowsV1(join(t.worktree,"missing"),undefined,now).rows).toEqual([]);
});

test("a round writes exactly the accepted contents atomically, audits them, keeps the mode, and a second round rewrites nothing",async()=>{
 const t=setup(),oldText="old",newText="new content",lockOld="lock old",lockNew="lock new";
 const head=t.file("src/a.ts",oldText),next=t.blob(newText);chmodSync(join(t.worktree,"src/a.ts"),0o755);
 const moved=t.file("src/moved.ts","moved by someone"),movedNext=t.blob("held moved"),lockHead=t.file("Cargo.lock",lockOld),lockBlob=t.blob(lockNew);
 const ignoredHead=t.file("ignored/x.ts","i"),ignoredNext=t.blob("held ignored"),changedHead=t.file("src/changed.ts","c"),changedNext=t.blob("held changed");
 const hlcA=t.row("g1-m17","src/a.ts",next,head,1);t.events.set(hlcA,{...t.events.get(hlcA),executable:true});t.row("g1-m17","src/moved.ts",movedNext,sha("stale head"),2);t.row("g1-m17","Cargo.lock",lockBlob,lockHead,3);t.row("g1-m17","ignored/x.ts",ignoredNext,ignoredHead,4);t.row("g1-m17","src/changed.ts",changedNext,changedHead,5);t.row("g1-m17","src/noblob.ts",sha("absent"),t.file("src/noblob.ts","n"),6);
 t.sizes.set("g1-m17/src/a.ts",newText.length);t.sizes.set("g1-m17/src/changed.ts",1);t.sizes.set("g1-m17/src/noblob.ts",6);
 const round=await heldReleaseRoundV1(t.input());
 expect(round.idle).toBe(false);expect(round.read).toBe(6);expect(round.released).toBe(1);
 expect(readFileSync(join(t.worktree,"src/a.ts"),"utf8")).toBe(newText);expect(statSync(join(t.worktree,"src/a.ts")).mode&0o777).toBe(0o755);
 for(const [path,text] of [["src/moved.ts","moved by someone"],["Cargo.lock",lockOld],["ignored/x.ts","i"],["src/changed.ts","c"],["src/noblob.ts","n"]])expect(readFileSync(join(t.worktree,path as string),"utf8"),path as string).toBe(text);
 expect(round.reasons).toEqual({"head-moved":1,excluded:1,ignored:1,"sender-changed":1,"no-blob":1});
 expect(t.audited.map(entry=>[entry.peer,entry.action,entry.outcome,entry.detail.path])).toEqual([["g1-m17","release-held","done","src/a.ts"]]);
 expect(t.audited[0].notice.en).toContain("a.ts");expect(t.audited[0].notice.de).toContain("a.ts");
 expect(moved).toBeString();expect(movedNext).toBeString();
 const before=statSync(join(t.worktree,"src/a.ts")),again=await heldReleaseRoundV1(t.input());
 expect(again.read).toBe(0);expect(again.released).toBe(0);expect(t.audited.length).toBe(1);
 const after=statSync(join(t.worktree,"src/a.ts"));expect(after.ino).toBe(before.ino);expect(after.mtimeMs).toBe(before.mtimeMs);
 t.row("g1-m17","src/a.ts",next,head,7);
 const replay=await heldReleaseRoundV1(t.input());
 expect(replay.read).toBe(1);expect(replay.released).toBe(0);expect(replay.reasons).toEqual({applied:1});expect(t.audited.length).toBe(1);
 expect(JSON.parse(readFileSync(join(t.worktree,heldReleasePolicyV1.stateFile),"utf8")).released).toEqual({"g1-m17":1});
});

test("a sender that cannot be asked defers its rows, the next round releases them, and the deferred rows survive in the cursor file",async()=>{
 const t=setup(),head=t.file("src/b.ts","b0"),next=t.blob("b1");
 t.row("g1-m17","src/b.ts",next,head,1);
 const silent=await heldReleaseRoundV1(t.input({listing:async()=>null}));
 expect(silent.released).toBe(0);expect(silent.deferred).toBe(1);expect(readFileSync(join(t.worktree,"src/b.ts"),"utf8")).toBe("b0");
 expect(JSON.parse(readFileSync(join(t.worktree,heldReleasePolicyV1.stateFile),"utf8")).deferred.length).toBe(1);
 t.sizes.set("g1-m17/src/b.ts",2);
 const retry=await heldReleaseRoundV1(t.input());
 expect(retry.read).toBe(0);expect(retry.released).toBe(1);expect(readFileSync(join(t.worktree,"src/b.ts"),"utf8")).toBe("b1");
 expect(JSON.parse(readFileSync(join(t.worktree,heldReleasePolicyV1.stateFile),"utf8")).deferred).toEqual([]);
});

test("a dry run changes nothing: no write, no cursor, no audit, and the real round after it releases the same",async()=>{
 const t=setup(),head=t.file("src/c.ts","c0"),next=t.blob("c1");
 t.row("g1-m17","src/c.ts",next,head,1);t.sizes.set("g1-m17/src/c.ts",2);
 const dry=await heldReleaseRoundV1(t.input({dryRun:true}));
 expect(dry.released).toBe(1);expect(dry.planned.map((row:any)=>row.path)).toEqual(["src/c.ts"]);expect(readFileSync(join(t.worktree,"src/c.ts"),"utf8")).toBe("c0");expect(t.audited).toEqual([]);expect(() => statSync(join(t.worktree,heldReleasePolicyV1.stateFile))).toThrow();
 const real=await heldReleaseRoundV1(t.input());
 expect(real.released).toBe(1);expect(readFileSync(join(t.worktree,"src/c.ts"),"utf8")).toBe("c1");
});

test("the work per round is bounded and a cancelled round writes nothing but keeps every row for later",async()=>{
 const t=setup(),policy={...heldReleasePolicyV1,maximumReleases:2};
 for(let index=0;index<5;index++){const head=t.file(`src/n${index}.ts`,`o${index}`),next=t.blob(`n${index}`);t.row("g1-m17",`src/n${index}.ts`,next,head,index+1);t.sizes.set(`g1-m17/src/n${index}.ts`,2);}
 const controller=new AbortController();controller.abort();
 const cancelled=await heldReleaseRoundV1(t.input({signal:controller.signal}));
 expect(cancelled.released).toBe(0);expect(cancelled.deferred).toBe(5);expect(t.audited).toEqual([]);
 const first=await heldReleaseRoundV1(t.input({policy}));
 expect(first.released).toBe(2);expect(first.deferred).toBe(3);
 const second=await heldReleaseRoundV1(t.input({policy}));
 expect(second.released).toBe(2);
 const third=await heldReleaseRoundV1(t.input({policy}));
 expect(third.released).toBe(1);expect(t.audited.length).toBe(5);
 for(let index=0;index<5;index++)expect(readFileSync(join(t.worktree,`src/n${index}.ts`),"utf8")).toBe(`n${index}`);
});

test("a machine that is no coordinator does nothing and a failing ignore check refuses everything",async()=>{
 const t=setup(),head=t.file("src/d.ts","d0"),next=t.blob("d1");
 t.row("g1-m17","src/d.ts",next,head,1);t.sizes.set("g1-m17/src/d.ts",2);
 expect(await heldReleaseRoundV1(t.input({self:"g1-m03"}))).toEqual({idle:true});
 const refused=await heldReleaseRoundV1(t.input({ignored:()=>{throw Error("git is gone");}}));
 expect(refused.released).toBe(0);expect(refused.reasons).toEqual({ignored:1});expect(readFileSync(join(t.worktree,"src/d.ts"),"utf8")).toBe("d0");
});

test("a newer put of another origin supersedes the older held one and a blob that does not match its hash is never written",async()=>{
 const t=setup(),head=t.file("src/e.ts","e0"),older=t.blob("e1"),newer=t.blob("e2");
 t.row("g1-m17","src/e.ts",older,head,1);t.row("g1-m14","src/e.ts",newer,head,2);
 t.sizes.set("g1-m17/src/e.ts",2);t.sizes.set("g1-m14/src/e.ts",2);
 const round=await heldReleaseRoundV1(t.input({roster:[{originId:"g1-m17"},{originId:"g1-m14"}]}));
 expect(round.reasons).toEqual({superseded:1});expect(readFileSync(join(t.worktree,"src/e.ts"),"utf8")).toBe("e2");
 const f=setup(),fhead=f.file("src/f.ts","f0"),good=f.blob("f1");
 writeFileSync(join(f.storeRoot,"v1","blobs",good.slice(0,2),good),"tampered");
 f.row("g1-m17","src/f.ts",good,fhead,1);f.sizes.set("g1-m17/src/f.ts",8);
 const failed=await heldReleaseRoundV1(f.input());
 expect(failed.released).toBe(0);expect(f.audited.map(entry=>entry.outcome)).toEqual(["failed"]);expect(readFileSync(join(f.worktree,"src/f.ts"),"utf8")).toBe("f0");
});

test("a re-assertion of older disk content and a put without a plain file event are never released, the executable bit follows the event",async()=>{
 const t=setup(),head=t.file("src/g.ts","g0"),older=t.blob("g-old"),other=t.file("src/h.ts","h0"),noEvent=t.blob("h1"),exec=t.file("src/i.sh","i0"),execNext=t.blob("i1");
 const hlc=t.row("g1-m17","src/g.ts",older,head,1);t.events.set(hlc,{...t.events.get(hlc),reassert:true});
 t.events.delete(t.row("g1-m17","src/h.ts",noEvent,other,2));
 const hlcI=t.row("g1-m17","src/i.sh",execNext,exec,3);t.events.set(hlcI,{...t.events.get(hlcI),executable:true});
 t.sizes.set("g1-m17/src/g.ts",5);t.sizes.set("g1-m17/src/h.ts",2);t.sizes.set("g1-m17/src/i.sh",2);
 const round=await heldReleaseRoundV1(t.input());
 expect(round.reasons).toEqual({reassert:1,"no-event":1});expect(round.released).toBe(1);
 expect(round.refused.map((item:any)=>[item.path,item.newer]).sort()).toEqual([["src/g.ts",head],["src/h.ts",other]]);
 expect(readFileSync(join(t.worktree,"src/g.ts"),"utf8")).toBe("g0");expect(readFileSync(join(t.worktree,"src/h.ts"),"utf8")).toBe("h0");
 expect(statSync(join(t.worktree,"src/i.sh")).mode&0o111).toBe(0o111);
});

test("the journal events are found by hlc in the segments of the origin: plain file puts only",()=>{
 const t=setup(),directory=join(t.storeRoot,"v1","origins","g1-m17","segments");mkdirSync(directory,{recursive:true});
 const line=(hlc:string,extra:object)=>JSON.stringify({version:1,hlc,operation:"put",path:"p",sha256:"a".repeat(64),bytes:7,executable:false,kind:"file",...extra});
 writeFileSync(join(directory,"000000000001.jsonl"),`${line("1-000000-g1-m17",{})}\n${line("2-000000-g1-m17",{reassert:true})}\n`);
 writeFileSync(join(directory,"000000000002.jsonl"),`${line("3-000000-g1-m17",{kind:"link"})}\n${line("4-000000-g1-m17",{executable:true})}\n{"torn`);
 const found=heldReleaseEventsV1(t.storeRoot,"g1-m17",["1-000000-g1-m17","2-000000-g1-m17","3-000000-g1-m17","4-000000-g1-m17","5-000000-g1-m17"]);
 expect([...found].sort()).toEqual([["1-000000-g1-m17",{reassert:false,executable:false,bytes:7}],["2-000000-g1-m17",{reassert:true,executable:false,bytes:7}],["4-000000-g1-m17",{reassert:false,executable:true,bytes:7}]]);
 expect(heldReleaseEventsV1(t.storeRoot,"g1-none",["1-000000-g1-m17"]).size).toBe(0);
});
