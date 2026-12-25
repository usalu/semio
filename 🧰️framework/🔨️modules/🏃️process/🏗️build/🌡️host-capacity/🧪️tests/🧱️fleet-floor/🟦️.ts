import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {hostFloorMegabytesV1,type HostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import warden from "../../🛡️warden/🧬️schema/🔣️.json" with {type:"json"};
import build from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import table from "./🔣️.json" with {type:"json"};

/** 🧱️ Contract: admission never takes the free memory of a host below the level at which its warden resumes what it stopped, and keeps nothing above it: memory between the two lies unused.
 * @see ../../📏️decision/🟦️.ts hostFloorMegabytesV1 */
const policy=build.hostCapacity as unknown as HostCapacityPolicyV1,find=(node:unknown):Record<string,number>|undefined=>node&&typeof node==="object"?"resumeBasisPoints" in node?node as Record<string,number>:Object.values(node).map(find).find(Boolean):undefined,ladder=find(warden)!;

for(const host of table.hosts)test(`the admission floor of a ${host.totalMegabytes} MB host is the resume level of its warden`,()=>{
 expect(hostFloorMegabytesV1(policy,host)).toBe(host.floorMegabytes);
 using database=new Database(":memory:");
 expect((database.query("SELECT max(?2,min(?3,CAST(?1*?4/10000 AS INTEGER))) AS floor").get(host.totalMegabytes,policy.memory.floorMinimumMegabytes,policy.memory.floorMaximumMegabytes,ladder.resumeBasisPoints!) as {floor:number}).floor).toBe(host.floorMegabytes);
});
