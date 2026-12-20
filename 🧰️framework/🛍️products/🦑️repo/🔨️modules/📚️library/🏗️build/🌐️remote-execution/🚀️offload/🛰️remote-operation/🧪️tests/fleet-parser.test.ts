import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {remoteRunArgumentsV1} from "../⌨️command/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,remoteOperationTableV1,resolveRemoteOperationV1} from "../📐️policy/🟦️.ts";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import operationsSchema from "../../../../⚙️operations/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./fleet-parser.json" with {type:"json"};

test("fleet parser uses the closed catalogue policy and agrees with independent oracles",()=>{
 const validate=new Ajv({strict:false,allowUnionTypes:true}).compile(operationsSchema as never);
 expect(validate(catalogue),JSON.stringify(validate.errors)).toBe(true);
 const policy=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(policy(REMOTE_OPERATION_POLICY_V1),JSON.stringify(policy.errors)).toBe(true);
 expect(REMOTE_OPERATION_POLICY_V1.fallback.faults).toEqual(["worker-checkout-unavailable"]);
 expect(Object.hasOwn(REMOTE_OPERATION_POLICY_V1,"unboundNativeOperations")).toBe(false);
 const table=remoteOperationTableV1();
 const parsed=remoteRunArgumentsV1(["run","--on=g1-m10","graph","--json"]);
 expect(parsed).toMatchObject({id:"graph",target:{kind:"worker",name:"g1-m10"},arguments:{json:true}});
 const result=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({schema,catalogue,valid:{Policy:[REMOTE_OPERATION_POLICY_V1]},invalid:[],resolve:vectors}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as {valid:[string,boolean][];resolve:{ok:boolean;argv?:string[];code?:string}[]};
 expect(oracle.valid).toEqual([["Policy",true]]);
 vectors.forEach((row,index)=>{
  const actual=resolveRemoteOperationV1(table,row.id,row.arguments as never),expected=oracle.resolve[index]!;
  expect(actual.ok,row.name).toBe(row.ok);expect(expected.ok,row.name).toBe(row.ok);
  if(actual.ok){expect([...actual.argv]).toEqual(row.argv!);expect(expected.argv).toEqual(row.argv!);}
  else{expect(actual.fault.code).toBe(row.code!);expect(expected.code).toBe(row.code!);}
 });
});
