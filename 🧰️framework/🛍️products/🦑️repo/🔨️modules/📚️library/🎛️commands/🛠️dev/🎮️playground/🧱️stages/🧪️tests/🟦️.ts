import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {generatedStageV1,readGeneratedStageResultV1} from "../🟦️.ts";

test("generated stages select exactly the requested scan and reject forged commands",async()=>{
 const ajv=new Ajv({strict:false}),request=ajv.compile(schema.request),result=ajv.compile(schema.result),calls:string[]=[];
 const ports={all:async()=>{calls.push("all");return [["run","xlsx:generate"]];},react:async(_root:string,variant:string,configured:string|undefined)=>{calls.push(variant+":"+configured);return [["run","react:generate"]];}};
 for(const row of cases){expect(request(row.input)).toBe(true);const actual=await generatedStageV1("/workspace",row.input as never,ports);expect(result(actual)).toBe(true);expect(actual.generated).toEqual(row.expected);}
 expect(calls).toEqual(["all","s:catalog"]);
 expect(()=>readGeneratedStageResultV1({generated:[["run","x:generate","--extra"]]})).toThrow();
 expect(()=>readGeneratedStageResultV1({generated:[["delete","x:generate"]]})).toThrow();
});
