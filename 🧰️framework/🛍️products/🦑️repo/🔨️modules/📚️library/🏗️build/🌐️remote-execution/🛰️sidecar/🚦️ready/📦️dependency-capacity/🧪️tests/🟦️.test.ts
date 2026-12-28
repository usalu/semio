import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {dependencyCapacityEvidenceV1,dependencyCapacityFitsV1} from "../🟦️.ts";
import {nativeDirectoryCapacityRefusalV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {faultDetailLineV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("only exact typed directory evidence for the requested partition qualifies",()=>{
 const root="/dependency",details={partition:root,capacityBytes:10,measuredBytes:11,requestBytes:0},proof={root,usedBytes:11,requestBytes:0 as const,maximumPhysicalBytes:10},line=faultDetailLineV1(nativeDirectoryCapacityRefusalV1(details));
 expect(dependencyCapacityEvidenceV1([line],root)).toEqual({...proof,line});
 expect(dependencyCapacityEvidenceV1([line],"/other")).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([faultDetailLineV1(nativeDirectoryCapacityRefusalV1({...details,requestBytes:1}))],root)).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([faultDetailLineV1(nativeDirectoryCapacityRefusalV1({...details,measuredBytes:10}))],root)).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([line.replace("[DATA]","[FAKE]")],root)).toBeUndefined();
});

test("later observations agree with the independent Python oracle",()=>{
 const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const rows=oracle.stdout.trim().split("\n").map(line=>JSON.parse(line));
 for(const [index,row] of fixture.cases.entries())expect(dependencyCapacityFitsV1(row.observation??undefined,fixture.failedAtMs,fixture.nowMs),row.name).toBe(rows[index].fits);
});
