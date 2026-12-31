/** 🕸️ Contract: the door hands exactly the validated mesh commands to the mesh command, with the language typed before them, and answers one without loading the sealed bundle; every refusal of the mesh command stays (oracle for the vectors: Ajv).
 * @see https://ajv.js.org/json-schema.html */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {preSealMeshV1} from "../🟦️.ts";

test("exactly the validated mesh commands leave the full way",()=>{
 expect(new Ajv().compile(schema)(fixture)).toBe(true);
 for(const row of fixture.rows)expect(preSealMeshV1(row.typed,{})??null,row.typed.join(" ")).toEqual(row.mesh);
 expect(preSealMeshV1(fixture.rows[0]!.typed,{SEMIO_REPO_SEAL:"promote"})).toBeUndefined();
 expect(preSealMeshV1(fixture.rows[0]!.typed,{SEMIO_BUILD_TOOL:"nx"})).toBeUndefined();
});

test.skipIf(process.platform==="win32")("the door answers a mesh call itself and keeps the refusals",()=>{
 const directory=mkdtempSync(join(tmpdir(),"door-mesh-")),script=resolve(import.meta.dir,"../../📜️script.ts"),environment:NodeJS.ProcessEnv={...process.env,SEMIO_FLEET_MESH_DIR:directory,SEMIO_REPO_SEAL:"sealed"};
 delete environment.SEMIO_BUILD_TOOL;delete environment.SEMIO_LANGUAGE;delete environment.SEMIO_RUN_DIRECTORY;
 try{
  writeFileSync(join(directory,"origin.json"),"{}");writeFileSync(join(directory,"mesh.sh"),`#!/bin/sh\nprintf '{"ok":true,"words":"%s","body":"%s"}\\n' "$*" "$(cat)"\n`);chmodSync(join(directory,"mesh.sh"),0o755);
  const run=(words:readonly string[],input="")=>spawnSync(process.execPath,[script,"repo","fleet","mesh",...words],{encoding:"utf8",env:environment,input,timeout:60000});
  const answer=run(["call","g1-m03","status","--json","--language=en"]);
  expect(answer.status,answer.stderr).toBe(0);
  expect(JSON.parse(answer.stdout)).toEqual({ok:true,words:"call g1-m03 status",body:"",target:"g1-m03"});
  expect(answer.stderr).not.toContain("[script]");
  const refused=run(["call","g1-m03","shell","--language=en"]);
  expect(refused.status).toBe(2);expect(refused.stdout).toBe("");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

