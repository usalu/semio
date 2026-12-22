import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {responsibleProgramV1} from "../../🔐️consent/🏠️host/🟨️.mjs";
import vectors from "./🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),python=spawnSync("python3",["--version"]).status===0;

test("the responsible program of a launch agent is the first program of its installed property list: the host, the program as installed, or none",()=>{
 for(const row of vectors.vectors)expect(responsibleProgramV1(row.plist??undefined),row.name).toEqual(row.expected);
});

test.skipIf(!python)("the Python oracle (plistlib) holds every vector",()=>{
 const out=spawnSync("python3",["-I",join(here,"🐍️.py")],{encoding:"utf8"});
 expect(out.status,out.stderr).toBe(0);
});
