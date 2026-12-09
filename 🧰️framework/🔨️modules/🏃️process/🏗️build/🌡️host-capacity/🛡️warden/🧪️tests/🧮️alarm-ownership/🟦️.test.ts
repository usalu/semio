/** 🧮️ Contract: every warden alarm carries the numbers its kill is audited against (compressed, swapped, their sum, the owned part and the share), and the share equals the one the ownership rule decides on.
 * @see ../../🟦️.ts `ownershipHostWardenV1`, ../../🧬️schema/🔣️.json (`Ownership`) */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {HOST_WARDEN_POLICY_V1,buildHostWardenAlarmV1,ownershipHostWardenV1,type HostWardenHostV1} from "../../🟦️.ts";
import {compressedOwnedV1} from "../../🌊️pressure/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import vector from "./🔣️.json";

const host=vector.host as unknown as HostWardenHostV1,decision={guardMegabytes:1638,dangerMegabytes:819,headroomMegabytes:3681,headroomGuardMegabytes:3440,headroomDangerMegabytes:2048};

test("the ownership of today's host is 2087 of 13436 MB (15.5 %), the denominator is compressed plus swapped",()=>{
 expect(ownershipHostWardenV1(host)).toEqual(vector.expected as never);
 expect(ownershipHostWardenV1({compressedMegabytes:null,swapUsedMegabytes:null,compressedOwnedMegabytes:null})).toEqual({compressedMegabytes:0,swapMegabytes:0,backingMegabytes:0,ownedMegabytes:null,ownedShareBasisPoints:null});
 expect(ownershipHostWardenV1({...host,compressedOwnedMegabytes:undefined}).ownedShareBasisPoints).toBeNull();
});

test("the share agrees with the rule: below 25 % is not ours, 30 % is",()=>{
 for(const [owned,ours] of [[host,false],[{...host,...vector.thirty},true]] as const){
  const share=ownershipHostWardenV1(owned).ownedShareBasisPoints!;
  expect(share>=HOST_WARDEN_POLICY_V1.memoryOwnedShareBasisPoints).toBe(ours);
  expect(compressedOwnedV1(HOST_WARDEN_POLICY_V1,owned)).toBe(ours);
 }
 expect(ownershipHostWardenV1({...host,...vector.thirty}).ownedShareBasisPoints).toBe(vector.thirtyShareBasisPoints);
});

test("a cancel alarm carries the ownership and validates against the alarm schema",()=>{
 const alarm=buildHostWardenAlarmV1({atMs:1,observed:false,level:"danger",action:{action:"cancel",id:"7975.3003dc87",reason:"danger"},subject:vector.subject as never,host,decision:{...decision,trigger:"swap-ceiling"}});
 expect(alarm.host.ownership).toEqual(vector.expected as never);
 const ajv=new Ajv({strict:false}),validate=ajv.compile({...schema,$ref:"#/definitions/Alarm"} as never);
 expect(validate(JSON.parse(JSON.stringify(alarm))),JSON.stringify(validate.errors)).toBe(true);
});
