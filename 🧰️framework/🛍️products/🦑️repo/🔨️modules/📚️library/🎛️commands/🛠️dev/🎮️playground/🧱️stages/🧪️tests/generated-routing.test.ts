import {expect,test} from "bun:test";
import Ajv from "ajv";
import {reactPlaygroundGeneratedStageV1} from "../../../📡️scan-feed/⚛️react/🟦️.ts";
import {isAllGeneratedStageV1} from "../../../📡️scan-feed/🌐️all/🟦️.ts";

test("generated scan routing follows the request kind",()=>{
 const schema={type:"object",properties:{stage:{type:"string"},scan:{type:"string"}},required:["stage"],additionalProperties:true};
 for(const row of [{stage:"generated",scan:"all",expected:true},{stage:"generated",scan:"react",expected:false},{stage:"catalog",scan:"all",expected:false}]){const {expected,...request}=row;expect(new Ajv().validate(schema,request)).toBe(true);expect(isAllGeneratedStageV1(request)).toBe(expected);}
});

test("React generated stage resolves its scan owner",()=>expect(typeof reactPlaygroundGeneratedStageV1).toBe("function"));
