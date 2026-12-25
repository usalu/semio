import {expect,test} from "bun:test";
import Ajv from "ajv";
import {parseRewriteInvocation} from "../🟦️.ts";
import invocation from "./🔣️.json";
import schema from "../🔣️.json";

test("the invocation parses as the independent validator accepts it",()=>{const validate=new Ajv({strict:false}).compile(schema);expect(validate(invocation)).toBe(true);expect(parseRewriteInvocation(invocation)).toEqual(invocation);for(const broken of[{...invocation,extra:1},{rule:invocation.rule},{...invocation,rule:{...invocation.rule,strategy:undefined}}]){expect(validate(JSON.parse(JSON.stringify(broken)))).toBe(false);expect(()=>parseRewriteInvocation(JSON.parse(JSON.stringify(broken)))).toThrow();}});
