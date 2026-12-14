import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {ownProcessIdentityV1,processIdentityForPidV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {tryClaimV1} from "../../../🔒️lock/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {LANE_OWNER_VARIABLE_V1,LaneLostErrorV1,assertLaneOwnedV1,laneOwnerTextV1,laneOwnershipOfV1,laneOwnershipV1,parseLaneOwnerV1} from "../🟦️.ts";

/** 🔐️ Contract: every writer into a pooled lane (a restore, an offload download, the linking of the names Cargo looks for, a publish) first proves that the claim of the lane is still held by the process that took it for this build; a claim that was lost, taken by a peer or released while children still write makes the writer stop instead of editing files another build uses (`Another process kept editing ... while this command read it`). The TypeScript verdict, the fixture and an independent Python model agree.
 * @see ./🐍️.py */
const layout=UNIT_CACHE_POLICY_V1.layout;
test("the verdict of every case of the fixture",()=>{
 for(const row of fixture.cases)expect(laneOwnershipV1(parseLaneOwnerV1(row.stamp??undefined),row.holder??undefined),row.label).toBe((row.expected) as never);
});
test("an independent Python model gives the same verdicts",()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(fixture.cases.map(row=>row.expected));
});
test("the stamp round-trips through its text",()=>{
 expect(parseLaneOwnerV1(laneOwnerTextV1({lane:"pd30b4d",pid:7,startMs:1796063038000}))).toEqual({lane:"pd30b4d",pid:7,startMs:1796063038000});
 expect(parseLaneOwnerV1("../x:1:1")).toBeUndefined();
});
test("a real claim: owned while this process holds it, foreign once a peer's claim stands there, unclaimed after the release",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"lane-ownership-")));
 try{
  const locks=join(root,layout.locks),own=ownProcessIdentityV1(),stamp={lane:"pd30b4d",pid:own.pid,startMs:own.startMs};
  expect(laneOwnershipOfV1(root,stamp)).toBe("unclaimed");
  const claim=tryClaimV1(locks,"lane-pd30b4d")!;
  expect(laneOwnershipOfV1(root,stamp)).toBe("owned");
  expect(()=>assertLaneOwnedV1(root,{[LANE_OWNER_VARIABLE_V1]:laneOwnerTextV1(stamp)})).not.toThrow();
  const path=join(locks,"lane-pd30b4d.lock"),record=JSON.parse(readFileSync(path,"utf8"));
  const peer=processIdentityForPidV1(process.ppid);writeFileSync(path,JSON.stringify({...record,pid:peer.pid,startMs:peer.startMs}));
  expect(laneOwnershipOfV1(root,stamp)).toBe("foreign");
  expect(()=>assertLaneOwnedV1(root,{[LANE_OWNER_VARIABLE_V1]:laneOwnerTextV1(stamp)})).toThrow(LaneLostErrorV1);
  writeFileSync(path,JSON.stringify(record));claim.release();
  expect(laneOwnershipOfV1(root,stamp)).toBe("unclaimed");
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a writer without a stamp is never fenced and the refusal names the lane in both languages",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"lane-ownership-")));
 try{
  mkdirSync(join(root,layout.locks),{recursive:true});
  expect(()=>assertLaneOwnedV1(root,{})).not.toThrow();
  try{assertLaneOwnedV1(root,{[LANE_OWNER_VARIABLE_V1]:"pd30b4d:99999:1"});throw Error("unreachable");}
  catch(error){expect(error).toBeInstanceOf(LaneLostErrorV1);const text=String((error as Error).message);expect(text).toContain("pd30b4d");expect(text).toContain(" / ");}
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the launcher fences its writers and exports the stamp of the lane it claimed",()=>{
 const unit=join(import.meta.dir,"../../.."),script=readFileSync(join(unit,"📜️script.ts"),"utf8"),view=readFileSync(join(unit,"../../💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts"),"utf8");
 expect(script.match(/assertLaneOwnedV1\(/gu)?.length).toBeGreaterThanOrEqual(4);
 expect(view).toContain("[LANE_OWNER_VARIABLE_V1]:laneOwnerTextV1({lane:lane.paths.id,...ownProcessIdentityV1()})");
});
