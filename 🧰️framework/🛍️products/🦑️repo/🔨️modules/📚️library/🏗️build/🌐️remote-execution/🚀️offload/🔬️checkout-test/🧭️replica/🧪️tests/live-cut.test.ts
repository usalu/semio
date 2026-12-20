import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutTestBehindDetailV1,checkoutTestCoversV1} from "../../📐️policy/🟦️.ts";
import {fleetCheckoutReplicaV1} from "../🟦️.ts";
import {replicaCutPathV1} from "../../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts";

/** ✂️ The worker answers the revision check from the live cut of its replica, never from the published attestation, and names both cuts when it is behind. */
test("the replica cut is the live record: fresh serves, stale or missing is unknown",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-live-cut-")),store=join(root,"store");
 try{
  mkdirSync(join(root,".cache","f"),{recursive:true});
  writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m03",groupId:"g1",storeRoot:store,key:"k"}));
  mkdirSync(join(store,"v1","origins","g1-m03"),{recursive:true});
  writeFileSync(join(store,"v1","origins","g1-m03","attest.json"),JSON.stringify({version:1,originId:"g1-m03",cursors:{"g1-m02":{segment:1,bytes:1}}}));
  let clock=1_000_000;
  const replica=fleetCheckoutReplicaV1(root,()=>clock)!;
  expect(await replica.cut(),"no live record: unknown, even though an attestation exists").toBeUndefined();
  writeFileSync(replicaCutPathV1(root),JSON.stringify({version:1,origin:"g1-m03",wallMs:clock-1000,cursors:{"g1-m02":{segment:1,bytes:99}}}));
  expect(await replica.cut()).toEqual({"g1-m02":{segment:1,bytes:99}});
  clock+=60_000;
  expect(await replica.cut(),"a stale record is never served").toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the behind detail names the cut of the requester and the cut of the replica per origin",()=>{
 const need={"g1-m02":{segment:120,bytes:824809},"g1-server":{segment:1484,bytes:5}},have={"g1-m02":{segment:120,bytes:820569}};
 const covers=checkoutTestCoversV1(need,have);
 expect(checkoutTestBehindDetailV1(need,have,covers.behind)).toBe("g1-m02 120:824809 > 120:820569, g1-server 1484:5 > -");
 expect(checkoutTestBehindDetailV1(need,undefined)).toBe("g1-m02 120:824809 > ?, g1-server 1484:5 > ?");
});
