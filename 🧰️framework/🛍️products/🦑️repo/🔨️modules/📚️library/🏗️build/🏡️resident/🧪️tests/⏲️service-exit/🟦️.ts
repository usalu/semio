/** ⏲️ Contract: a closed service process ends: leftover background work (a store collection, a sweep, a ref'd timer) keeps it alive at most the exit grace, after which it ends with the code of the service; a process with nothing left ends at once with that code, the grace never delays it. Observed on real child processes by their exit status and wall time. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const module=fileURLToPath(new URL("../../🏗️composition/🌐️host/🟨️.mjs",import.meta.url));
const child=(lingering:boolean,graceMilliseconds:number)=>{
 const began=performance.now(),result=spawnSync(process.execPath,["-e",`const{armServiceExitV1}=await import(${JSON.stringify(module)});${lingering?"setInterval(()=>{},1000);":""}process.exitCode=75;armServiceExitV1(75,{graceMilliseconds:${graceMilliseconds}});`],{encoding:"utf8",timeout:60000});
 return{status:result.status,stderr:result.stderr,milliseconds:performance.now()-began};
};

test("the authored grace is a bound of about a minute: long enough for the teardown of the hosted cache, short against a service that lingers for hours",()=>{
 expect(HOST_POLICY_V1.exitGraceMilliseconds).toBeGreaterThanOrEqual(30_000);expect(HOST_POLICY_V1.exitGraceMilliseconds).toBeLessThanOrEqual(120_000);
});

test("a closed service whose leftover work holds the event loop ends with its code once the grace passed",()=>{
 const row=child(true,300);
 expect(row.status,row.stderr).toBe(75);expect(row.milliseconds).toBeLessThan(20_000);
});

test("a closed service with nothing left ends at once with its code: the armed timer never holds the process",()=>{
 const row=child(false,30_000);
 expect(row.status,row.stderr).toBe(75);expect(row.milliseconds).toBeLessThan(20_000);
});
