import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {requireHeldSuccessorV1,successorPredecessorId} from "./held-successor-guard.ts";

test("successor accepts only the observed complete failure and rejects ambiguous evidence",()=>{
 const packages=Array.from({length:6},(_,i)=>`component-${i}`),run={id:successorPredecessorId,pid:87601,state:"failed",exitCode:1,startedAtMs:100,command:"watch-held-release.ts --after-compile-failure --refresh-path-lock --after-held"};
 const capture={schema:"semio.cargo.capture/v1",version:1,exit:{capacity:"none",signal:null,status:101},command:["build","--keep-going","--target","wasm32-wasip2","--profile","release","--manifest-path","🌎️hub/Cargo.toml",...packages.flatMap(name=>["-p",name])]};
 const lines=["error[E0433]: cannot find `ScopedTransitionRowComparison` in `causal`","error[E0425]: cannot find type `ScopedTransitionRowComparison` in module `semio_os_spr::causal`","error: could not compile `semio-os-store-engine-derived` (lib) due to 2 previous errors; 16 warnings emitted"];
 const cases=[{name:"exact",run,capture,mtime:100,lines,valid:true},{name:"running",run:{...run,state:"running"},capture,mtime:100,lines,valid:false},{name:"wrong-run",run:{...run,pid:1},capture,mtime:100,lines,valid:false},{name:"stale-capture",run,capture,mtime:99,lines,valid:false},{name:"cancelled",run,capture:{...capture,exit:{...capture.exit,signal:"SIGINT"}},mtime:100,lines,valid:false},{name:"duplicate-owner",run,capture,mtime:100,lines:[...lines,lines[2]],valid:false},{name:"extra-owner",run,capture,mtime:100,lines:[...lines,"error: could not compile `other`"],valid:false},{name:"duplicate-diagnostic",run,capture,mtime:100,lines:[...lines,lines[0]],valid:false},{name:"duplicate-package",run,capture:{...capture,command:[...capture.command,"-p",packages[0]]},mtime:100,lines,valid:false}];
 using db=new Database(":memory:");const oracle=db.query("select count(*)=3 and count(distinct value)=3 as valid from json_each(?1)");
 for(const row of cases){const invoke=()=>requireHeldSuccessorV1(row.run,row.capture,row.mtime,row.lines.join("\n"),packages);if(row.valid)expect(invoke,row.name).not.toThrow();else expect(invoke,row.name).toThrow();if(row.name==="exact"||row.name==="duplicate-owner"||row.name==="duplicate-diagnostic")expect((oracle.get(JSON.stringify(row.lines)) as {valid:number}).valid).toBe(Number(row.valid));}
});

test("successor accepts the recorded terminal wrapper error once", () => {
 const packages=Array.from({length:6},(_,i)=>`component-${i}`);
 const run={id:successorPredecessorId,pid:87601,state:"failed",exitCode:1,startedAtMs:100,command:"watch-held-release.ts --after-compile-failure --refresh-path-lock --after-held"};
 const capture={schema:"semio.cargo.capture/v1",version:1,exit:{capacity:"none",signal:null,status:101},command:["build","--keep-going","--target","wasm32-wasip2","--profile","release","--manifest-path","🌎️hub/Cargo.toml",...packages.flatMap(name=>["-p",name])]};
 const diagnostics=["error[E0433]: cannot find `ScopedTransitionRowComparison` in `causal`","error[E0425]: cannot find type `ScopedTransitionRowComparison` in module `semio_os_spr::causal`","error: could not compile `semio-os-store-engine-derived` (lib) due to 2 previous errors; 16 warnings emitted"];
 const wrapper="error: Held release retry exited 101";
 const verify=(lines: string[])=>requireHeldSuccessorV1(run,capture,100,lines.join("\n"),packages);
 expect(()=>verify([...diagnostics,"137 |   await guest.exited;",wrapper,"Bun v1.4.2 (macOS arm64)"])).not.toThrow();
 expect(()=>verify([...diagnostics,wrapper,wrapper])).toThrow();
 expect(()=>verify([wrapper,...diagnostics])).toThrow();
 expect(()=>verify([...diagnostics,wrapper,"error: further compiler error"])).toThrow();
 expect(()=>verify([...diagnostics,"error: Held release retry exited 130"])).toThrow();
});


test("locked refusal admits only the exact cold predecessor and no compiler work",async()=>{
 const {requireLockedRefusalV1,lockedPredecessorId,lockedPredecessorCommand,lockedPackages}=await import("./held-successor-guard.ts");
 const {resolve}=await import("node:path");
 const root=resolve("."), packages=[...lockedPackages];
 const original=["cargo","--store=shared","--configuration=release","--parallelism=1","--capture=original","--","build","--keep-going","--locked","--manifest-path","🌎️hub/Cargo.toml","--target","wasm32-wasip2","--config","profile.toml",...packages.flatMap(name=>["-p",name])];
 const refusal=`error: cannot update the lock file ${resolve(root,"🌎️hub/Cargo.lock")} because --locked was passed to prevent this`;
 const run={id:lockedPredecessorId,pid:5050,state:"failed",exitCode:1,startedAtMs:100,finishedAtMs:101,command:lockedPredecessorCommand,firstFailure:{kind:"bun-test",line:refusal}};
 const capture={schema:"semio.cargo.capture/v1",version:1,sourceRoot:root,exit:{capacity:"none",signal:null,status:101},graph:null,observation:null,receipt:null,diagnostics:{errors:0,refusedUnits:0,rows:[],truncated:false,warnings:0},command:["build","-j","1",...original.slice(original.indexOf("build")+1),"--profile","release","--config=profile.release.opt-level=3"]};
 const output=refusal+"\nerror: Held release retry exited 101\n";
 const cases=[
  {name:"exact",run,capture,mtime:100,output,valid:true},
  {name:"running",run:{...run,state:"running"},capture,mtime:100,output,valid:false},
  {name:"wrong pid",run:{...run,pid:1},capture,mtime:100,output,valid:false},
  {name:"wrong command",run:{...run,command:run.command+" --other"},capture,mtime:100,output,valid:false},
  {name:"stale",run,capture,mtime:99,output,valid:false},
  {name:"cancelled",run,capture:{...capture,exit:{...capture.exit,signal:"SIGINT"}},mtime:100,output,valid:false},
  {name:"compiled unit",run,capture:{...capture,graph:{units:[{}]}},mtime:100,output,valid:false},
  {name:"compiler diagnostic",run,capture:{...capture,diagnostics:{...capture.diagnostics,errors:1}},mtime:100,output,valid:false},
  {name:"compiler log",run,capture,mtime:100,output:"   Compiling evil v1\n"+output,valid:false},
  {name:"extra error",run,capture,mtime:100,output:output+"error[E0308]: bad\n",valid:false},
  {name:"wrong path",run,capture,mtime:100,output:output.replace("Cargo.lock","Other.lock"),valid:false},
  {name:"unlocked capture",run,capture:{...capture,command:capture.command.filter(x=>x!=="--locked")},mtime:100,output,valid:false},
  {name:"extra package",run,capture:{...capture,command:[...capture.command,"-p","evil"]},mtime:100,output,valid:false},
 ];
 using db=new Database(":memory:");const oracle=db.query("select json_array_length(?1)=0 as clean");
 for(const row of cases){const invoke=()=>requireLockedRefusalV1(row.run,row.capture,row.mtime,row.output,original,root);if(row.valid)expect(invoke,row.name).not.toThrow();else expect(invoke,row.name).toThrow();}
 expect((oracle.get(JSON.stringify(capture.diagnostics.rows)) as {clean:number}).clean).toBe(1);
});


test("locked refusal retry preserves the exact build while changing only custody, capture and outer lock preparation",async()=>{
 const {lockedRefusalRetryArgsV1,lockedPackages}=await import("./held-successor-guard.ts");
 const original=["cargo","--store=shared","--configuration=release","--parallelism=1","--capture=old","--","build","--keep-going","--locked","--manifest-path","🌎️hub/Cargo.toml","--target","wasm32-wasip2",...lockedPackages.flatMap(name=>["-p",name])];
 const result=lockedRefusalRetryArgsV1(original,"old","next");
 expect(result).toEqual(["cargo","--store=shared","--configuration=release","--parallelism=1","--hold","--capture=next","--","build","--keep-going","--manifest-path","🌎️hub/Cargo.toml","--target","wasm32-wasip2",...lockedPackages.flatMap(name=>["-p",name])]);
 expect(original).toContain("--locked");expect(()=>lockedRefusalRetryArgsV1(original,"old","old")).toThrow();expect(()=>lockedRefusalRetryArgsV1([...original,"--locked"],"old","next")).toThrow();
});
