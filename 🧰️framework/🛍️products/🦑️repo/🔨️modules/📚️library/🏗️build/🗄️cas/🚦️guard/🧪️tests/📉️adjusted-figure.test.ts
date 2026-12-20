/** 📉️ Contract: a slice that frees objects corrects the figure the guard decides by without wiping what the guard has admitted since the last walk (the base moves by the freed bytes, `admitted` stays), also when the slice runs in another process, a really new walk starts the guard again from its figure, and a free that ended before a walk ended is not taken off twice.
 * @see ../../🧹️collector/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {adjustCasMeasurementV1,casUsageHintPathV1,readCasUsageHintV1,recordCasMeasurementV1} from "../../🧹️collector/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const MiB=1048576,T=1_900_000_000_000,policy={...CAS_POLICY_V1,capBytes:100*MiB,minimumCapBytes:1,touchGranularityMs:0,minAgeMs:0};
const store=(measured:number):string=>{const root=mkdtempSync(join(tmpdir(),"cas-adjust-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(casUsageHintPathV1(root),JSON.stringify({version:1,bytes:1,atMs:T-5000,measuredBytes:measured*MiB,measuredAtMs:T-1000}));return root;};
const clock=()=>{const time={now:T};return {time,now:()=>time.now};};
const decide=async(guard:ReturnType<typeof createCasGuardV1>,mib:number)=>(await guard.admit(mib*MiB)).action;
const child=async(script:string):Promise<string>=>{const run=Bun.spawn([process.execPath,"-e",script],{stdout:"pipe",stderr:"pipe"});const [out,err,status]=await Promise.all([new Response(run.stdout).text(),new Response(run.stderr).text(),run.exited]);expect(status,err).toBe(0);return out;};
const collector=new URL("../../🧹️collector/🟦️.ts",import.meta.url).href;

test("a guard that admitted 5 MiB and then reads a slice of 2 MiB reports base plus 3 MiB, also when the slice runs in another process",async()=>{
 resetCasGuardsV1();
 const root=store(80),{time,now}=clock(),guard=createCasGuardV1({root,policy,now,partition:()=>undefined});
 expect(await decide(guard,0)).toBe("allow");guard.account(5*MiB);
 await child(`import {adjustCasMeasurementV1} from ${JSON.stringify(collector)};console.log(await adjustCasMeasurementV1(${JSON.stringify(root)},${2*MiB},${T+10}));`);
 time.now=T+100;
 expect(await decide(guard,6)).toBe("allow");
 expect(await decide(guard,8)).toBe("collect-background");
 expect((await readCasUsageHintV1(root))).toMatchObject({bytes:78*MiB,atMs:T-1000,freedBytes:2*MiB});
 resetCasGuardsV1();
 const fresh=createCasGuardV1({root,policy,now,partition:()=>undefined});
 expect(await decide(fresh,12)).toBe("allow");expect(await decide(fresh,13)).toBe("collect-background");
});

test("a second slice adds to the first, and a figure measured anew starts the guard again from it",async()=>{
 resetCasGuardsV1();
 const root=store(80),{time,now}=clock(),guard=createCasGuardV1({root,policy,now,partition:()=>undefined});
 await decide(guard,0);guard.account(5*MiB);
 expect(await adjustCasMeasurementV1(root,MiB,T+10)).toBe(true);time.now=T+20;await decide(guard,0);
 expect(await adjustCasMeasurementV1(root,MiB,T+30)).toBe(true);time.now=T+40;
 expect(await decide(guard,6)).toBe("allow");expect(await decide(guard,8)).toBe("collect-background");
 expect(await recordCasMeasurementV1(root,60*MiB,T+500)).toBe(true);time.now=T+600;
 expect(await decide(guard,29)).toBe("allow");expect(await decide(guard,31)).toBe("collect-background");
 expect(JSON.parse(readFileSync(casUsageHintPathV1(root),"utf8")).measuredFreedBytes).toBeUndefined();
});

test("a free that ended before the measurement was taken changes nothing",async()=>{
 const root=store(80);
 expect(await adjustCasMeasurementV1(root,2*MiB,T-2000)).toBe(false);expect(await adjustCasMeasurementV1(root,2*MiB,T-1000)).toBe(false);
 expect(await readCasUsageHintV1(root)).toMatchObject({bytes:80*MiB});
});

test("a walk that runs while a slice frees: what the walk saw is not taken off a second time",async()=>{
 resetCasGuardsV1();
 const root=store(80),{time,now}=clock();let release!:()=>void;const gate=new Promise<void>(done=>{release=done;});
 const guard=createCasGuardV1({root,policy,now,partition:()=>undefined,usage:async()=>{await gate;return 78*MiB;}});
 await decide(guard,0);
 const walking=guard.remeasure();
 expect(await adjustCasMeasurementV1(root,2*MiB,T+50)).toBe(true);
 time.now=T+200;release();await walking;
 expect(await readCasUsageHintV1(root)).toMatchObject({bytes:78*MiB});
 time.now=T+300;
 expect(await decide(guard,11)).toBe("allow");expect(await decide(guard,13)).toBe("collect-background");
});
