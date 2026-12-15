/** 🌫️ Contract (incident 2026-12-15, the readiness build held 6 jobs and 6433 MB for over an hour beside a waiting foreground build): a grant of the class speculative, whatever size it holds, yields to a foreground request that waited `wait.classPreempt.afterMilliseconds` and cannot fit: it is cancelled with a notice, never a grant of the batch or interactive class; before that time and when the request fits, it keeps running.
 * @see ../../🧗️ladder/🟦️.ts
 * @see ../🧗️ladder/🟦️.ts */
import {expect,test} from "bun:test";
import {hostLadderClassV1,planHostClassPreemptionV1,type HostLadderFactsV1,type HostLadderGrantV1} from "../../🧗️ladder/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const rule=(buildPolicy as unknown as {hostCapacity:{wait:{classPreempt:{afterMilliseconds:number;pauseMaximumMilliseconds:number;victimLimit:number}}}}).hostCapacity.wait.classPreempt;
const grant=(id:string,priority:string,chargedMegabytes:number):HostLadderGrantV1=>({id,class:hostLadderClassV1(priority)!,pausable:false,paused:false,admittedAtMs:1,chargedMegabytes,cpu:6});
const facts=(waitedMilliseconds:number,grants:readonly HostLadderGrantV1[],spareMegabytes=583):HostLadderFactsV1=>({spareMegabytes,needMegabytes:2048,missingCores:0,class:"interactive",waitedMilliseconds,grants});

test("the readiness grant of 6 jobs and 6433 MB is cancelled for the foreground request that waited, and nothing else",()=>{
 const verdict=planHostClassPreemptionV1(rule,facts(rule.afterMilliseconds,[grant("ready","speculative",6433),grant("build","batch",4000),grant("view","interactive",2000)]));
 expect(verdict).toMatchObject({kind:"preempt",victims:[{id:"ready",action:"cancel",releasedMegabytes:6433}]});
});

test("it keeps running while the request is young, when the request fits, and when it is the batch class that holds the memory",()=>{
 expect(planHostClassPreemptionV1(rule,facts(rule.afterMilliseconds-1,[grant("ready","speculative",6433)]))).toEqual({kind:"none",reason:"young"});
 expect(planHostClassPreemptionV1(rule,facts(rule.afterMilliseconds,[grant("ready","speculative",6433)],4096))).toEqual({kind:"none",reason:"fits"});
 expect(planHostClassPreemptionV1(rule,facts(rule.afterMilliseconds,[grant("build","batch",6433)]))).toEqual({kind:"none",reason:"short"});
});
