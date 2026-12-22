import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {darwinCompilerLaneGeometryV1,darwinCompilerParentFundsLaneV1} from "../🟦️.ts";
import lane from "./lane.json";

const usable=`with volume as (select ?1 bytes), u as (select bytes-1048576-case when bytes>2147483648 then 1048576 else 0 end-(bytes+255)/256-1048576-524288 usable from volume)`;

test.each(lane.cases)("a compiler lane is quoted against the declared envelope or refused: $id",row=>{
 using db=new Database(":memory:");
 const u=lane.unitBytes,fs=Math.ceil((lane.workspaceMiB+lane.birthMiB+lane.overheadMiB));
 const oracle=db.query(`${usable} select (?2+1<=?3 and ?2>=?4 and usable>=?4*1048576) fits from u`).get(fs*u,fs,row.declaredMiB,lane.workspaceMiB+lane.artifactMiB) as {fits:number};
 const quoted=darwinCompilerLaneGeometryV1({declaredCapacityBytes:row.declaredMiB*u,maximumWorkspaceBytes:lane.workspaceMiB*u,maximumArtifactBytes:lane.artifactMiB*u},{minimumBirthBytes:lane.birthMiB*u,containerOverheadBytes:lane.overheadMiB*u},u);
 if(oracle.fits)expect(quoted).toEqual({filesystemBytes:fs*u,maximumPhysicalBytes:(fs+1)*u});
 else expect(quoted).toBeUndefined();
});

test.each(lane.parents)("the original compiler parent funds the lane charge and its own artifacts only within its pinned usable bytes: $id",row=>{
 using db=new Database(":memory:");
 const u=lane.unitBytes,oracle=db.query(`${usable} select usable>=?2 funds from u`).get(row.parentMiB*u,(row.chargeMiB+row.artifactMiB)*u) as {funds:number};
 expect(darwinCompilerParentFundsLaneV1(row.parentMiB*u,row.chargeMiB*u,row.artifactMiB*u)).toBe(Boolean(oracle.funds));
});

test.each(lane.sized)("the compiler lane keeps the room of the largest component build within what the parent funds: $id",row=>{
 using db=new Database(":memory:");
 const u=lane.unitBytes,base=lane.workspaceMiB+lane.birthMiB+lane.overheadMiB,want=base+lane.componentMiB;
 const oracle=db.query("select case when ?1<?2 then null else max(?2,min(?3,?1)) end miB from (select ?4 as ignored)").get(row.fundableMiB,base,want,0) as {miB:number|null};
 const quoted=darwinCompilerLaneGeometryV1({declaredCapacityBytes:row.declaredMiB*u,maximumWorkspaceBytes:lane.workspaceMiB*u,maximumArtifactBytes:lane.artifactMiB*u},{minimumBirthBytes:lane.birthMiB*u,containerOverheadBytes:lane.overheadMiB*u,componentBuildBytes:lane.componentMiB*u},u,child=>child.filesystemBytes<=row.fundableMiB*u);
 const expected=Math.max(base,Math.min(want,row.fundableMiB));
 if(row.declaredMiB<expected+1)expect(quoted?.filesystemBytes).toBeLessThanOrEqual(row.declaredMiB*u);
 else expect(quoted).toEqual({filesystemBytes:expected*u,maximumPhysicalBytes:(expected+1)*u});
 if(row.fundableMiB>=base&&row.declaredMiB>=want+1)expect(oracle.miB).toBe(expected);
});

test("without a component room the quote is the base lane whatever the parent funds",()=>{
 const u=lane.unitBytes,base=lane.workspaceMiB+lane.birthMiB+lane.overheadMiB;
 expect(darwinCompilerLaneGeometryV1({declaredCapacityBytes:98305*u,maximumWorkspaceBytes:lane.workspaceMiB*u,maximumArtifactBytes:lane.artifactMiB*u},{minimumBirthBytes:lane.birthMiB*u,containerOverheadBytes:lane.overheadMiB*u},u)).toEqual({filesystemBytes:base*u,maximumPhysicalBytes:(base+1)*u});
});
