import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {resolve} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {preSealHostStatusV1} from "../../🔭️status/🟦️.ts";

test("only validated host status bypasses the seal",()=>{
 const validate=new Ajv().compile({type:"array",items:{type:"object",required:["args","direct"],properties:{args:{type:"array",items:{type:"string"}},direct:{type:"boolean"}},additionalProperties:false}});
 expect(validate(fixture)).toBe(true);
 for(const row of fixture)expect(preSealHostStatusV1(row.args,{SEMIO_LANGUAGE:"en"})!==undefined).toBe(row.direct);
 expect(preSealHostStatusV1(fixture[0]!.args,{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"promote"})).toBeUndefined();
});

test("registered script answers status before loading the trampoline",()=>{
 const script=resolve(import.meta.dir,"../../📜️script.ts"),result=spawnSync(process.execPath,[script,"repo","service","host","status","--json"],{encoding:"utf8",env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"sealed",SEMIO_MACHINE_STATE_DIRECTORY:resolve(import.meta.dir,"missing-status-state")},timeout:15000});
 expect(result.status).toBe(1);
 expect(JSON.parse(result.stdout).t).toBe("host-unavailable");
 expect(result.stderr).not.toContain("build:source-admission");
});
