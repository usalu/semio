/** 🏷️ Contract: a pause that proved ineffective is remembered by the role of the subject (kind and owner), so the respawn of a slice worker under another pid meets the backoff, and a swap that is not ours (managed share below the law's 25 %) pauses nothing, exactly as it ends nothing. The vector is the journal of run 15: 786 signals, five respawned roots, 1822 MB of ours in 14705 MB of swap and compressed memory.
 * @see ../../🔁️loop/🟦️.ts `withHistory`, ../../🪓️memory-safety/🟦️.ts `decideHostMemorySafetyV1` */
import {expect,test} from "bun:test";
import {HOST_WARDEN_POLICY_V1,wardenPauseRoleKeyV1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import vector from "./🔣️.json";

const policy=HOST_WARDEN_POLICY_V1,host=vector.host as unknown as HostWardenHostV1;
const respawn=(pid:number,nonresident:number):HostWardenSubjectV1=>({...vector.worker,id:`${pid}.hash${pid}`,pid,nonresidentMegabytes:nonresident}) as unknown as HostWardenSubjectV1;

test("every respawned root of the journal has the one role key, another owner or kind has its own",()=>{
 const keys=new Set(vector.roots.map(pid=>wardenPauseRoleKeyV1(respawn(pid,vector.ownedMegabytes.journal))));
 expect([...keys]).toEqual(["slice-worker|repo run activate-bim-react-prototype"]);
 expect(wardenPauseRoleKeyV1({...respawn(1,0),owner:"other"})).not.toBe([...keys][0]);
 expect(wardenPauseRoleKeyV1({...respawn(1,0),kind:"local-unit"})).not.toBe([...keys][0]);
 expect(wardenPauseRoleKeyV1({kind:"k"})).toBe("k|");
});

test("with 1822 MB of 14705 MB ours (12 %, below the managed share) the journal's host pauses nothing and ends nothing, five respawns alike",()=>{
 const subjects=vector.roots.map(pid=>respawn(pid,vector.ownedMegabytes.journal));
 for(const subject of subjects){
  const safety=decideHostMemorySafetyV1(policy,host,[subject],{swapSustained:true,pending:new Map()});
  expect(safety.suspend,String(subject.pid)).toEqual([]);
  expect(safety.terminate,String(subject.pid)).toEqual([]);
 }
});

test("the same host with 4000 MB of ours (27 %, above the managed share) still acts on the critical worker",()=>{
 const safety=decideHostMemorySafetyV1(policy,host,[respawn(65100,vector.ownedMegabytes.ours)],{swapSustained:true,pending:new Map()});
 expect(safety.suspend.length+safety.terminate.length).toBeGreaterThan(0);
});
