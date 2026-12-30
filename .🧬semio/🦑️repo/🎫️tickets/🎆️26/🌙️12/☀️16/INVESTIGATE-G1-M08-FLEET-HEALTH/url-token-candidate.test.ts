import {expect,test} from "bun:test";
import {parse} from "@babel/parser";
import vectors from "./closure-negative-vectors.json";
import {literalUrlReads} from "./url-token-candidate.ts";

for(const vector of vectors)test(vector.name,()=>{
 const syntax=parse(vector.source,{sourceType:"module"});
 const walk=(node:unknown):boolean=>{if(Array.isArray(node))return node.some(walk);if(node===null||typeof node!=="object")return false;const value=node as Record<string,any>;return value.type==="NewExpression"&&value.callee?.type==="Identifier"&&value.callee.name==="URL"&&value.arguments?.[0]?.type==="StringLiteral"&&value.arguments[0].value===vector.asset||Object.values(value).some(walk);};
 expect(walk(syntax.program)).toBe(vector.expected);
 expect(literalUrlReads(vector.source).includes(vector.asset)).toBe(vector.expected);
});
