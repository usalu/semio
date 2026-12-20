import {afterEach,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {withNativeStorageSelectionAtV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1,pinnedCapacityV1} from "../📐️elastic/🟦️.ts";
import fixture from "./🧫️fixtures/backend-cap.json" with {type:"json"};

afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);pinVolumeBytesForSizingV1(undefined);});
test("only a mounted Darwin image receives the image capacity cap",async()=>{
 const schema={type:"object",required:["version","volumeMiB","freeMiB","declaredMiB","needMiB","sharePercent","imageVolumePercent","cases"],properties:{version:{const:1},volumeMiB:{type:"integer"},freeMiB:{type:"integer"},declaredMiB:{type:"integer"},needMiB:{type:"integer"},sharePercent:{type:"integer"},imageVolumePercent:{type:"integer"},cases:{type:"array",items:{type:"object",required:["backend","capacityMiB"],properties:{backend:{enum:["mounted-image","directory-partition"]},capacityMiB:{type:"integer"}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);const root=join(tmpdir(),`semio-backend-cap-${process.pid}`),db=new Database(":memory:"),unit=1048576;
 try{pinHostFreeBytesForSizingV1(fixture.freeMiB*unit);pinVolumeBytesForSizingV1(fixture.volumeMiB*unit);for(const row of fixture.cases){const directory=join(root,row.backend),mounted=row.backend==="mounted-image";const oracle=db.query("select min(?1, max(?2, ?3 * ?4 / 100), ?5 - 64) as size").get(mounted?fixture.volumeMiB*fixture.imageVolumePercent/100|0:fixture.declaredMiB,fixture.needMiB,fixture.freeMiB,fixture.sharePercent,fixture.freeMiB) as {size:number};expect(oracle.size).toBe(row.capacityMiB);if(process.platform!=="darwin"&&mounted)continue;const actual=withNativeStorageSelectionAtV1([directory],{platform:"darwin",backend:row.backend},()=>pinnedCapacityV1(directory,fixture.declaredMiB*unit,fixture.sharePercent,fixture.needMiB*unit));expect(actual/unit,row.backend).toBe(oracle.size);}}
 finally{db.close();}
});
test("an existing partition retains its authored receipt",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-pinned-cap-")),unit=1048576;
 try{writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:fixture.cases[0]!.capacityMiB*unit}));pinHostFreeBytesForSizingV1(fixture.freeMiB*unit);pinVolumeBytesForSizingV1(fixture.volumeMiB*unit);const result=withNativeStorageSelectionAtV1([directory],{platform:"darwin",backend:"directory-partition"},()=>pinnedCapacityV1(directory,fixture.declaredMiB*unit,fixture.sharePercent,fixture.needMiB*unit));expect(result).toBe(fixture.cases[0]!.capacityMiB*unit);}finally{rmSync(directory,{recursive:true,force:true});}
});
