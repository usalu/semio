import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {provisionEnvironmentV1} from "../🥾️provision/🟦️.ts";
import fixture from "./provision-environment.json" with {type:"json"};

test("an independent dependency provision child drops the parent implementation pin but keeps scoped storage and capacity",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import json,sys; d=json.load(sys.stdin); print(json.dumps({k:v for k,v in d['input'].items() if k not in d['unset']}))"],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
 expect(provisionEnvironmentV1(fixture.input)).toEqual(fixture.expected);
});
