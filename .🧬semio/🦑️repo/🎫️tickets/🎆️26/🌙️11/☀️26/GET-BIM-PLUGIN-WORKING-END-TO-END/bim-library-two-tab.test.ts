import { expect,test } from "bun:test";
import { Vector2 } from "three";
import vectors from "./bim-library-two-tab-vectors.json";
import { checkLibraryHandoffV1 } from "./bim-library-two-tab.ts";

test("same document ownership and durable handoff", async()=>{
 for(const row of vectors.cases){
  const wall=(x:number)=>({axis:{Line:{start:{x,y:0},end:{x:x+4,y:0}}}});
  const before={walls:{a:wall(0)}}, after={walls:{a:row.baselinePreserved?wall(0):wall(9),...(row.oneNewWall?{b:{axis:{Line:{start:{x:0,y:3},end:{x:row.wrongGeometry?5:4,y:3}}}}}:{})}};
  if (row.oneNewWall) { const axis=after.walls.b!.axis.Line; expect(new Vector2(axis.start.x,axis.start.y).distanceTo(new Vector2(axis.end.x,axis.end.y))).toBe(row.wrongGeometry?5:4); }
  const evidence:string[]=[];let reads=0;
  const saved=async()=>{reads++;return {key:"one",revision:reads===1?1:row.unchangedRevision?1:2,sha256:reads===1||row.unchangedHash?"a".repeat(64):row.changedAfterReload&&reads===3?"c".repeat(64):"b".repeat(64),savedAtMs:1};};
  const ports={saved,start:async()=>({id:"one",model:before}),openFollower:async()=>({id:row.sameId?"one":"two",follower:row.follower}),takeOver:async()=>row.transferred,read:async()=>before,edit:async()=>after,reload:async()=>row.reopenedSame?after:before,evidence:async(value:string)=>{evidence.push(value)}};
  if(row.pass){await checkLibraryHandoffV1(ports);expect(evidence).toContain("reopened");}
  else await expect(checkLibraryHandoffV1(ports)).rejects.toThrow();
 }
});
