import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotTestRepoV1} from "../../🧪️tests/🚪️gate/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotCaptureV1,snapshotDueV1,snapshotRunV1,snapshotSeedV1,readSnapshotPolicyV1,validateSnapshotDocumentV1} from "../../🟦️.ts";
import {frozenDecisionV1,frozenVerdictV1,snapshotLedgerAppendV1,snapshotCutV1,snapshotJudgeV1,snapshotLedgerSummaryV1,snapshotReadUsedV1,snapshotRecordUsedV1,snapshotWatchV1} from "../🟦️.ts";
import {snapshotUsedOfOperationV1} from "../📋️used/🟦️.ts";
import {typecheckCompileV1,typecheckSplitFileListV1} from "../../../🔬️typecheck/🟦️.ts";
import {USED_RECORD_ENVIRONMENT_V1,depInfoFilesOfV1,depInfoSourcesV1,recordDepInfoUsedV1,recordUsedAbsoluteV1,usedRelativeV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {snapshotTextV1} from "../../📖️texts/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-frozen-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const reference=(args:string[],input?:string)=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",...args],{input,encoding:"utf8"});
 if(result.status!==0)throw Error(result.stderr||result.error?.message||"Snapshot reference failed");
 return result.stdout;
};
const sha=(text:string)=>reference(["-c","import hashlib,sys;print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())"],text).trim();
const oracle=()=>JSON.parse(reference([join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]));
const map=(row:Record<string,string|null>)=>new Map(Object.entries(row));

test("the decision and verdict tables equal an independent Python implementation and the declared expectations",()=>{
 const other=oracle(),decisions=fixture.decisions as unknown as readonly {frozen:string;after:string|null;live:string|null;expect:string}[],verdicts=fixture.verdicts as unknown as readonly {frozen:Record<string,string|null>;live:Record<string,string|null>;adopted:Record<string,string>;expect:{kind:string;changed:string[]}}[];
 expect(decisions.map(row=>frozenDecisionV1(row.frozen,row.after,row.live))).toEqual(decisions.map(row=>row.expect) as never);
 expect(other.decisions).toEqual(decisions.map(row=>row.expect) as never);
 const mine=verdicts.map(row=>{const verdict=frozenVerdictV1(map(row.frozen),map(row.live),new Map(Object.entries(row.adopted)));return {kind:verdict.kind,changed:verdict.changed};});
 expect(mine).toEqual(verdicts.map(row=>row.expect) as never);
 expect(other.verdicts).toEqual(mine);
});

test("the policy, the receipt tool pin, the used record and a ledger row hold under the closed schema; unknown keys are refused",()=>{
 readSnapshotPolicyV1();
 expect(validateSnapshotDocumentV1("Used",{version:1,paths:["a/b.ts"]})).toEqual([]);
 expect(validateSnapshotDocumentV1("Used",{version:1,paths:["a\\b.ts"]}).length).toBeGreaterThan(0);
 expect(validateSnapshotDocumentV1("Used",{version:1,paths:[],extra:1}).length).toBeGreaterThan(0);
 expect(validateSnapshotDocumentV1("LedgerRow",{version:1,atMs:1,command:"cargo",digest:"sha256:"+"a".repeat(64),verdict:"void",used:2,changed:1,adopted:0,conflicts:0,seconds:1.5}).length).toBe(0);
 expect(validateSnapshotDocumentV1("LedgerRow",{version:1,atMs:1,command:"cargo",digest:"x",verdict:"maybe",used:2,changed:1,adopted:0,conflicts:0,seconds:1.5}).length).toBeGreaterThan(0);
});

test("unset, the commands of root mode run frozen and the others report their digest; digest, on and off keep their meaning",()=>{
 expect(snapshotDueV1(["cargo","--","check"],{})).toBe("root");
 expect(snapshotDueV1(["test-file","a.ts"],{})).toBe("root");
 expect(snapshotDueV1(["typecheck"],{})).toBe("root");
 expect(snapshotDueV1(["run","p:build"],{})).toBe("digest");
 expect(snapshotDueV1(["cargo"],{SEMIO_SOURCE_SNAPSHOT_MODE:"digest"})).toBe("digest");
 expect(snapshotDueV1(["cargo"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBe("root");
 expect(snapshotDueV1(["cargo"],{SEMIO_SOURCE_SNAPSHOT_MODE:"off"})).toBeUndefined();
 expect(snapshotDueV1(["cargo"],{SEMIO_SOURCE_SNAPSHOT:"sha256:x"})).toBeUndefined();
});

test("the record of used files merges, sorts and is only written inside a snapshot run",scratch(directory=>{
 const file=join(directory,"used.json");
 expect(snapshotRecordUsedV1({},["a"])).toBe(false);
 expect(snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:file},["b/x.ts","a.ts"])).toBe(true);
 expect(snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:file},["a.ts","c.ts"])).toBe(true);
 expect(snapshotReadUsedV1(file)).toEqual(["a.ts","b/x.ts","c.ts"]);
 writeFileSync(join(file,"crashed.tmp"),"{");
 expect(snapshotReadUsedV1(file)).toBeUndefined();
 rmSync(join(file,"crashed.tmp"));
 writeFileSync(join(file,"broken.json"),"{not json");
 expect(snapshotReadUsedV1(file)).toBeUndefined();
}));

test("overlapping frozen source producers preserve every committed path",scratch(directory=>{
 const file=join(directory,"used"),environment={SEMIO_SOURCE_SNAPSHOT_USED:file},row=fixture.concurrentReceipts;
 function* input(){
  yield row.outer;
  const worker=spawnSync(process.execPath,["-e",`import {recordUsedV1} from ${JSON.stringify(import.meta.resolve("../../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts"))};recordUsedV1(process.env,${JSON.stringify([row.inner])});`],{env:{...process.env,...environment},encoding:"utf8"});
  expect(worker.status,worker.stderr).toBe(0);
 }
 snapshotRecordUsedV1(environment,input());
 const query="import json,sqlite3,sys; print(json.dumps([r[0] for r in sqlite3.connect(':memory:').execute('select ? as path union select ? order by path',sys.argv[1:])]))";
 const oracle=spawnSync("python3",["-I","-c",query,row.outer,row.inner],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(row.expected);
 expect(snapshotReadUsedV1(file)).toEqual(row.expected);
}));

test("the ledger counts valid, void and unknown runs per command, drops invalid rows and is cut to the newest rows",scratch(directory=>{
 const file=join(directory,"voids.jsonl"),digest="sha256:"+"b".repeat(64),row=(command:string,verdict:"valid"|"void",extra:Record<string,unknown>={})=>({version:1 as const,atMs:1,command,digest,verdict,used:1,changed:verdict==="void"?1:0,adopted:0,conflicts:0,seconds:1,...extra});
 snapshotLedgerAppendV1(file,row("cargo","void",{adopted:1}));snapshotLedgerAppendV1(file,row("cargo","valid"));snapshotLedgerAppendV1(file,row("test-file","valid",{conflicts:2}));
 snapshotLedgerAppendV1(file,{...row("cargo","valid"),verdict:"bogus" as never});
 expect(snapshotLedgerSummaryV1(file)).toEqual({runs:3,valid:2,void:1,adopted:1,conflicts:2,byCommand:{cargo:{runs:2,void:1},"test-file":{runs:1,void:0}}});
 for(let index=0;index<4010;index++)snapshotLedgerAppendV1(file,row("cargo","valid",{atMs:index}));
 expect(readFileSync(file,"utf8").split("\n").filter(Boolean).length).toBeLessThanOrEqual(4000);
 expect(snapshotLedgerSummaryV1(join(directory,"none.jsonl")).runs).toBe(0);
}));

const entry=`import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root=process.env.SEMIO_WORKSPACE_ROOT,probe=JSON.parse(process.env.PROBE);
const lock=join(root,"Cargo.lock");
writeFileSync(lock,"# lock v2 written by the command\\n");
if(probe.used!==null){mkdirSync(process.env.SEMIO_SOURCE_SNAPSHOT_USED,{recursive:true});writeFileSync(join(process.env.SEMIO_SOURCE_SNAPSHOT_USED,"probe.json"),JSON.stringify({version:1,paths:probe.used}));}
writeFileSync(probe.ready,"1");
for(let index=0;index<500&&!existsSync(probe.go);index++)await new Promise(done=>setTimeout(done,10));
writeFileSync(probe.seen,JSON.stringify({entry:process.argv[1],source:readFileSync(process.argv[1],"utf8").length,x:readFileSync(join(root,"🧰️framework/a/x.ts"),"utf8"),tool:JSON.parse(readFileSync(process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT,"utf8")).tool,root}));
`;
const tree=(directory:string)=>{
 const root=join(directory,"live");
 write(root,"🧰️framework/a/x.ts","export const x=1;\n");
 write(root,"🧰️framework/a/y.ts","export const y=2;\n");
 write(root,"✏️s/Cargo.toml","[workspace]\n");
 write(root,"Cargo.lock","# lock v1\n");
 write(root,"🧰️framework/a/x.test.ts","import {y} from \"./y.ts\";\nexport const t=y;\n");
 write(root,"🧰️framework/b/z.ts","export const z=3;\n");
 write(root,"package.json","{}");
 write(root,"repo.mjs",entry);
 return root;
};
const run=async(directory:string,used:readonly string[]|null,peer:(root:string)=>void,operation:readonly string[]=["cargo"],args:readonly string[]=["cargo","--","check"])=>{
 const root=tree(directory),probe={ready:join(directory,"ready"),go:join(directory,"go"),seen:join(directory,"seen.json"),used},lines:string[]=[];
 const environment={...process.env,PROBE:JSON.stringify(probe)} as NodeJS.ProcessEnv;
 delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_LANGUAGE;delete environment.SEMIO_SOURCE_SNAPSHOT_MODE;
 const timer=setInterval(()=>{if(existsSync(probe.ready)){clearInterval(timer);peer(root);writeFileSync(probe.go,"1");}},10);
 const base=join(directory,"base"),outcome=await snapshotRunV1({root,cwd:root,operation,mode:"root",entry:join(root,"repo.mjs"),arguments:args,environment,lane:"h332"},{repoCommand:snapshotTestRepoV1,base,heavyMembers:[],link:async()=>{},sleep:async()=>{},notice:line=>lines.push(line)});
 clearInterval(timer);
 return {root,base,lines,outcome,seen:existsSync(probe.seen)?JSON.parse(readFileSync(probe.seen,"utf8")):undefined};
};

test("the lock file the command rewrote goes back to the live tree and is no outside edit; an edit to an unused file leaves the result valid; the snapshot stays at its digest",scratch(async directory=>{
 const {root,base,lines,outcome,seen}=await run(directory,["Cargo.lock","🧰️framework/a/y.ts"],live=>write(live,"🧰️framework/a/x.ts","export const x=EDITED;\n"));
 expect(outcome.kind).toBe("spawned");
 expect(read(root,"Cargo.lock")).toBe("# lock v2 written by the command\n");
 expect(read(root,"🧰️framework/a/x.ts")).toBe("export const x=EDITED;\n");
 expect(seen.x).toBe("export const x=1;\n");
 if(outcome.kind!=="spawned")return;
 expect(readFileSync(join(outcome.receipt.snapshotRoot,"Cargo.lock"),"utf8")).toBe("# lock v1\n");
 expect(lines.some(line=>line.includes("written back to the live tree"))&&lines.some(line=>line.includes("zurückgeschrieben"))).toBe(true);
 expect(lines.some(line=>line.includes("2 files this command used are unchanged"))&&lines.some(line=>line.includes("Die 2 Dateien"))).toBe(true);
 const summary=snapshotLedgerSummaryV1(join(base,"voids.jsonl"));
 expect(summary).toEqual({runs:1,valid:1,void:0,adopted:1,conflicts:0,byCommand:{cargo:{runs:1,void:0}}});
 expect(existsSync(join(base,"h332.frozen"))).toBe(false);
}));

test("an edit to a file the command used voids the result and names it, in both languages, and the exit code stays the command's",scratch(async directory=>{
 const {base,lines,outcome}=await run(directory,["🧰️framework/a/x.ts"],live=>write(live,"🧰️framework/a/x.ts","export const x=EDITED;\n"));
 expect(outcome.kind==="spawned"&&outcome.code).toBe(0);
 expect(lines.some(line=>line.includes("1 of the 1 files this command used changed")&&line.includes("a/x.ts"))&&lines.some(line=>line.includes("1 der 1 Dateien"))).toBe(true);
 expect(snapshotLedgerSummaryV1(join(base,"voids.jsonl"))).toMatchObject({runs:1,void:1,valid:0});
}));

test("someone else's edit of the lock file while the command ran keeps the live file, drops the command's version and voids a result that used it",scratch(async directory=>{
 const {root,base,lines,outcome}=await run(directory,["Cargo.lock"],live=>write(live,"Cargo.lock","# lock v9 by a peer\n"));
 expect(read(root,"Cargo.lock")).toBe("# lock v9 by a peer\n");
 if(outcome.kind!=="spawned")return;
 expect(readFileSync(join(outcome.receipt.snapshotRoot,"Cargo.lock"),"utf8")).toBe("# lock v1\n");
 expect(lines.some(line=>line.includes("someone else changed the live file"))).toBe(true);
 expect(snapshotLedgerSummaryV1(join(base,"voids.jsonl"))).toMatchObject({runs:1,void:1,conflicts:1,adopted:0});
}));

test("the tool code is pinned: the child runs the snapshot's copy of the entry, its hash equals an independent SHA-256, and a later edit of the live entry does not reach it",scratch(async directory=>{
 const {root,lines,outcome,seen}=await run(directory,null,live=>write(live,"repo.mjs","throw new Error('edited tool');\n"));
 expect(outcome.kind).toBe("spawned");
 if(outcome.kind!=="spawned")return;
 expect(outcome.code).toBe(0);
 expect(realpathSync(seen.entry).startsWith(realpathSync(outcome.receipt.snapshotRoot))).toBe(true);
 expect(realpathSync(seen.entry)).not.toBe(realpathSync(join(root,"repo.mjs")));
 expect(seen.tool.sha256).toBe(sha(entry));
 expect(seen.tool.entry).toBe("repo.mjs");
 expect(outcome.receipt.tool?.sha256).toBe(sha(entry));
 expect(read(root,"repo.mjs")).toBe("throw new Error('edited tool');\n");
 expect(lines.some(line=>line.includes("Tool code pinned"))&&lines.some(line=>line.includes("Werkzeugcode"))).toBe(true);
 expect(snapshotLedgerSummaryV1(join(directory,"base","voids.jsonl"))).toMatchObject({runs:1,void:1});
}));

test("a command that recorded nothing is judged over the whole closure: untouched is valid, any edit is void and named, never unknown",scratch(async directory=>{
 const quiet=await run(directory,null,()=>{});
 expect(snapshotLedgerSummaryV1(join(quiet.base,"voids.jsonl"))).toMatchObject({runs:1,valid:1,void:0});
 const noisy=await run(join(directory,"second"),null,live=>write(live,"🧰️framework/b/z.ts","export const z=EDITED;\n"));
 expect(snapshotLedgerSummaryV1(join(noisy.base,"voids.jsonl"))).toMatchObject({runs:1,void:1});
 expect(noisy.lines.some(line=>line.includes("b/z.ts"))).toBe(true);
}));

test("test-file records the resolved import closure of the selected file before it runs: an edit of an import voids, an edit of an unrelated file does not",scratch(async directory=>{
 const imported=await run(directory,null,live=>write(live,"🧰️framework/a/y.ts","export const y=EDITED;\n"),["test-file"],["test-file","🧰️framework/a/x.test.ts"]);
 expect(snapshotLedgerSummaryV1(join(imported.base,"voids.jsonl"))).toMatchObject({runs:1,void:1});
 expect(imported.lines.some(line=>line.includes("a/y.ts"))).toBe(true);
 const unrelated=await run(join(directory,"second"),null,live=>write(live,"🧰️framework/b/z.ts","export const z=EDITED;\n"),["test-file"],["test-file","🧰️framework/a/x.test.ts"]);
 expect(snapshotLedgerSummaryV1(join(unrelated.base,"voids.jsonl"))).toMatchObject({runs:1,valid:1,void:0});
}));

const python=(script:string,...args:string[])=>JSON.parse(spawnSync("python3",["-I","-c",script,...args],{encoding:"utf8"}).stdout);
const closureOracle=`import json,os,re,sys
root,start=sys.argv[1],sys.argv[2]
seen={start};queue=[start]
while queue:
    cur=queue.pop()
    text=open(os.path.join(root,cur),encoding="utf-8").read()
    for spec in re.findall(r'from\\s+"(\\.[^"]+)"',text):
        target=os.path.normpath(os.path.join(os.path.dirname(cur),spec))
        if os.path.exists(os.path.join(root,target)) and target not in seen:
            seen.add(target);queue.append(target)
member=os.path.dirname(os.path.dirname(start)) if "🧪️tests" in start else os.path.dirname(start)
for r,d,f in os.walk(os.path.join(root,member)):
    for n in f: seen.add(os.path.relpath(os.path.join(r,n),root))
print(json.dumps(sorted(seen,key=lambda p:p.encode())))`;

test("the used files of a test file equal an independent Python walk of its import closure plus its member directory",scratch(directory=>{
 write(directory,"m/🧪️tests/a.test.ts","import {b} from \"../b.ts\";\nimport {c} from \"../deep/c.ts\";\nexport const a=b+c;\n");
 write(directory,"m/b.ts","import {d} from \"./d.ts\";\nexport const b=d;\n");
 write(directory,"m/d.ts","export const d=1;\n");
 write(directory,"m/deep/c.ts","export const c=2;\n");
 write(directory,"other/e.ts","export const e=3;\n");
 const mine=snapshotUsedOfOperationV1({root:directory,cwd:directory,operation:["test-file"],arguments:["test-file","m/🧪️tests/a.test.ts"]});
 expect(mine).toEqual(python(closureOracle,directory,"m/🧪️tests/a.test.ts"));
 expect(mine).toContain("m/deep/c.ts");expect(mine).not.toContain("other/e.ts");
 expect(snapshotUsedOfOperationV1({root:directory,cwd:directory,operation:["cargo"],arguments:["cargo","--","check"]})).toEqual([]);
}));

test("the used files of a test file stay complete when its member directory or closure exceeds the bounds of a reuse key",scratch(directory=>{
 write(directory,"m/🧪️tests/a.test.ts","import {b} from \"../b.ts\";\nexport const a=b;\n");
 write(directory,"m/b.ts","export const b=1;\n");write(directory,"m/🐍️oracle.py","print(1)\n");write(directory,"m/📋️cases.json","{}\n");
 for(let index=0;index<600;index++)write(directory,`m/fixtures/f${index}.json`,"{}\n");
 const mine=snapshotUsedOfOperationV1({root:directory,cwd:directory,operation:["test-file"],arguments:["test-file","m/🧪️tests/a.test.ts"]});
 expect(mine).toEqual(python(closureOracle,directory,"m/🧪️tests/a.test.ts"));
 expect(mine).toContain("m/🐍️oracle.py");expect(mine).toContain("m/fixtures/f599.json");expect(mine.length).toBeGreaterThan(600);
}));

test("cargo's consumed sources become checkout-relative used files; outside, build output and dependency folders are dropped",scratch(directory=>{
 const file=join(directory,"used.json"),environment={SEMIO_SOURCE_SNAPSHOT_USED:file};
 expect(recordUsedAbsoluteV1({},directory,[join(directory,"a.rs")])).toBe(0);
 expect(recordUsedAbsoluteV1(environment,directory,[join(directory,"✏️s/a/src/lib.rs"),join(directory,"✏️s/a/Cargo.toml"),join(directory,"target/debug/x.rs"),join(directory,"node_modules/p/i.js"),"/elsewhere/q.rs",join(directory,"✏️s/a/src/lib.rs")])).toBe(2);
 expect(snapshotReadUsedV1(file)).toEqual(["✏️s/a/Cargo.toml","✏️s/a/src/lib.rs"]);
 expect(usedRelativeV1(directory,join(directory,".cache/b/x"))).toBeUndefined();
 expect(usedRelativeV1(directory,directory)).toBeUndefined();
 expect(usedRelativeV1(directory,join(directory,"..model.ts"))).toBe("..model.ts");
}));

test("the typecheck compiler is asked for its file list inside a frozen command: the listed files are recorded as used and leave the output",scratch(async directory=>{
 write(directory,"p/a.ts","export const a=1;\n");write(directory,"p/b.ts","export const b=2;\n");
 write(directory,"tsc.mjs","if(process.argv.includes('--listFiles')){console.log(process.env.LIST_A);console.log(process.env.LIST_B);}console.log('p/a.ts(1,1): error TS2322: x');");
 const file=join(directory,"used.json"),before={...process.env};
 Object.assign(process.env,{SEMIO_SOURCE_SNAPSHOT_USED:file,LIST_A:join(directory,"p/a.ts"),LIST_B:join(directory,"p/b.ts")});
 try{
  const outcome=await typecheckCompileV1({root:directory,script:join(directory,"tsc.mjs"),configuration:"x",timeoutMs:20000,heapMegabytes:512});
  expect(outcome.output.trim()).toBe("p/a.ts(1,1): error TS2322: x");
  expect(snapshotReadUsedV1(file)).toEqual(["p/a.ts","p/b.ts"]);
  expect(typecheckSplitFileListV1("keep\n"+join(directory,"missing.ts"),directory,{})).toContain("missing.ts");
 }finally{for(const key of ["SEMIO_SOURCE_SNAPSHOT_USED","LIST_A","LIST_B"])if(before[key]===undefined)delete process.env[key];else process.env[key]=before[key];}
}));

test("donor manifests are parsed under their lease and only until the newest sealed candidate",scratch(async base=>{
 for(const donor of fixture.donors){
  mkdirSync(join(base,donor.name));
  const path=join(base,donor.name+"."+policy.storage.manifestFile);
  writeFileSync(path,JSON.stringify({version:1,open:donor.open,entries:{[donor.name]:["print","hash"]}}));
  utimesSync(path,donor.time,donor.time);
  if(donor.held)write(base,donor.name+".lock/owner",String(process.ppid));
 }
 const reads:{name:string;leased:boolean}[]=[],parse=JSON.parse;
 let selected:Awaited<ReturnType<typeof snapshotSeedV1>>;
 try{
  JSON.parse=(text,reviver)=>{
   const value=parse(text,reviver);
   if(value?.entries&&typeof value.entries==="object"){
    const name=Object.keys(value.entries)[0]!;
    reads.push({name,leased:existsSync(join(base,name+".lock/owner"))});
   }
   return value;
  };
  selected=await snapshotSeedV1(base,"next",join(base,"next"),{clone:async()=>{}});
 }finally{JSON.parse=parse;}
 expect(Object.keys(selected!.entries)).toEqual([oracle().donor]);
 expect(reads).toEqual([{name:"open",leased:true},{name:"best",leased:true}]);
 expect(existsSync(join(base,"open.lock"))).toBe(false);
 expect(existsSync(join(base,"best.lock"))).toBe(false);
}));

test("a cancelled donor clone unpins both lanes and leaves the sealed donor reusable",scratch(async directory=>{
 const root=tree(directory),base=join(directory,"base"),ports={base,heavyMembers:[] as string[],link:async()=>{},sleep:async()=>{}};
 const donor=await snapshotCaptureV1({root,lane:"donor"},ports);
 const target=join(base,"cancelled"),control=new AbortController(),reason=Error("cancel donor clone");
 let forwarded:AbortSignal|undefined,held:string[]=[];
 await expect(snapshotCaptureV1({root,lane:"cancelled"},{...ports,signal:control.signal,clone:async(_source,next,signal)=>{
  forwarded=signal;
  write(next,"partial","work in progress");
  control.abort(reason);
  await Promise.resolve();
  held=["donor","cancelled"].filter(name=>existsSync(join(base,name+".lock")));
  signal?.throwIfAborted();
 }})).rejects.toBe(reason);
 expect(forwarded).toBe(control.signal);
 expect(held).toEqual(["donor","cancelled"]);
 expect(existsSync(target)).toBe(false);
 expect(["donor","cancelled"].some(name=>existsSync(join(base,name+".lock")))).toBe(false);
 const retry=await snapshotCaptureV1({root,lane:"cancelled"},ports);
 expect(retry).toMatchObject({consistent:true,digest:donor.digest,copied:0});
}));

test("a new lane starts from a clone of the newest lane nobody holds and copies only what changed since; a held lane is no donor",scratch(async directory=>{
 const root=tree(directory),base=join(directory,"base"),ports={base,heavyMembers:[] as string[],link:async()=>{},sleep:async()=>{}};
 const first=await snapshotCaptureV1({root,lane:"a"},ports);
 expect(first.copied).toBeGreaterThan(5);
 let clones=0;
 const clone=async(source:string,target:string)=>{clones++;const {landCloneTreeV1}=await import("../../../🚉️land/🪟️overlay/🟦️.ts");await landCloneTreeV1(source,target);};
 const reasons:unknown[][]=[];
 const second=await snapshotCaptureV1({root,lane:"b"},{...ports,clone,cloning:(...args)=>{reasons.push(args);}});
 expect(clones).toBe(1);expect(second.copied).toBe(0);expect(second.digest).toBe(first.digest);
 expect(reasons).toEqual([["b",first.files,"donor","a"]]);
 expect(readFileSync(join(second.snapshotRoot,"🧰️framework/a/x.ts"),"utf8")).toBe("export const x=1;\n");
 write(root,"🧰️framework/a/x.ts","export const x=EDITED;\n");
 const third=await snapshotCaptureV1({root,lane:"c"},{...ports,clone});
 expect(third.copied).toBe(1);expect(third.digest).not.toBe(first.digest);
 for(const lane of ["a","b","c"]){mkdirSync(join(base,lane+".lock"));writeFileSync(join(base,lane+".lock","owner"),String(process.ppid));}
 let more=0;
 const fourth=await snapshotCaptureV1({root,lane:"d"},{...ports,clone:async()=>{more++;}});
 expect(more).toBe(0);expect(fourth.copied).toBeGreaterThan(5);
}));

test("a command that keeps running in this process is judged when it exits, only when it ran long enough, and lands in the ledger",scratch(async directory=>{
 const root=tree(directory),base=join(directory,"base");
 const receipt=await snapshotCaptureV1({root,lane:"main"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
 let clock=1000;const keys:string[]=[];
 const manifest=join(base,"main."+policy.storage.manifestFile);
 const make=(command:string)=>snapshotWatchV1({liveRoot:root,base,manifest,files:receipt.files,command,digest:receipt.digest,heavyMembers:[],notice:key=>keys.push(key),now:()=>clock},readSnapshotPolicyV1());
 const shortRun=make("run"),longRun=make("run-many");
 rmSync(manifest);
 clock+=5_000;shortRun.exit();
 expect(keys).toEqual([]);expect(snapshotLedgerSummaryV1(join(base,"voids.jsonl")).runs).toBe(0);
 write(root,"🧰️framework/a/y.ts","export const y=EDITED;\n");
 clock+=61_000;await longRun.finish();longRun.exit();
 expect(keys).toEqual(["verdict.void"]);
 expect(snapshotLedgerSummaryV1(join(base,"voids.jsonl"))).toMatchObject({runs:1,void:1,byCommand:{"run-many":{runs:1,void:1}}});
}));

test("snapshot watch verdict values match both localized templates",scratch(async directory=>{
 for(const row of fixture.watchNotices){
  const place=join(directory,row.edit?"changed":"unchanged"),root=tree(place),base=join(place,"base"),receipt=await snapshotCaptureV1({root,lane:"main"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});let clock=1000,calls=0;
  const watch=snapshotWatchV1({liveRoot:root,base,manifest:join(base,"main."+policy.storage.manifestFile),files:receipt.files,command:"run",digest:receipt.digest,heavyMembers:[],now:()=>clock,notice:(key,values)=>{
   calls++;expect(key).toBe(row.key as typeof key);expect(Object.keys(values).sort()).toEqual(row.fields);
   for(const language of ["en","de"] as const){
    const template=texts.messages[key][language],oracle=spawnSync("python3",["-I","-c","import json,string,sys; print(json.dumps(sorted({name for _,name,_,_ in string.Formatter().parse(sys.stdin.read()) if name})))"],{input:template,encoding:"utf8"});
    expect(oracle.status).toBe(0);const fields=JSON.parse(oracle.stdout) as string[];expect(fields).toEqual(row.fields);expect(new Ajv().validate({type:"object",required:fields,properties:Object.fromEntries(fields.map(field=>[field,{}])),additionalProperties:false},values)).toBe(true);expect(snapshotTextV1(language,key,values)).toBeTruthy();
   }
  }},readSnapshotPolicyV1());
  if(row.edit)write(root,"🧰️framework/a/y.ts","edited\n");clock+=61_000;await watch.finish();expect(calls).toBe(1);
 }
}));

const depInfo="target/debug/deps/libx-1a2b.rlib: ✏️s/x/src/lib.rs ✏️s/x/src/with\\ space.rs \\\n  /abs/outside.rs\ntarget/debug/deps/x-1a2b.d: ✏️s/x/src/lib.rs\n\n✏️s/x/src/lib.rs:\n✏️s/x/src/with\\ space.rs:\n";
test("the dep-info sources equal an independent Python parse, targets are no inputs, escaped spaces and continued rules hold",scratch(directory=>{
 write(directory,"x.d",depInfo);
 const mine=depInfoSourcesV1(depInfo);
 expect(mine).toEqual(JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️dep-info.py"),join(directory,"x.d")],{encoding:"utf8"}).stdout));
 expect(mine).toEqual(["/abs/outside.rs","✏️s/x/src/lib.rs","✏️s/x/src/with space.rs"]);
}));

test("every unit of the run, built or fresh, gives its dep-info: the file beside any output is found, sources outside the checkout are dropped",scratch(directory=>{
 const deps=join(directory,"target/debug/deps");
 write(deps,"x-1a2b.d","target/debug/deps/libx-1a2b.rlib: ✏️s/x/src/lib.rs ✏️s/x/Cargo.toml /elsewhere/o.rs\n");
 write(deps,"y-3c4d.d","target/debug/deps/y-3c4d: ✏️s/y/src/main.rs\n");
 write(directory,"✏️s/x/src/lib.rs","");write(directory,"✏️s/y/src/main.rs","");
 expect(depInfoFilesOfV1([join(deps,"libx-1a2b.rlib"),join(deps,"libx-1a2b.rmeta"),join(deps,"y-3c4d"),join(deps,"z-9.rlib")]).map(file=>file.slice(deps.length+1))).toEqual(["x-1a2b.d","y-3c4d.d"]);
 const file=join(directory,"used.json"),environment={[USED_RECORD_ENVIRONMENT_V1]:file};
 expect(recordDepInfoUsedV1({},directory,directory,[[join(deps,"y-3c4d")]])).toBe(0);
 expect(recordDepInfoUsedV1(environment,directory,directory,[[join(deps,"libx-1a2b.rlib")],[join(deps,"y-3c4d")],[join(deps,"libx-1a2b.rmeta")]])).toBe(3);
 expect(snapshotReadUsedV1(file)).toEqual(["✏️s/x/Cargo.toml","✏️s/x/src/lib.rs","✏️s/y/src/main.rs"]);
}));

test("the environment names of the low-level recorder and of the original-workspace law are the snapshot policy's",()=>{
 expect(USED_RECORD_ENVIRONMENT_V1).toBe(policy.environment.used);
 expect(["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT"]).toEqual([policy.environment.marker,policy.environment.receipt]);
});

test("recorded verdicts compare frozen, live and adopted files and honor cancellation",scratch(async directory=>{
 const {recorded}=fixture,liveRoot=join(directory,"live"),snapshotRoot=join(directory,"frozen"),usedFile=join(directory,"used");
 for(const [name,value] of Object.entries(recorded.frozen))write(snapshotRoot,name,value);
 for(const [name,value] of Object.entries(recorded.live))write(liveRoot,name,value);
 snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:usedFile},recorded.used);
 const adopted=new Map(Object.entries(recorded.adopted).map(([name,value])=>[name,sha(value)]));
 const request={liveRoot,snapshotRoot,usedFile,adopted,readCut:()=>({prints:new Map(),hashes:new Map()}),heavyMembers:[]};
 const expected=oracle().recorded;
 expect(expected.changed).toEqual(recorded.changed);
 expect(await snapshotJudgeV1(request)).toEqual({...expected,used:new Set(recorded.used).size});
 await expect(snapshotJudgeV1(request,undefined,AbortSignal.abort(Error("stop recorded verdict")))).rejects.toThrow("stop recorded verdict");
}));

test("a memo of the offload in the live root never counts as a used file: it is excluded from the closure, so its rewrite voids no result",scratch(async directory=>{
 const live=join(directory,"live"),frozen=join(directory,"frozen"),used=join(directory,"used.json");
 for(const [root,memo] of [[live,'{"atMs":2}'],[frozen,'{"atMs":1}']] as const){write(root,"a.ts","same");write(root,"offload-reachable.json",memo);write(root,"offload-declined.json",memo);}
 snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:used},["a.ts","offload-reachable.json","offload-declined.json"]);
 const verdict=await snapshotJudgeV1({liveRoot:live,snapshotRoot:frozen,usedFile:used,adopted:new Map(),readCut:()=>({prints:new Map(),hashes:new Map()}),heavyMembers:[]});
 expect(verdict).toEqual({kind:"valid",used:1,changed:[]});
}));

test("a held cut keeps its original source when its path is replaced during native observation",scratch(async directory=>{
 const file=join(directory,"source.json"),doc=(hash:string)=>JSON.stringify({version:1,open:false,entries:{"one.rs":["identity",hash]}});
 writeFileSync(file,doc("original"));
 const {snapshotHoldCutV1}=await import("../🟦️.ts");
 const reference=snapshotHoldCutV1(file);
 try{
  expect(await reference.inspect(async path=>{rmSync(path);writeFileSync(path,doc("replaced"));return "wrong generation";})).toBeUndefined();
  expect(await reference.inspect(async()=>{throw Error("replaced source should bypass native reader");})).toBeUndefined();
  expect(reference.read().hashes.get("one.rs")).toBe("original");
  expect(reference.read().prints.get("one.rs")).toBe("identity");
 }finally{reference.close();}
}));

test("an in-place change to a held cut cannot supply a fallback verdict",scratch(async directory=>{
 const file=join(directory,"source.json"),doc=(hash:string)=>JSON.stringify({version:1,open:false,entries:{"one.rs":["identity",hash]}});
 writeFileSync(file,doc("original"));
 const {snapshotHoldCutV1}=await import("../🟦️.ts");
 const reference=snapshotHoldCutV1(file);
 try{
  writeFileSync(file,doc("different fingerprint contents"));
  expect(()=>reference.read()).toThrow();
 }finally{reference.close();}
 await expect(reference.inspect(async()=>true)).rejects.toThrow();
}));
