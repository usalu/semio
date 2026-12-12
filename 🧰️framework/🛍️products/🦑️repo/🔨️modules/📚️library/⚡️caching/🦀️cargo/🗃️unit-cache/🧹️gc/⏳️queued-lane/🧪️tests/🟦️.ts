/** 🧪️ Contract: a lane whose workspace has a command queued in the disk ledger is live for every collector until that command is released, so the units a build finished survive the wait for room; the lane of another workspace stays collectable.
 * @see ../../🧱️units/🟦️.ts
 * @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🧪️tests/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {openDiskReservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {lanePathsV1,workspaceKeyV1} from "../../../🧵️lane/🟦️.ts";
import {profileLivePortV1,queuedWorkspaceKeysV1} from "../../🧱️units/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("a lane is live while a command of its workspace waits in the disk ledger and collectable again once it is released",()=>{
 const base=mkdtempSync(join(tmpdir(),"queued-lane-"));roots.push(base);
 const store=join(base,"store"),capacity=join(base,"capacity"),root=join(store,"u"),workspace=join(base,"checkout"),sub=join(workspace,"crates","a");
 const lane=(id:string,key:string)=>{const paths=lanePathsV1(root,id);mkdirSync(dirname(paths.metadata),{recursive:true});writeFileSync(paths.metadata,JSON.stringify({workspace:key,crateKey:"c"}));return {buildDirectory:paths.base,profileDirectory:join(paths.base,"prototype"),profile:"prototype"};};
 const mine=lane("pmine1",workspaceKeyV1(workspace)),other=lane("pother",workspaceKeyV1(join(base,"elsewhere"))),live=()=>profileLivePortV1(store,Date.now(),capacity);
 expect(live()(mine),"no ledger: collectable").toBe(false);
 const queued=openDiskReservationV1(capacity,{operation:"cargo",image:"rust",workspace:sub,expectedBytes:1,usedBytes:0,nowMs:Date.now()});
 expect(queuedWorkspaceKeysV1(Date.now(),capacity).has(workspaceKeyV1(workspace)),"the keys include every directory above the command").toBe(true);
 expect(live()(mine),"queued: live").toBe(true);
 expect(live()(other),"another workspace is not protected").toBe(false);
 queued.release(undefined);
 expect(live()(mine),"released: collectable again").toBe(false);
});
