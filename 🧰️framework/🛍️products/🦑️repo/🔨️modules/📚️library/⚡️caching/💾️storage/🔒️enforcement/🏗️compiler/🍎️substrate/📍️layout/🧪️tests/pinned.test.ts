import {expect,test} from "bun:test";
import {darwinCompilerChildUndersizedV1,pinnedDarwinCompilerChildGeometryV1} from "../🟦️.ts";
import fixture from "./pinned.json";

test.each(fixture.pinned)("a committed funded child keeps the size it was born with: $id",row=>{
 const u=fixture.unitBytes,files=new Map<string,string>([["/c/image.json",typeof row.image==="string"?row.image:JSON.stringify(row.image)],...row.receipt?[["/c/receipt.json","{}"] as [string,string]]:[]]);
 const geometry=pinnedDarwinCompilerChildGeometryV1("/c","receipt.json",{declaredCapacityBytes:fixture.declaredMiB*u,maximumWorkspaceBytes:fixture.workspaceMiB*u,maximumArtifactBytes:fixture.artifactMiB*u},u,path=>files.get(path));
 const expected=(row as {filesystemMiB?:number}).filesystemMiB;
 if(expected===undefined)expect(geometry).toBeUndefined();
 else expect(geometry).toEqual({filesystemBytes:expected*u,maximumPhysicalBytes:(expected+1)*u});
});

test.each(fixture.undersized)("a funded child below the quoted lane is undersized: $id",row=>{
 expect(darwinCompilerChildUndersizedV1(row.pinnedMiB*fixture.unitBytes,row.quotedMiB*fixture.unitBytes)).toBe(row.undersized);
});
