import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import vectors from "./fleet-parser.json" with {type:"json"};
import {remoteOperationTableV1} from "../📐️policy/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("dedicated transport policy is closed and requires its authored exclusion",()=>{
 const validate=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(schema.policy.dedicatedCommandTokens).toEqual(["test-rust"]);
 expect(validate(schema.policy)).toBe(true);
 const missing={...schema.policy};delete (missing as {dedicatedCommandTokens?:readonly string[]}).dedicatedCommandTokens;
 expect(validate(missing)).toBe(false);
 expect(validate({...schema.policy,dedicatedCommandTokens:["test-rust","test-rust"]})).toBe(false);
});

test("dedicated tokens never enter generic transport",()=>{
 const remote={mode:"allowed",execution:"command",capability:"test",memoryMegabytes:1,seconds:1,arguments:[]} as const;
 const table=remoteOperationTableV1({operations:[{name:"test-rust",remote},{name:"test-file",remote},{name:"other",subcommands:[{name:"test-rust",remote}]}]});
 expect([...table.keys()]).toEqual(["test-file"]);
});

test("dedicated exclusion agrees with the independent oracle",()=>{
 const result=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({schema,catalogue,valid:{Policy:[schema.policy]},invalid:[],resolve:vectors}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as {valid:[string,boolean][];resolve:{ok:boolean;argv?:string[];code?:string}[]};
 expect(oracle.valid).toEqual([["Policy",true]]);
 vectors.forEach((v,i)=>{expect(oracle.resolve[i]?.ok,v.name).toBe(v.ok);if(!v.ok)expect(oracle.resolve[i]?.code,v.name).toBe(v.code);});
});
