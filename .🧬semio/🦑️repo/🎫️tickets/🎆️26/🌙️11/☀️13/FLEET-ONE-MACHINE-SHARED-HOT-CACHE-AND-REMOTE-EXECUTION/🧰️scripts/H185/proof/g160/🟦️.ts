/** 🚏️ Contract: the queue command takes an operation, derives its dedupe key, class and peak, retries transient refusals itself with the declared back-off (never a failure, a cancel or a memory breach), stops at the declared attempts, honours a cancel during the pause, reports position, what it waits for and an estimate from the measured completion rate, and prints one compact bilingual verdict; the arithmetic equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {QUEUE_RUN_POLICY_V1,formatQueuePositionV1,formatQueueVerdictV1,isTransientQueueExitV1,parseQueueOperationV1,queueBackoffSecondsV1,queueEtaSecondsV1,queueRateV1,runQueuedV1,type QueueRunPortsV1} from "../g158/🟦️.ts";
import fixture from "../g161/🔣️.json";

const python=Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {backoff:number[];rates:(number|null)[];etas:(number|null)[];classes:[string,number][]};})();

test("back-off pauses equal the oracle for attempts 0 to 8",()=>{expect([0,1,2,3,4,5,6,7,8].map(queueBackoffSecondsV1)).toEqual(expected.backoff);});
test("measured rates equal the oracle",()=>{fixture.completions.forEach((row,at)=>{const rate=queueRateV1(row);expect(rate===undefined?null:Math.round(rate*100)/100).toBe(expected.rates[at]===null?null:Math.round(expected.rates[at]!*100)/100);});});
test("estimates equal the oracle",()=>{fixture.etas.forEach((row,at)=>{const eta=queueEtaSecondsV1(row.position,queueRateV1(fixture.completions[row.rate]!));expect(eta===undefined?null:eta).toBe(expected.etas[at]!);});});
test("classes and default peaks equal the oracle",()=>{fixture.operations.forEach((tokens,at)=>{const row=parseQueueOperationV1(tokens)!;expect([row.class,row.peakMegabytes]).toEqual(expected.classes[at]!);});});

test("the key is the canonical operation and the command runs repo; an empty operation is refused",()=>{
 const one=parseQueueOperationV1(["test","  core:build "]),two=parseQueueOperationV1(["test","core:build"]);
 expect(one!.key).toBe("repo test core:build");expect(one!.key).toBe(two!.key);expect(one!.command).toEqual(["repo","test","core:build"]);
 expect(parseQueueOperationV1([])).toBeUndefined();expect(parseQueueOperationV1(["  "])).toBeUndefined();
});

const harness=(exits:readonly string[],signal?:AbortSignal)=>{
 let at=0,clock=1000;const lines:string[]=[],pauses:number[]=[];
 const ports:QueueRunPortsV1={attempt:async()=>{const exit=exits[Math.min(at++,exits.length-1)]!;clock+=500;return{exit,shared:false,ranMilliseconds:200};},now:()=>clock,sleep:async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;},write:line=>{lines.push(line);},...signal===undefined?{}:{signal}};
 return {ports,lines,pauses,attempts:()=>at};
};

test("a transient refusal is retried with the declared back-off and then succeeds, with no loop written by the caller",async()=>{
 const run=harness(["runner-lost","expired","ok"]),result=await runQueuedV1("en",run.ports);
 expect(result.ok).toBe(true);expect(result.attempts).toBe(3);expect(run.pauses).toEqual([2000,5000]);expect(run.lines.length).toBe(2);expect(run.lines[0]).toContain("trying again in 2 s");
});

test("a failure, a memory breach and a cancel are answers: one attempt, no retry",async()=>{
 for(const exit of ["failed","memory-exceeded","cancelled"]){const run=harness([exit]),result=await runQueuedV1("en",run.ports);expect(result.attempts).toBe(1);expect(result.ok).toBe(false);expect(run.pauses).toEqual([]);}
});

test("the attempts are bounded by the declared maximum and the last refusal is reported",async()=>{
 const run=harness(["runner-lost"]),result=await runQueuedV1("de",run.ports);
 expect(result.attempts).toBe(QUEUE_RUN_POLICY_V1.maximumAttempts);expect(run.pauses.length).toBe(QUEUE_RUN_POLICY_V1.maximumAttempts-1);expect(run.lines.at(-1)).toContain("kein weiterer Versuch");expect(result.ok).toBe(false);
});

test("a cancel during the pause ends the run at once and starts no further attempt",async()=>{
 const controller=new AbortController(),run=harness(["runner-lost"],controller.signal),ports={...run.ports,sleep:async()=>{controller.abort();}},result=await runQueuedV1("en",ports);
 expect(result.exit).toBe("cancelled");expect(run.attempts()).toBe(1);
});

test("the position line says position, what it waits for and the estimate; without a rate it says so",()=>{
 const rate=queueRateV1(fixture.completions[3]!)!;
 const en=formatQueuePositionV1("en",{position:3,total:5,running:2,ratePerMinute:rate}),de=formatQueuePositionV1("de",{position:3,total:5,running:2,ratePerMinute:rate});
 expect(en).toContain("position 3 of 5");expect(en).toContain("2 running job(s)");expect(en).toContain("about 90 s");expect(de).toContain("Platz 3 von 5");expect(de).toContain("etwa 90 s");
 expect(formatQueuePositionV1("en",{position:1,total:1,running:0})).toContain("no measured rate yet");
});

test("the verdict is one compact line in both languages",()=>{
 const facts={ok:true,key:"repo test core:build",waitedMilliseconds:12400,ranMilliseconds:40100,attempts:2,shared:true};
 expect(formatQueueVerdictV1("en",facts)).toBe("OK repo test core:build: waited 12 s, ran 40 s, 2 attempt(s), shared run");
 expect(formatQueueVerdictV1("de",{...facts,ok:false,shared:false})).toBe("FAILED repo test core:build: gewartet 12 s, gelaufen 40 s, 2 Versuch(e)");
 expect(isTransientQueueExitV1("expired")).toBe(true);expect(isTransientQueueExitV1("failed")).toBe(false);
});
