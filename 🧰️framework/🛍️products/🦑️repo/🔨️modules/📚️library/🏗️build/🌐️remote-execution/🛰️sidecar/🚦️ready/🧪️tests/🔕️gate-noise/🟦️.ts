import{afterAll,expect,test}from"bun:test";
import{chmodSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{READY_TREE_POLICY_V1 as TREE}from"../../🌲️process-tree/🟦️.ts";
import{READY_STAGES_V1 as STAGES,runReadyStageV1}from"../../🟦️.ts";
import{currentLauncherScriptV1}from"../🧫️fixtures/🟦️.ts";

/** 🔕️ Contract: the memory gate of a graph process that is held near its grant prints a census and a relief line with new numbers every cycle; such lines are diagnostics, never progress, so a read that says nothing else is stopped as stalled and never outlives its stage by looking busy. */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`gate-noise-${label}-`));scratch.push(path);return path;};
const posix=process.platform==="win32"?test.skip:test;
const fakeHome=(script:string)=>{const home=temp("home"),bin=join(home,".local","bin");mkdirSync(bin,{recursive:true});writeFileSync(join(bin,"repo"),currentLauncherScriptV1(script));chmodSync(join(bin,"repo"),0o755);return home;};
const policy={...TREE,stallStopMilliseconds:3000,stallMilliseconds:3000};
const census=(language:"en"|"de")=>language==="en"?'echo "graph: heap census at $((340+i)) MB: managed 340 MB, external 290 MB, $((1400000+i)) objects; most numerous: string $((598000+i))"; echo "graph: the process needed $((340+i)) MB live of its grant of 413 MB; collected and shrunk to 340 MB live (peak footprint 639 MB, not an admission figure)"':'echo "Graph: Heap-Zählung bei $((340+i)) MB: verwaltet 340 MB, extern 290 MB, $((1400000+i)) Objekte; am zahlreichsten: string $((598000+i))"; echo "Graph: der Prozess brauchte $((340+i)) MB lebend von seiner Zusage von 413 MB; gesammelt und geschrumpft auf 340 MB lebend (Spitze Fußabdruck 639 MB, keine Aufnahmegröße)"';

for(const language of ["en","de"] as const)posix(`a read that only prints its heap census and grant relief lines (${language}) is stopped as stalled`,async()=>{
 const home=fakeHome(`#!/bin/sh\necho "Planning the selected targets and what they need."\ni=0\nwhile [ $i -lt 400 ]; do i=$((i+1)); ${census(language)}; sleep 0.2; done\nexit 0\n`),began=Date.now();
 const result=await runReadyStageV1({home,root:temp("root"),environment:{},stage:{...STAGES.find(stage=>stage.name==="workspace")!,timeoutMilliseconds:600000},signal:new AbortController().signal,jobs:1,onLine:()=>undefined,tree:policy});
 expect(result.stalled).toBe(true);expect(result.exit).not.toBe(0);expect(Date.now()-began,"stopped long before the script would have ended").toBeLessThan(60000);
},90000);

posix("a read that prints one real line a second is not stopped by the same policy",async()=>{
 const home=fakeHome(`#!/bin/sh\necho "Planning the selected targets and what they need."\ni=0\nwhile [ $i -lt 20 ]; do i=$((i+1)); echo "Reading the project graph slice ($i s): taken $i of 4455."; ${census("en")}; sleep 0.3; done\nexit 0\n`);
 const result=await runReadyStageV1({home,root:temp("root"),environment:{},stage:{...STAGES.find(stage=>stage.name==="workspace")!,timeoutMilliseconds:600000},signal:new AbortController().signal,jobs:1,onLine:()=>undefined,tree:policy});
 expect(result.stalled).toBe(false);expect(result.exit).toBe(0);
},60000);
