import {TEST_WARDEN_DOORS_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🎛️policy/🟦️.ts";
/** 🛟️ Contract: the graph service holds a standing infrastructure claim at the warden for its own process and its parent, sized from the largest resident set it has seen (never below the declared minimum), refreshed on every tick and removed at shutdown; a claimed service is not a subject without a grant, is never suspended, is not over its grant, and is cancelled only at severe danger once every other cancellable subject is suspended or gone (the shared decision cases of the warden oracle).
 * @see ../../🏛️service/🌐️host/🟨️.mjs
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {standingServiceClaimV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {applyWardenClaimsV1,unadmittedWardenRootsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {claimHostWardenSubjectV1,readHostWardenClaimsV1,releaseHostWardenClaimV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

test("the claim is the larger of the minimum and 1.5 times the resident peak, per pid, infrastructure, and it is removed again",()=>{
 const calls:{pid:number;claim:Record<string,unknown>}[]=[],released:number[]=[];let resident=200;
 const standing=standingServiceClaimV1({pids:[4242,4242,1,4243],resident:()=>resident,claim:(pid,claim)=>{calls.push({pid,claim});},release:pid=>{released.push(pid);}});
 expect(standing.tick()).toBe(HOST_POLICY_V1.serviceStandingGrant.minimumMegabytes);
 resident=2000;expect(standing.tick()).toBe(3000);resident=300;expect(standing.tick()).toBe(3000);
 expect(calls.length).toBe(6);expect(new Set(calls.map(call=>call.pid))).toEqual(new Set([4242,4243]));
 expect(calls.every(call=>call.claim.infrastructure===true&&call.claim.stopped===false&&call.claim.owner==="graph-service")).toBe(true);
 standing.release();expect(released.sort()).toEqual([4242,4243]);
});

test("through the real claim files: a fresh claim makes the process infrastructure, never suspendable, and no root without a grant; without it the same process is the unadmitted root the warden ended",()=>{
 const directory=mkdtempSync(join(tmpdir(),"standing-claim-")),now=Date.now();
 try{
  const subject={id:"p201",pid:201,kind:"bun-eval",rank:50,elapsedSeconds:900,megabytes:179,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,admission:{}} as never;
  const rows=[{pid:201,parent:1,start:"s",command:"bun --eval x",memoryKilobytes:179*1024,stopped:false,elapsedSeconds:900}] as never;
  expect(unadmittedWardenRootsV1(rows,[subject],[],undefined,TEST_WARDEN_DOORS_V1).length).toBe(1);
  claimHostWardenSubjectV1(201,{grantMegabytes:1536,stopped:false,owner:"graph-service",infrastructure:true},directory,now);
  const claimed=applyWardenClaimsV1([subject],readHostWardenClaimsV1(directory,now),now)[0]!;
  expect(claimed).toMatchObject({grantMegabytes:1536,infrastructure:true,lastResort:true,canSuspend:false});
  expect(unadmittedWardenRootsV1(rows,[claimed],[],undefined,TEST_WARDEN_DOORS_V1).length).toBe(0);
  releaseHostWardenClaimV1(201,directory);expect(readHostWardenClaimsV1(directory,now).size).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
