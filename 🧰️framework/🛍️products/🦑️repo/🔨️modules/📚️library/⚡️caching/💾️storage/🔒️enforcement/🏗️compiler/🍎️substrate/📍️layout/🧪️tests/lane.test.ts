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
