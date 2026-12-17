import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {collectStaleDaemonV1,staleDaemonDecisionV1} from "../🔄️stale-daemon/🟦️.ts";
import fixture from "./stale-daemon.json";

test("the stale-daemon decision and exact recheck agree with the independent oracle",async()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{input:JSON.stringify({daemons:fixture}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const rows=JSON.parse(result.stdout).daemons;
 const facts=fixture.map(f=>({...f,beat:f.beat??undefined,startOf:f.startOf??undefined,attest:{...f.attest,pending:f.attest.pending??undefined}}));
 expect(facts.map(staleDaemonDecisionV1)).toEqual(rows);
 const ready=facts[0]!,beat=ready.beat!;
 let terminations=0,reads=0,changed=false;
 const ports={now:()=>ready.nowMs,beat:()=>{reads++;return changed&&reads>1?{...beat,startMs:beat.startMs+1}:beat;},alive:()=>true,startOf:()=>ready.startOf,self:()=>false,attest:()=>ready.attest,terminate:async (owner:typeof beat)=>{expect(owner).toEqual(beat);terminations++;return true;}};
 const dry=await collectStaleDaemonV1(ports,{dryRun:true,report:()=>{}});
 expect(dry.items?.[0]?.reason).toBe("daemon-candidate-ready");
 expect(terminations).toBe(0);
 changed=true;reads=0;
 const refused=await collectStaleDaemonV1(ports,{dryRun:false,report:()=>{}});
 expect(refused.kept?.[0]?.reason).toBe("daemon-observation-changed");
 expect(terminations).toBe(0);
 changed=false;reads=0;
 const retired=await collectStaleDaemonV1(ports,{dryRun:false,report:()=>{}});
 expect(retired.items).toEqual(dry.items);
 expect(terminations).toBe(1);
});
