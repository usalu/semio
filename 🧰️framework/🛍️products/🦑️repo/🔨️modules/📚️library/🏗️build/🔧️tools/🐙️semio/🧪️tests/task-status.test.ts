import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {SemioStoreV1} from "../🗄️store/🟦️.ts";
import fixture from "./task-status.json" with {type:"json"};
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const shape={type:"object",properties:{entries:{type:"integer",minimum:0},bytes:{type:"integer",minimum:0}},required:["entries","bytes"],additionalProperties:false};
test("physical task status matches neutral cases and independent Python directory counts",async()=>{
 const validate=new Ajv({strict:false}).compile(shape),dir=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"task-status-"));
 try{for(const row of fixture.cases){const root=join(dir,row.id);mkdirSync(root);for(const file of row.files){const path=join(root,file.path);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,file.content);}let links=true;for(const link of "links" in row?row.links??[]:[]){try{symlinkSync(link.target,join(root,link.path));}catch(error){if(!["EPERM","EACCES","ENOSYS"].includes((error as NodeJS.ErrnoException).code??""))throw error;links=false;}}if(!links)continue;const actual=await new SemioStoreV1(root).status(),independent=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"task-status-oracle.py"),root],{encoding:"utf8"});expect(independent.status,independent.stderr).toBe(0);expect(actual,row.id).toEqual(row.expected);expect(JSON.parse(independent.stdout),row.id).toEqual(row.expected);expect(validate(actual),row.id).toBe(true);}}
 finally{rmSync(dir,{recursive:true,force:true});}
});
