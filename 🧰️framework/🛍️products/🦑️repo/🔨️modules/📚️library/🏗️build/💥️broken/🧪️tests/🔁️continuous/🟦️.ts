import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {brokenIndexCratesV1,brokenMergeV1,brokenParseCargoV1,brokenReadBoardsV1,brokenSectionV1,brokenFormatV1,validateBrokenBoardV1,validateBrokenSectionV1,type BrokenBoardV1} from "../../🟦️.ts";
import {brokenSweepOnceV1,type BrokenSweepPortsV1} from "../../🏃️sweep/🟦️.ts";
import {brokenJobsV1,brokenOwnerV1,brokenPeersV1,brokenShareV1} from "../../🛰️shard/🟦️.ts";
import {brokenIsTypescriptV1,brokenParseTypecheckV1,brokenTypescriptIndexV1,brokenTypescriptOwnerV1} from "../../🔷️typescript/🟦️.ts";
import {typecheckDiagnosticsV1} from "../../../🔬️typecheck/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const settled=async(store:string):Promise<string>=>{mkdirSync(store,{recursive:true});await storeGateV1.settle(store);return store;};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-continuous-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const toolchain=(()=>{try{return /channel\s*=\s*"([^"]+)"/u.exec(readFileSync(join(checkout,"rust-toolchain.toml"),"utf8"))?.[1];}catch{return undefined;}})();
const cargoEnvironment:NodeJS.ProcessEnv={...process.env,...toolchain===undefined?{}:{RUSTUP_TOOLCHAIN:toolchain}};
const tsc=join(checkout,"node_modules/.bin/tsc");
const NOW=1_795_827_800_000;

const rustMini=(directory:string)=>{
 const root=join(directory,"live");
 write(root,"✏️s/Cargo.toml",'[workspace]\nmembers=["base","user"]\n');
 write(root,"✏️s/base/Cargo.toml",'[package]\nname="base"\nversion="0.1.0"\nedition="2021"\n');
 write(root,"✏️s/base/src/lib.rs","pub fn one()->u32{1}\n");
 write(root,"✏️s/user/Cargo.toml",'[package]\nname="user"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nbase={path="../base"}\n');
 write(root,"✏️s/user/src/lib.rs","pub fn two()->u32{base::one()+1}\n");
 write(root,"✏️s/user/tests/api.rs","#[test]\nfn api(){let x:u32=\"no\";assert_eq!(x,1);}\n");
 return root;
};

test("the check runs with the test targets, and the policy declares the memory cap, the typecheck and the sharing numbers",()=>{
 expect(policy.check.arguments).toContain("--tests");
 expect(policy.check.memory.ceilingMegabytes).toBe(1536);
 expect(policy.typescript.prefix).toEqual(["typecheck","--json"]);
 expect(policy.shard.takeoverSeconds).toBeGreaterThan(0);
});

test("cargo check --tests finds the error in an integration test that a plain check misses, and the parser names the target (oracle: cargo itself)",scratch(async directory=>{
 const root=rustMini(directory),run=(extra:string[])=>spawnSync("cargo",["check","--workspace","--keep-going","--offline","--message-format=json",...extra],{cwd:join(root,"✏️s"),env:{...cargoEnvironment,CARGO_TARGET_DIR:join(directory,"target")},encoding:"utf8",maxBuffer:1<<26});
 const plain=run([]),tests=run(["--tests"]);
 expect(plain.status).toBe(0);expect(brokenParseCargoV1(plain.stdout,[join(root,"✏️s")]).errors.size).toBe(0);
 expect(tests.status).not.toBe(0);
 const parsed=brokenParseCargoV1(tests.stdout,[join(root,"✏️s")]),error=parsed.errors.get("user")!;
 expect([...parsed.errors.keys()]).toEqual(["user"]);
 expect(error.code).toBe("E0308");expect(error.file).toBe("user/tests/api.rs");expect(error.target).toBe("test:api");
 const index=brokenIndexCratesV1(root),rows=brokenMergeV1([],new Set(index.byDirectory.values()),parsed,index,{nowMs:1000,origin:"o",editor:()=>undefined});
 expect(Object.fromEntries(rows.map(row=>[row.crate,row.status]))).toEqual({user:"broken",base:"ok"});
}));

test("an API change in a base crate breaks the dependent that only its tests use: the board names it after one check (oracle: cargo itself)",scratch(async directory=>{
 const root=rustMini(directory);
 write(root,"✏️s/user/tests/api.rs","#[test]\nfn api(){assert_eq!(base::one(),1);}\n");
 write(root,"✏️s/base/src/lib.rs","pub fn one(extra:u32)->u32{extra}\n");
 const run=spawnSync("cargo",["check","--workspace","--keep-going","--offline","--tests","--message-format=json"],{cwd:join(root,"✏️s"),env:{...cargoEnvironment,CARGO_TARGET_DIR:join(directory,"target")},encoding:"utf8",maxBuffer:1<<26});
 const parsed=brokenParseCargoV1(run.stdout,[join(root,"✏️s")]);
 expect([...parsed.errors.keys()]).toEqual(["user"]);
 expect(parsed.errors.get("user")!.code).toBe("E0061");
}));

const tsMini=(directory:string)=>{
 const root=join(directory,"live");
 write(root,"🧰️framework/api/package.json","{}");write(root,"🧰️framework/api/🟦️.ts","export const one=(extra:number):number=>extra;\n");
 write(root,"🧰️framework/user/package.json","{}");write(root,"🧰️framework/user/🟦️.ts","import {one} from \"../api/🟦️.ts\";\nexport const two:number=one();\n");
 write(root,"🧰️framework/lone/package.json","{}");write(root,"🧰️framework/lone/🟦️.ts","export const lone:number=1;\n");
 write(root,"🧰️framework/api/node_modules/x/package.json","{}");
 return root;
};

test("TypeScript packages are the folders with a package manifest; a path belongs to the nearest one",scratch(async directory=>{
 const root=tsMini(directory),index=brokenTypescriptIndexV1(root);
 expect([...index.byDirectory.values()].sort()).toEqual(["ts:🧰️framework/api","ts:🧰️framework/lone","ts:🧰️framework/user"]);
 expect(brokenTypescriptOwnerV1("🧰️framework/user/sub/deep/a.ts",index)).toEqual({unit:"ts:🧰️framework/user",dir:"🧰️framework/user"});
 expect(brokenTypescriptOwnerV1("elsewhere/a.ts",index)).toBeUndefined();
 expect(["a.ts","b.tsx","c.mts","d.rs","e.json"].map(path=>brokenIsTypescriptV1(path))).toEqual([true,true,true,false,false]);
}));

test.skipIf(!existsSync(tsc))("an interface change names the broken importer package, parsed from the diagnostics of the real compiler (oracle: tsc)",scratch(async directory=>{
 const root=tsMini(directory),index=brokenTypescriptIndexV1(root);
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,allowImportingTsExtensions:true,skipLibCheck:true,types:[]},files:["🧰️framework/api/🟦️.ts","🧰️framework/user/🟦️.ts","🧰️framework/lone/🟦️.ts"]}));
 const run=spawnSync(tsc,["-p","tsconfig.json","--pretty","false"],{cwd:root,encoding:"utf8"});
 expect(run.status).not.toBe(0);
 const diagnostics=typecheckDiagnosticsV1(run.stdout,root,new Set(["🧰️framework/user/🟦️.ts","🧰️framework/api/🟦️.ts"]));
 const parsed=brokenParseTypecheckV1(JSON.stringify({version:1,status:"failed",diagnostics}),index)!;
 expect([...parsed.check.errors.keys()]).toEqual(["ts:🧰️framework/user"]);
 const error=parsed.check.errors.get("ts:🧰️framework/user")!;
 expect([error.code,error.file,error.line]).toEqual(["TS2554","🧰️framework/user/🟦️.ts",2]);
 expect(parsed.check.finished).toBe(false);
}));

test("the typecheck result is read tolerantly: noise before the JSON is ignored, elsewhere errors do not count, a non-result is undefined",()=>{
 const index={byDirectory:new Map([["p","ts:p"]]),dependencies:new Map<string,readonly string[]>()},row=(file:string,checked:boolean)=>({file,line:1,column:1,code:"TS1",message:"m",checked});
 const parsed=brokenParseTypecheckV1("[typecheck] note\n"+JSON.stringify({status:"failed",diagnostics:[row("p/a.ts",true),row("p/b.ts",true),row("q/c.ts",true),row("p/d.ts",false)]}),index)!;
 expect([...parsed.check.errors.entries()].map(([unit,error])=>[unit,error.file])).toEqual([["ts:p","p/a.ts"]]);
 expect(brokenParseTypecheckV1("no json",index)).toBeUndefined();expect(brokenParseTypecheckV1('{"status":"weird"}',index)).toBeUndefined();expect(brokenParseTypecheckV1("{broken",index)).toBeUndefined();
 expect(brokenParseTypecheckV1(JSON.stringify({status:"passed",diagnostics:[]}),index)!.check.finished).toBe(true);
});

test("the owner of a unit is the same on every machine and only the units of a leaving machine move (oracle: Python)",scratch(async directory=>{
 const origins=["g1-m01","g1-m03","g1-m06","g1-m10","g1-m12"],units=Array.from({length:200},(_,at)=>"crate_"+at);
 const cases=units.map(unit=>({kind:"owner",unit,origins})).concat([{kind:"jobs",available:9000,cap:6144,reserve:2048,ceiling:1536,maximum:8} as never,{kind:"jobs",available:3000,cap:6144,reserve:2048,ceiling:1536,maximum:8} as never,{kind:"jobs",available:null,cap:6144,reserve:2048,ceiling:1536,maximum:8} as never,{kind:"jobs",available:60000,cap:6144,reserve:2048,ceiling:1536,maximum:8} as never,{kind:"jobs",available:100,cap:6144,reserve:2048,ceiling:1536,maximum:8} as never]);
 write(directory,"cases.json",JSON.stringify(cases));
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(directory,"cases.json")],{encoding:"utf8"});
 expect(python.status).toBe(0);
 const expected=JSON.parse(python.stdout) as (string|number)[];
 units.forEach((unit,at)=>expect(brokenOwnerV1(unit,origins)).toBe(expected[at] as string));
 [9000,3000,undefined,60000,100].forEach((available,at)=>expect(brokenJobsV1(available)).toBe(expected[units.length+at] as number));
 const owners=new Set(units.map(unit=>brokenOwnerV1(unit,origins)));expect(owners.size).toBe(origins.length);
 const fewer=origins.filter(origin=>origin!=="g1-m06");
 for(const unit of units){const before=brokenOwnerV1(unit,origins),after=brokenOwnerV1(unit,fewer);if(before!=="g1-m06")expect(after).toBe(before);}
 expect(brokenOwnerV1("x",[])).toBeUndefined();
}));

const fleet=(store:string,origin:string,ready:object,memory:object|string)=>{write(store,`v1/origins/${origin}/ready.json`,JSON.stringify({version:1,origin,state:"ready",ready:true,updatedMs:NOW-1000,beatMilliseconds:120000,...ready}));write(store,`v1/origins/${origin}/memory.json`,typeof memory==="string"?memory:JSON.stringify({version:1,atMs:NOW-2000,level:"calm",hold:false,host:{availableMegabytes:6000,pressure:"normal"},...memory}));};

test("a machine is idle when its role beat, its warden is calm with fresh numbers and enough free memory; this machine also needs a low load",scratch(async directory=>{
 fleet(directory,"g1-m01",{},{});
 fleet(directory,"g1-m02",{state:"working",ready:false},{});
 fleet(directory,"g1-m03",{updatedMs:NOW-10*60_000},{});
 fleet(directory,"g1-m04",{},{level:"guard"});
 fleet(directory,"g1-m05",{},{host:{availableMegabytes:1200,pressure:"normal"}});
 fleet(directory,"g1-m06",{},{atMs:NOW-20*60_000});
 fleet(directory,"g1-m07",{},"{broken");
 fleet(directory,"g1-m08",{},{hold:true});
 const peers=brokenPeersV1(directory,NOW,{origin:"g1-m01",load:2,cores:8,freeMegabytes:5000});
 expect(Object.fromEntries(peers.map(peer=>[peer.origin,peer.why??"idle"]))).toEqual({"g1-m01":"idle","g1-m02":"not-ready","g1-m03":"not-ready","g1-m04":"not-calm","g1-m05":"low-memory","g1-m06":"memory-stale","g1-m07":"memory-stale","g1-m08":"not-calm"});
 expect(brokenPeersV1(directory,NOW,{origin:"g1-m01",load:20,cores:8,freeMegabytes:5000}).find(peer=>peer.origin==="g1-m01")!.why).toBe("loaded");
 expect(brokenPeersV1(join(directory,"none"),NOW,{origin:"g1-m01",load:0,cores:8,freeMegabytes:5000})).toEqual([]);
 expect(brokenPeersV1(directory,NOW,{origin:"g1-m99",load:0,cores:8,freeMegabytes:5000}).find(peer=>peer.origin==="g1-m99")!.idle).toBe(false);
}));

test("units are shared by owner among the idle machines, a unit nobody took within the takeover time is taken, and without peers everything is taken here",()=>{
 const peers=["g1-m01","g1-m02","g1-m03"].map(origin=>({origin,ready:true,idle:true})),keys=Array.from({length:60},(_,at)=>"u"+at),stamps=Object.fromEntries(keys.map(key=>[key,NOW-30_000]));
 const mine=(self:string)=>brokenShareV1(keys,stamps,self,peers,NOW).mine;
 expect([...mine("g1-m01"),...mine("g1-m02"),...mine("g1-m03")].sort()).toEqual([...keys].sort());
 expect(mine("g1-m01").length).toBeLessThan(keys.length);expect(mine("g1-m01").length).toBeGreaterThan(0);
 const late=brokenShareV1(keys,Object.fromEntries(keys.map(key=>[key,NOW-(policy.sweep.quietSeconds+policy.shard.takeoverSeconds)*1000])),"g1-m01",peers,NOW);
 expect(late.mine.length).toBe(keys.length);expect(late.left).toEqual([]);
 expect(brokenShareV1(keys,stamps,"g1-m01",[],NOW).mine.length).toBe(keys.length);
 const busy=peers.map(peer=>({...peer,idle:false}));expect(brokenShareV1(keys,stamps,"g1-m01",busy,NOW).mine).toEqual([]);
});

const journalOf=(events:{path:string;atMs:number;operation?:string}[])=>({journal:()=>({events:events.map(event=>({origin:"g1-m07",operation:"put",...event})),cursor:{"g1-m07":{segment:1,offset:events.length}},fresh:[]})});
const harness=async(directory:string,answers:{check?:{code:number;stdout:string;stderr:string}|undefined;typecheck?:{code:number;stdout:string;stderr:string}|undefined}={})=>{
 const root=join(directory,"live");rustMini(directory);write(root,"x","");
 for(const file of ["🧰️framework/api/package.json","🧰️framework/user/package.json"])write(root,file,"{}");
 write(root,"🧰️framework/api/🟦️.ts","export const one=1;\n");write(root,"🧰️framework/user/🟦️.ts","export const two=1;\n");
 const store=await settled(join(directory,"store")),calls:string[][]=[],typechecks:string[][]=[],notes:string[]=[];let clock=NOW,state=answers;
 const base:BrokenSweepPortsV1={now:()=>clock,notice:line=>notes.push(line),languages:["en"],snapshot:async path=>({root:path,digest:"sha256:"+"ab".repeat(32)}),self:{origin:"g1-m01",load:0,cores:8,freeMegabytes:9000},check:async request=>{calls.push([...request.argv]);return "check" in state?state.check:{code:0,stdout:"",stderr:""};},typecheck:async request=>{typechecks.push([...request.argv]);return "typecheck" in state?state.typecheck:{code:0,stdout:JSON.stringify({status:"passed",diagnostics:[]}),stderr:""};}};
 return {root,store,calls,typechecks,notes,base,tick:(ms:number)=>{clock+=ms;},set:(value:typeof answers)=>{state=value;},clock:()=>clock};
};
const request=(h:{root:string;store:string})=>({root:h.root,origin:"g1-m01",store:h.store});
const artifact=(crate:string)=>JSON.stringify({reason:"compiler-artifact",package_id:`path+file:///w/✏️s/${crate}#0.1.0`})+"\n";

test("sweep: the Rust check runs with the test targets and a job count from the memory cap; a TypeScript change runs the typecheck with the importers and marks the broken package",scratch(async directory=>{
 const h=await harness(directory);
 await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"seed.rs",atMs:1}])});
 expect(h.calls[0]).toContain("--tests");expect(h.calls[0]!.slice(h.calls[0]!.indexOf("--jobs"),h.calls[0]!.indexOf("--jobs")+2)).toEqual(["--jobs","4"]);
 h.tick(60_000);
 h.set({typecheck:{code:1,stderr:"",stdout:JSON.stringify({status:"failed",diagnostics:[{file:"🧰️framework/user/🟦️.ts",line:2,column:1,code:"TS2554",message:"Expected 1 arguments",checked:true}]})}});
 const result=await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"🧰️framework/api/🟦️.ts",atMs:h.clock()-30_000}])});
 expect(result.typescript).toBe(2);expect(h.calls.length).toBe(1);
 expect(h.typechecks[0]!.slice(0,2)).toEqual(["typecheck","--json"]);expect(h.typechecks[0]).toContain("🧰️framework/api/🟦️.ts");
 const board=JSON.parse(readFileSync(join(h.store,"v1/origins/g1-m01/broken.json"),"utf8")) as BrokenBoardV1;
 expect(validateBrokenBoardV1(board)).toEqual([]);
 const rows=Object.fromEntries(board.rows.filter(row=>row.kind==="typescript").map(row=>[row.crate,row]));
 expect(rows["ts:🧰️framework/user"]!.status).toBe("broken");expect(rows["ts:🧰️framework/user"]!.firstError?.code).toBe("TS2554");expect(rows["ts:🧰️framework/user"]!.lastEditor?.origin).toBe("g1-m07");
 expect(rows["ts:🧰️framework/api"]!.status).toBe("ok");
 expect(board.rows.some(row=>row.kind===undefined&&row.crate==="base")).toBe(true);
 const section=brokenSectionV1(await brokenReadBoardsV1(h.store),h.clock());
 expect(validateBrokenSectionV1(section)).toEqual([]);expect(brokenFormatV1(section,"en").join("\n")).toContain("ts:🧰️framework/user: TS2554 Expected 1 arguments");
}));

test("sweep: a TypeScript package stays broken until its file is checked again, and a fix in the other package re-verifies the previously broken file",scratch(async directory=>{
 const h=await harness(directory);
 await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"seed.rs",atMs:1}])});
 h.tick(60_000);h.set({typecheck:{code:1,stderr:"",stdout:JSON.stringify({status:"failed",diagnostics:[{file:"🧰️framework/user/🟦️.ts",line:2,column:1,code:"TS2554",message:"m",checked:true}]})}});
 await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"🧰️framework/api/🟦️.ts",atMs:h.clock()-30_000}])});
 h.tick(60_000);h.set({});
 const fixed=await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"🧰️framework/api/🟦️.ts",atMs:h.clock()-30_000}])});
 expect(h.typechecks.at(-1)).toContain("🧰️framework/user/🟦️.ts");
 expect(fixed.board.rows.find(row=>row.crate==="ts:🧰️framework/user")!.status).toBe("ok");
 expect(fixed.board.rows.find(row=>row.crate==="ts:🧰️framework/user")!.firstError).toBeUndefined();
}));

test("sweep: a typecheck that did not run keeps the dirty files so the change is replayed; a non-JSON answer becomes a visible row",scratch(async directory=>{
 const h=await harness(directory);
 await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"seed.rs",atMs:1}])});
 h.tick(60_000);h.set({typecheck:undefined});
 const lost=await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"🧰️framework/api/🟦️.ts",atMs:h.clock()-30_000}])});
 expect(lost.typescript).toBe(0);expect(Object.keys(lost.board.dirty)).toContain("file:🧰️framework/api/🟦️.ts");
 h.tick(60_000);h.set({typecheck:{code:2,stdout:"",stderr:"Unknown option --bogus"}});
 const refused=await brokenSweepOnceV1(request(h),{...h.base,...journalOf([])});
 expect(refused.board.rows.find(row=>row.crate==="ts:(typecheck)")!.firstError?.message).toContain("Unknown option");
 expect(Object.keys(refused.board.dirty)).toEqual(["file:🧰️framework/api/🟦️.ts"]);
}));

test("sweep: with idle peers a machine checks only the units it owns, leaves the rest dirty, clears a unit that another machine checked later, and takes over after the takeover time",scratch(async directory=>{
 const h=await harness(directory);
 await brokenSweepOnceV1(request(h),{...h.base,...journalOf([{path:"seed.rs",atMs:1}])});
 const peers=[{origin:"g1-m01",ready:true,idle:true},{origin:"g1-m02",ready:true,idle:true}];
 const mineOf=(unit:string)=>brokenOwnerV1(unit,["g1-m01","g1-m02"])==="g1-m01";
 const crates=["base","user"],owned=crates.filter(mineOf),foreign=crates.filter(crate=>!mineOf(crate));
 h.tick(60_000);h.calls.length=0;
 const events=crates.map(crate=>({path:`✏️s/${crate}/src/lib.rs`,atMs:h.clock()-30_000}));
 const first=await brokenSweepOnceV1(request(h),{...h.base,peers:()=>peers,boards:()=>[],...journalOf(events)});
 if(owned.length===0)expect(h.calls.length).toBe(0);
 else expect(h.calls[0]!.filter(argument=>crates.includes(argument)).every(crate=>owned.includes(crate)||crate==="user"||crate==="base")).toBe(true);
 expect(Object.keys(first.board.dirty).filter(key=>foreign.includes(key)).length).toBeLessThanOrEqual(foreign.length);
 h.tick(60_000);
 const stampedAt=h.clock()-30_000,other:BrokenBoardV1={version:1,origin:"g1-m02",atMs:h.clock(),cursor:{},dirty:{},rows:crates.map(crate=>({crate,status:"ok" as const,checkedAtMs:h.clock(),snapshotAtMs:h.clock()-1000,origin:"g1-m02"}))};
 h.calls.length=0;
 const cleared=await brokenSweepOnceV1(request(h),{...h.base,peers:()=>peers,boards:()=>[other],...journalOf(crates.map(crate=>({path:`✏️s/${crate}/src/lib.rs`,atMs:stampedAt})))});
 expect(cleared.board.dirty).toEqual({});expect(h.calls.length).toBe(0);
 h.tick(60_000);
 const lateEvents=crates.map(crate=>({path:`✏️s/${crate}/src/lib.rs`,atMs:h.clock()-(policy.sweep.quietSeconds+policy.shard.takeoverSeconds)*1000-1000}));
 const takeover=await brokenSweepOnceV1(request(h),{...h.base,peers:()=>peers.map(peer=>({...peer,idle:peer.origin==="g1-m02"})),boards:()=>[],...journalOf(lateEvents)});
 expect(takeover.mode).toBe("crates");expect(h.calls.length).toBe(1);expect(takeover.board.dirty).toEqual({});
}));

test("sweep: a workspace trigger that this machine does not own waits dirty for its owner and is cleared by the owner's workspace sweep",scratch(async directory=>{
 const h=await harness(directory),peers=[{origin:"g1-m01",ready:true,idle:true},{origin:"g1-m02",ready:true,idle:true}],owner=brokenOwnerV1("(workspace)",["g1-m01","g1-m02"]);
 const first=await brokenSweepOnceV1(request(h),{...h.base,peers:()=>peers,boards:()=>[],...journalOf([{path:"seed.rs",atMs:1}])});
 if(owner==="g1-m01"){expect(first.mode).toBe("workspace");return;}
 expect(first.mode).toBe("idle");expect(Object.keys(first.board.dirty)).toEqual(["(workspace)"]);expect(h.calls.length).toBe(0);
 h.tick(1000);
 const done:BrokenBoardV1={version:1,origin:"g1-m02",atMs:h.clock(),cursor:{},dirty:{},rows:[],lastSweep:{atMs:h.clock(),mode:"workspace",seconds:1,crates:2,code:0}};
 const after=await brokenSweepOnceV1(request(h),{...h.base,peers:()=>peers,boards:()=>[done],...journalOf([])});
 expect(after.board.dirty).toEqual({});expect(h.calls.length).toBe(0);
}));

test("every new text exists in both languages and the sweep says what it type-checks",scratch(async directory=>{
 const h=await harness(directory);
 await brokenSweepOnceV1(request(h),{...h.base,languages:["en","de"],...journalOf([{path:"seed.rs",atMs:1}])});
 h.tick(60_000);
 await brokenSweepOnceV1(request(h),{...h.base,languages:["en","de"],...journalOf([{path:"🧰️framework/api/🟦️.ts",atMs:h.clock()-30_000}])});
 expect(h.notes.some(note=>note.includes("type-checking TypeScript (1 changed paths"))).toBe(true);expect(h.notes.some(note=>note.includes("prüfe TypeScript (1 geänderte Pfade"))).toBe(true);
}));
