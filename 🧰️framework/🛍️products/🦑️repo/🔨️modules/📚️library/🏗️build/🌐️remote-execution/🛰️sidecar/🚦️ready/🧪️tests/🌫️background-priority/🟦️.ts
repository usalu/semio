import {expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_POLICY_V1 as P,READY_STAGES_V1 as STAGES,readyStageCommandV1} from "../../🟦️.ts";
import launcherPolicy from "../../../../../../../🚀️launcher/🔖️current/🔣️.json" with {type:"json"};

/** 🌫️ Contract (incident 2026-12-15, the warming build of the probes held a run-many grant of 6 jobs and 6433 MB for over an hour and starved foreground builds): the `workspace` stage is background work nobody waits for, so it asks the capacity gate in the class `speculative` (served last, yielding to a waiting foreground request, first victim of the memory warden), while every stage that makes the worker ready keeps the class of the policy.
 * @see ../../🧬️schema/🔣️.json (`Stages`, `Policy.capacityPriority`) */
const home=mkdtempSync(join(tmpdir(),"ready-priority-")),bin=join(home,".local","bin");
mkdirSync(bin,{recursive:true});writeFileSync(join(bin,"repo"),`#!/bin/sh\n[ "$1" = "--version" ] && { echo "repo launcher ${launcherPolicy.minimumLauncher}"; exit 0; }\n`);chmodSync(join(bin,"repo"),0o755);
const environment=(name:string):string|undefined=>{const command=readyStageCommandV1(STAGES.find(stage=>stage.name===name)!,"/checkout",home,{PATH:"/bin"});expect(command).toBeDefined();return command!.env[P.capacityPriorityEnvironment];};

test("the workspace stage declares the class speculative and asks the gate in it",()=>{
 expect(STAGES.find(stage=>stage.name==="workspace")?.capacityPriority).toBe("speculative");
 expect(environment("workspace")).toBe("speculative");
});

test("only the workspace stage is speculative, every other stage keeps the class of the policy",()=>{
 expect(STAGES.filter(stage=>stage.capacityPriority!==undefined).map(stage=>stage.name)).toEqual(["workspace"]);
 for(const stage of STAGES.filter(row=>row.name!=="workspace"))expect(environment(stage.name)).toBe(P.capacityPriority);
 expect(P.capacityPriority).toBe("batch");
});
