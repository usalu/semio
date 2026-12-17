import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,existsSync,rmSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔣️.json";
import {receiveOrOpenScriptProcessInvocationV1,createIssuedResourceControlV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {openNativeFixedPlatformV1,openExistingNativeFixedPlatformV1} from "../../🟦️.ts";

test("existing directory requires a published retained owner and never births a missing directory",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Test artifact directory required");mkdirSync(base,{recursive:true});const area=mkdtempSync(join(base,"existing-")),db=new Database(":memory:");
 try{await receiveOrOpenScriptProcessInvocationV1(process.env,"test:existing-directory",async original=>{const control=createIssuedResourceControlV1(original,"native:existing-directory",30000);for(const row of fixture.cases){const directory=join(area,row.id),options={directory,leaseDirectory:area,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control};const expected=db.query("SELECT ? = 1 AS admitted").get(Number(row.create)) as {admitted:number};expect(Boolean(expected.admitted),row.id).toBe(row.admitted);if(row.create){const born=await openNativeFixedPlatformV1(options);await born.close();}let image;try{image=await openExistingNativeFixedPlatformV1(options);expect(row.admitted,row.id).toBe(true);await image.recheck();}catch(error){if(row.admitted)throw error;expect(existsSync(directory),row.id).toBe(false);}finally{await image?.close();}}});}finally{db.close();rmSync(area,{recursive:true,force:true});}
});

