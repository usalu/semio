/** 🚫️ Contract: a caller that is not a Repo build caller of this checkout is refused by the one failed condition it names, in English and German (rows in `./🔣️.json`; independent oracle: Ajv for the schema, `path.relative` for the checkout). */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {applyPatch,type Operation} from "fast-json-patch";
import {relative} from "node:path";
import fixture from "./🔣️.json";
import callerSchema from "../../../🧬️schema/📥️caller.json";
import {ownedCallerRefusalV1} from "../../🪪️owned/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";

const tokens=fixture.tokens as Record<string,string>,place=(value:unknown):unknown=>JSON.parse(JSON.stringify(value,(name,item)=>typeof item==="string"&&["workspaceRoot","codeRoot","originalRoot","artifactDirectory"].includes(name)?tokens[item]:item));

test("the refusal of a caller names exactly the condition that failed",()=>{
 const admit=new Ajv({strict:false}).compile(callerSchema),root=tokens[fixture.root]!;
 for(const row of fixture.rows){
  const caller=applyPatch(structuredClone(fixture.base),row.patch as Operation[],true).newDocument,value=place(caller) as {arguments:string[];workspaceRoot:string;originalRoot?:string},refusal=ownedCallerRefusalV1(value as never,root);
  const expected=value.arguments[0]!=="repo"?"caller.first-argument-refused":!admit(value)?"caller.schema-refused":![value.workspaceRoot,value.originalRoot??value.workspaceRoot].some(held=>relative(held,root)==="")?"caller.checkout-refused":null;
  expect(expected,row.id+" oracle").toBe(row.key);
  if(row.key===null){expect(refusal,row.id).toBeUndefined();continue;}
  expect(isRepoErrorV1(refusal),row.id).toBe(true);expect((refusal as {key:string}).key,row.id).toBe("build."+row.key);expect((refusal as {code:string}).code).toBe("refused");
  for(const language of["en","de"]){const text=renderRepoErrorV1(refusal as never,language);for(const named of row.named)expect(text,row.id+" "+language).toContain(tokens[named]??named);}
 }
});
