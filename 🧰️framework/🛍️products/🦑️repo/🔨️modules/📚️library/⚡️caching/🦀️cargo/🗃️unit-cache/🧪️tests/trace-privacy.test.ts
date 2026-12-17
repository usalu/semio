import {test,expect} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import fixture from "./trace-privacy.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {unitTraceV1,recordLookupV1,readLookupsV1,traceDifferencesV1} from "../💾️store/🟦️.ts";
import {unitKeyV1,unitKeyComponentsV1} from "../🔏️key/🟦️.ts";

test("lookup traces retain names and arguments without environment values",()=>{
 const trace=unitTraceV1(fixture.args,fixture.environment as [string,string][],fixture.platform);
 const input={toolchain:"test",normalized:fixture.args,sourceSha256:"a".repeat(64),externs:[],environment:fixture.environment as [string,string][]};
 const changed={...input,environment:[[fixture.environment[0]![0],"another-synthetic-value"],fixture.environment[1]!] as [string,string][]};
 expect(unitKeyV1(input)).not.toBe(unitKeyV1(changed));
 expect(unitKeyComponentsV1(input).components["env:"+fixture.environment[0]![0]]).not.toBe(unitKeyComponentsV1(changed).components["env:"+fixture.environment[0]![0]]);
 expect(trace).toEqual({args:fixture.args,environment:fixture.names,platform:fixture.platform});
 for(const [,value] of fixture.environment)expect(JSON.stringify(trace)).not.toContain(value);
 const validate=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Lookup"});
 const row={version:1,atMs:1,pid:1,lane:"fixture",crate:"example",key:"a".repeat(64),outcome:"miss",components:{},trace};
 expect(validate(row)).toBe(true);
 expect(validate({...row,trace:{...trace,environment:fixture.environment}})).toBe(false);
 const root=mkdtempSync(join(tmpdir(),"unit-trace-"));
 try{
  const {version,atMs,pid,...record}=row;recordLookupV1(root,record);
  recordLookupV1(root,{...record,trace:{...trace,environment:fixture.environment} as never});
  const read=readLookupsV1(root);expect(read).toHaveLength(1);expect(read[0]!.trace).toEqual(trace);
  expect(traceDifferencesV1([{trace},{trace:{...trace,environment:["OTHER_NAME"]}}]).environment).toEqual([{text:"PUBLIC_NAME",in:1}]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
