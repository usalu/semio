/** 🏛️ Contract: a build session runs a sealed, content-addressed copy of the tooling taken at its start; a later edit reaches the next session only, and a tree that is mid-edit (does not parse, does not load, changes while it is read) is retried and never sealed.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {fileURLToPath} from "node:url";
import {dirname,join,relative,resolve} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {renderRepoErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {ensureUnitCacheShimV1,unitCacheWrapperEnvironmentV1,unitCacheSealedShimIdV1,unitCacheShimPathV1,sealedUnitCacheV1,UNIT_CACHE_ENTRY_V1,UNIT_CACHE_SCRIPT_V1} from "../../🚪️launch/🟦️.ts";
import {leaseSealedV1,sealModulesV1,sealStoreV1,supersedingSealV1} from "../🟦️.ts";
import ts from "typescript";
import importCases from "./🧫️fixtures/imports.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const policy=UNIT_CACHE_POLICY_V1.seal,python=requirePinnedTestToolV1("python"),instant={sleep:()=>undefined,runtime:process.execPath};
const scratch=():string=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"seal-"));
const write=(live:string,path:string,text:string):string=>{const file=join(live,path);mkdirSync(dirname(file),{recursive:true});try{chmodSync(file,0o644);}catch{}writeFileSync(file,text);return file;};
const populate=(live:string):string=>{for(const [path,text] of Object.entries(fixture.files))write(live,path,text);return join(live,fixture.entry);};
const run=(entry:string):string=>{const result=spawnSync(process.execPath,[entry],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return result.stdout;};
const thrown=(body:()=>unknown):Error=>{try{body();}catch(error){return error as Error;}throw new Error("expected a refusal");};
const lib=(live:string):string=>join(live,"set","lib","x.ts");
const sandbox=(body:(live:string,cache:string,entry:string)=>void):void=>{const root=scratch(),live=join(root,"live"),cache=join(root,"cache");try{body(live,cache,populate(live));}finally{rmSync(root,{recursive:true,force:true});}};

test("the digest of a sealed set equals the independent Python computation and the fixture vector", () => sandbox((live,cache,entry) => {
 const sealed=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 expect(sealed.digest).toBe(fixture.digest);expect(sealed.fresh).toBe(true);expect(sealed.files).toBe(Object.keys(fixture.files).length);
 const oracle=spawnSync(python,["-I","-c","import hashlib,os,sys\nroot=sys.argv[1];rows=[]\nfor base,_,names in os.walk(root):\n for name in names:\n  path=os.path.join(base,name);rel=os.path.relpath(path,root).replace(os.sep,'/')\n  if rel!='sealed.json':rows.append((rel,hashlib.sha256(open(path,'rb').read()).hexdigest()))\nrows.sort()\nprint(hashlib.sha256(''.join(f'{p}\\0{h}\\n' for p,h in rows).encode()).hexdigest()[:16])",sealed.directory],{encoding:"utf8"});
 expect(oracle.stdout.trim(),oracle.stderr).toBe(sealed.digest);
 expect(run(sealed.entries[0]!)).toBe(fixture.output);
 expect(statSync(sealed.entries[0]!).mode&0o222,"sealed files are read-only").toBe(process.platform==="win32"?statSync(sealed.entries[0]!).mode&0o222:0);
}));

test("an edit during a session does not change the code the session runs, only the next session", () => sandbox((live,cache,entry) => {
 const session=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 write(live,"set/lib/x.ts","export const value=1000;\n");
 expect(run(session.entries[0]!),"the running session keeps its snapshot").toBe(fixture.output);
 expect(run(entry),"the live tree moved").toBe("1002:true\n");
 const next=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 expect(next.digest).not.toBe(session.digest);expect(run(next.entries[0]!)).toBe("1002:true\n");
 expect(run(session.entries[0]!),"the older snapshot is still intact").toBe(fixture.output);
 expect(sealModulesV1(cache,[entry],{...instant,checked:[entry]})).toMatchObject({digest:next.digest,fresh:false});
}));

test("compiler seals distinguish emitted import text from executable dependencies",()=>sandbox((live,cache)=>{
 for(const row of importCases){
  const syntax=ts.createSourceFile("probe.ts",row.source,ts.ScriptTarget.Latest);
  expect(syntax.statements.some(statement=>ts.isImportDeclaration(statement))).toBe(!row.accept);
  const entry=write(live,"probe.ts",row.source),root=join(cache,row.name);
  const seal=()=>sealModulesV1(root,[entry],{...instant,attempts:1,checked:[entry]});
  if(row.accept)expect(seal()).toMatchObject({files:1,fresh:true,stale:[]});
  else expect(seal).toThrow(/required\.ts/u);
 }
}));

test("a last good snapshot older than the bound is refused, so a stale seal never pins a build", () => sandbox((live,cache,entry) => {
 const good=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 write(live,"set/lib/x.ts","export const value=;\n");
 const late=Date.now()+policy.lastGoodMaximumMilliseconds+1000;
 expect(()=>sealModulesV1(cache,[entry],{...instant,checked:[entry],attempts:2,nowMs:late})).toThrow();
 expect(sealModulesV1(cache,[entry],{...instant,checked:[entry],attempts:2,nowMs:Date.now()}).digest).toBe(good.digest);
}));

test("a snapshot is superseded once a newer one of the same entries exists, so a long-lived watcher retires", () => sandbox((live,cache,entry) => {
 const first=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 expect(supersedingSealV1(cache,first.digest)).toBeUndefined();
 write(live,"set/lib/x.ts","export const value=77;\n");
 const next=sealModulesV1(cache,[entry],{...instant,checked:[entry],nowMs:Date.now()+5000});
 expect(next.digest).not.toBe(first.digest);
 const marker=join(cache,policy.directory,next.digest,policy.marker),later=new Date(Date.now()+5000);utimesSync(marker,later,later);
 expect(supersedingSealV1(cache,first.digest)).toBe(next.digest);
 expect(supersedingSealV1(cache,next.digest)).toBeUndefined();
}));

test("a half-finished edit is never sealed: the last good snapshot serves and the blocking place is named", () => sandbox((live,cache,entry) => {
 const good=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 write(live,"set/lib/x.ts","export const value=;\n");
 const served=sealModulesV1(cache,[entry],{...instant,checked:[entry],attempts:3});
 expect(served.digest).toBe(good.digest);expect(served.stale.length).toBeGreaterThan(0);expect(served.stale[0]!.path.endsWith("x.ts")).toBe(true);expect(served.stale[0]!.line).toBeGreaterThan(0);
 expect(readdirSync(join(cache,policy.directory)).filter(name=>/^[0-9a-f]{16}$/u.test(name))).toEqual([good.digest]);
 expect(run(served.entries[0]!)).toBe(fixture.output);
}));

test("without a good snapshot a tree that does not parse refuses with the first blocking place", () => sandbox((live,cache,entry) => {
 write(live,"set/lib/x.ts","export const value=;\n");
 const refusal=thrown(()=>sealModulesV1(cache,[entry],{...instant,attempts:2})) as unknown as Parameters<typeof renderRepoErrorV1>[0];
 expect(renderRepoErrorV1(refusal,"en")).toMatch(/after 2 attempt\(s\): .*x\.ts:\d+:\d+/u);expect(renderRepoErrorV1(refusal,"de")).toMatch(/Nach 2 Versuch\(en\).*x\.ts:\d+:\d+/u);
 expect(existsSync(join(cache,policy.directory,fixture.digest))).toBe(false);
}));

test("an edit that parses but does not load (a missing export) is not sealed", () => sandbox((live,cache,entry) => {
 const good=sealModulesV1(cache,[entry],{...instant,checked:[entry]});
 write(live,"set/lib/x.ts","export const other=1;\n");
 const served=sealModulesV1(cache,[entry],{...instant,checked:[entry],attempts:1});
 expect(served.digest).toBe(good.digest);const text=served.stale[0]!.message,loaded={key:"caching.cargo.does-not-load",values:{relative:"set/main.ts",failure:""}};expect(text).not.toContain("caching.cargo.does-not-load");expect(text).toContain("set/main.ts does not load: ");expect(text).toContain("set/main.ts lässt sich nicht laden: ");expect(renderRepoErrorV1(loaded,"en")).toBe("set/main.ts does not load: ");expect(renderRepoErrorV1(loaded,"de")).toBe("set/main.ts lässt sich nicht laden: ");
 expect(readdirSync(join(cache,policy.directory)).filter(name=>name.startsWith(".stage-")),"a refused stage never stays").toEqual([]);
}));

test("a tree that is still being written is retried after the settle pause and sealed once it holds still", () => sandbox((live,cache,entry) => {
 write(live,"set/lib/x.ts","export const value=;\n");
 const pauses:number[]=[];
 const sealed=sealModulesV1(cache,[entry],{runtime:process.execPath,checked:[entry],sleep:milliseconds=>{pauses.push(milliseconds);write(live,"set/lib/x.ts","export const value=40;\n");}});
 expect(pauses).toEqual([policy.settleMilliseconds]);expect(sealed.digest).toBe(fixture.digest);expect(sealed.stale).toEqual([]);
}));

test("a file that changes between the parse and the second read is not sealed", () => sandbox((live,cache,entry) => {
 let edits=0;
 const parse=()=>{write(live,"set/lib/x.ts",`export const value=${40+ ++edits};\n`);return[];};
 expect(()=>sealModulesV1(cache,[entry],{...instant,attempts:3,parse})).toThrow(/changed while they were read/u);
 expect(edits).toBe(3);
}));

test("snapshots outside the newest few and the retention window are collected, the current one never", () => sandbox((live,cache,entry) => {
 const day=policy.retainMilliseconds+1,digests:string[]=[];let removed:string[]=[];
 for(let step=0;step<7;step++){write(live,"set/lib/x.ts",`export const value=${step};\n`);const sealed=sealModulesV1(cache,[entry],{...instant,nowMs:Date.now()+step*2*day});digests.push(sealed.digest);removed=[...removed,...sealed.removed];}
 const kept=readdirSync(join(cache,policy.directory)).filter(name=>/^[0-9a-f]{16}$/u.test(name));
 expect(kept.length).toBe(policy.keepSnapshots);expect(kept).toContain(digests.at(-1)!);expect(new Set([...kept,...removed])).toEqual(new Set(digests));
}));

test("the compiler wrapper stand-in names the sealed copy, never the live tooling", () => {
 const root=scratch();
 try{
  const cache=join(root,"u"),shim=ensureUnitCacheShimV1(cache),sealed=sealedUnitCacheV1(cache),script=sealed.entries[0]!;
  expect(unitCacheWrapperEnvironmentV1(cache,process.env).SEMIO_UNIT_CACHE_WRAPPER).toBe(shim);expect(script).toBe(sealed.entries[0]!);expect(script.startsWith(join(cache,policy.directory))).toBe(true);expect(script).not.toBe(UNIT_CACHE_SCRIPT_V1);
  if(process.platform!=="win32"){const text=readFileSync(shim,"utf8");expect(text).toContain(script);expect(text).not.toContain(UNIT_CACHE_SCRIPT_V1);expect(shim,"the stand-in is named by the rule of the launcher: the sealed digest, runtime and selected script").toBe(unitCacheShimPathV1(realpathSync(cache),process.platform,unitCacheSealedShimIdV1(sealed.digest,process.execPath,script)));}
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

test("compiler wrapper modes retain separate immutable POSIX and Windows launchers", () => {
 const root=scratch(),cache=join(root,"u");
 const platformBuilders={
  bundle:(_runtime:string,entry:string)=>entry,
  compile:(_runtime:string,_entry:string,output:string,bundle:string)=>{writeFileSync(output,bundle);},
 };
 try{
  for(const platform of ["linux","win32"] as const){
   const shim=(mode:"local"|"fleet")=>ensureUnitCacheShimV1(cache,process.execPath,undefined,platform,platformBuilders,undefined,mode);
   const fleet=shim("fleet"),fleetText=readFileSync(fleet,"utf8");
   const local=shim("local"),localText=readFileSync(local,"utf8");
   expect(local).not.toBe(fleet);
   if(platform==="linux"){
    const seal=sealedUnitCacheV1(cache);
    const scripts=[seal.entries[0]!,sealedUnitCacheV1(cache,process.execPath,"local").entries[0]!];
    const oracle=spawnSync(python,["-I","-c","import hashlib,sys; print(*(hashlib.sha256((sys.argv[1] + chr(0) + path).encode()).hexdigest()[:8] for path in sys.argv[2:]), sep=chr(10))",process.execPath,...scripts],{encoding:"utf8"});
    expect(oracle.status,oracle.stderr).toBe(0);
    expect([fleet,local].map(path=>path.slice(-8))).toEqual(oracle.stdout.trim().split("\n"));
   }
   expect(fleetText).toContain(platform==="win32"?"🏁️entry.ts":"📜️script.ts");
   expect(localText).toContain(platform==="win32"?"🏁️local.ts":"📜️local.ts");
   expect(readFileSync(fleet,"utf8")).toBe(fleetText);
   expect(shim("fleet")).toBe(fleet);
   expect(readFileSync(local,"utf8")).toBe(localText);
   expect(shim("local")).toBe(local);
   expect(readFileSync(fleet,"utf8")).toBe(fleetText);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

test("the real compiler-wrapper closure seals well below the declared file limit and never reaches the build command line",()=>{
 const root=scratch();
 try{
  const sealed=sealedUnitCacheV1(join(root,"u"));
  expect(sealed.files).toBeGreaterThan(0);expect(sealed.files).toBeLessThanOrEqual(policy.maximumFiles/2);
  expect(readdirSync(sealed.directory,{recursive:true}).map(String).filter(path=>path.replaceAll("\\","/").endsWith("📚️library/🏗️build/📜️script.ts"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

const snapshots=(cache:string):string[]=>readdirSync(join(cache,policy.directory)).filter(name=>/^[0-9a-f]{16}$/u.test(name));
const sealAt=(live:string,cache:string,entry:string,step:number,nowMs:number,options:Record<string,unknown>={})=>{write(live,"set/lib/x.ts",`export const value=${step};\n`);return sealModulesV1(cache,[entry],{...instant,nowMs,...options});};

test("a snapshot a running build leases is never retired, however old; the lease of a dead process or an expired one does not protect it; every retirement is named in both languages", () => sandbox((live,cache,entry) => {
 const day=policy.retainMilliseconds+1,base=Date.now(),alive=(pid:number)=>pid===4242;
 const first=sealAt(live,cache,entry,0,base,{alive,lease:{pid:4242}}),second=sealAt(live,cache,entry,1,base,{alive,lease:{pid:7}});
 for(let step=2;step<9;step++){leaseSealedV1(cache,first.digest,{pid:4242,nowMs:base+step*day-1});sealAt(live,cache,entry,step,base+step*day,{alive});}
 const kept=snapshots(cache);
 expect(kept).toContain(first.digest);
 expect(kept).not.toContain(second.digest);
 expect(kept.length).toBe(policy.keepSnapshots+1);
 const log=readFileSync(join(cache,policy.directory,policy.retiredLog),"utf8");
 expect(log).toContain(`retired sealed snapshot ${second.digest}`);
 expect(log).toContain("versiegelter Stand "+second.digest+" entfernt");
 expect(log).toContain(`kept sealed snapshot ${first.digest}`);
 expect(log).not.toContain(`retired sealed snapshot ${first.digest}`);
 sealAt(live,cache,entry,20,base+30*day,{alive:()=>false});
 expect(snapshots(cache)).not.toContain(first.digest);
}));

test("a lease older than the declared maximum expires even when its process lives, and the leases of one process are bounded to the newest few", () => sandbox((live,cache,entry) => {
 const day=policy.retainMilliseconds+1,base=Date.now(),first=sealAt(live,cache,entry,0,base,{alive:()=>true,lease:{pid:4242}});
 for(let step=1;step<8;step++)sealAt(live,cache,entry,step,base+step*day*0+step,{alive:()=>true});
 sealAt(live,cache,entry,50,base+policy.leaseMaximumMilliseconds+2*day,{alive:()=>true});
 expect(snapshots(cache)).not.toContain(first.digest);
 const digests=Array.from({length:policy.leasesPerOwner+4},(_,index)=>`${index.toString(16).padStart(16,"0")}`);
 digests.forEach((digest,index)=>leaseSealedV1(cache,digest,{pid:99,nowMs:base+index}));
 const held=readdirSync(join(cache,policy.directory,policy.leaseDirectory)).filter(name=>existsSync(join(cache,policy.directory,policy.leaseDirectory,name,"99.json")));
 expect(held.length).toBe(policy.leasesPerOwner);
 expect(held).toContain(digests.at(-1)!);
 expect(held).not.toContain(digests[0]!);
}));

test("the retention table with leases equals an independent Python replay over a seeded history", () => sandbox((live,cache,entry) => {
 const day=policy.retainMilliseconds+1,base=Date.now(),alive=(pid:number)=>pid===1||pid===2;
 const history:{step:number;gap:number;lease:number}[]=[];
 for(let step=0;step<24;step++)history.push({step,gap:step%8===0?1:0,lease:[1,2,3,0,0,0,0,0][step%8]!});
 let clock=base;const digests:string[]=[],times:number[]=[];
 for(const row of history){clock+=row.gap*day;const sealed=sealAt(live,cache,entry,row.step,clock,{alive,...row.lease===0?{}:{lease:{pid:row.lease}}});digests.push(sealed.digest);times.push(clock);}
 const script=`
import json,sys
p=json.loads(sys.argv[1]);rows=json.loads(sys.argv[2]);alive={1,2}
def replay(use):
    store={};leases={}
    for i,row in enumerate(rows):
        now=row["now"];store[i]=now
        if row["lease"]: leases.setdefault(i,[]).append((row["lease"],now))
        order=sorted(store,key=lambda k:-store[k])
        for index,key in enumerate(order):
            if key==i or index<p["keepSnapshots"] or now-store[key]<p["retainMilliseconds"]: continue
            if use and any(now-at<p["leaseMaximumMilliseconds"] and pid in alive for pid,at in leases.get(key,[])): continue
            del store[key]
    return sorted(store)
print(json.dumps([replay(True),replay(False)]))`;
 const run=spawnSync(python,["-I","-c",script,JSON.stringify(policy),JSON.stringify(history.map((row,index)=>({now:times[index],lease:row.lease})))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const [withLeases,withoutLeases]=JSON.parse(run.stdout) as[number[],number[]];
 expect(withLeases.length).toBeGreaterThan(withoutLeases.length);
 expect(new Set(snapshots(cache))).toEqual(new Set(withLeases.map(index=>digests[index]!)));
}));

test("the compiler wrapper seals the exact independent TypeScript parser closure without warden or disk watermark",()=>{
 const root=scratch(),cache=join(root,"cache"),entries=[UNIT_CACHE_SCRIPT_V1,UNIT_CACHE_ENTRY_V1];
 try{
  const sealed=sealModulesV1(cache,entries,{...instant,attempts:1,parse:()=>[]});
  expect(sealed.files).toBeLessThanOrEqual(policy.maximumFiles);
  const oracle=spawnSync(process.execPath,[fileURLToPath(new URL("./closure-oracle.ts",import.meta.url)),...entries],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  const expected=JSON.parse(oracle.stdout) as string[];
  let original=dirname(entries[0]!);
  for(const path of expected)while(relative(original,path).startsWith(".."))original=dirname(original);
  const actual:string[]=[],visit=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())visit(path);else if(relative(sealed.directory,path)!==policy.marker)actual.push(resolve(original,relative(sealed.directory,path)));}};
  visit(sealed.directory);
  expect(new Set(actual)).toEqual(new Set(expected));
  expect(expected.filter(path=>/warden\/⌨️main|disk-watermark\/🔌️real/u.test(path.replaceAll("\\","/")))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a snapshot root that is relative or a source checkout is refused and nothing is written, so no `units/sealed` lands in the source tree",()=>{
 const root=scratch(),checkout=join(root,"checkout"),cwd=process.cwd();
 try{
  mkdirSync(join(checkout,".git"),{recursive:true});
  for(const refused of ["","units",".",checkout])expect(()=>sealStoreV1(refused),refused).toThrow();
  expect(()=>sealModulesV1("",[],instant)).toThrow();
  expect(()=>leaseSealedV1("rel","a".repeat(policy.digestCharacters))).toThrow();
  expect(existsSync(join(cwd,policy.directory))).toBe(false);expect(existsSync(join(checkout,policy.directory))).toBe(false);
  expect(sealStoreV1(join(root,"cache"))).toBe(join(root,"cache",policy.directory));
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a stand-in made through a link to the cache root names the real sealed script, so a lane link that is removed later never breaks it",()=>{
 const root=realpathSync(scratch()),cache=join(root,"u"),lane=join(root,"lane");
 try{
  mkdirSync(cache,{recursive:true});mkdirSync(lane);symlinkSync(cache,join(lane,"u"));
  const viaLink=ensureUnitCacheShimV1(join(lane,"u"),process.execPath),direct=ensureUnitCacheShimV1(cache,process.execPath);
  expect(viaLink,"one stand-in per cache, whichever way the cache was reached").toBe(direct);
  rmSync(lane,{recursive:true,force:true});
  const text=readFileSync(direct,"utf8");
  expect(text).not.toContain(lane);
  const script=/'([^']*📜️script\.ts)'/u.exec(text)?.[1];
  expect(script&&existsSync(script),"the script the stand-in runs exists after the link is gone: "+script).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
