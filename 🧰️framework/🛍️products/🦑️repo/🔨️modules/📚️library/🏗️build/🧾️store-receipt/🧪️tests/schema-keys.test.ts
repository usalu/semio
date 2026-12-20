import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import claimSchema from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🧾️claim/🧬️schema/🔣️.json" with {type:"json"};
import remoteSchema from "../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json" with {type:"json"};
import cases from "./entry-schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fixture from "./schema-keys.json" with {type:"json"};

function duplicateKeysV1(text:string):string[]{
 const source=ts.parseJsonText("schema.json",text),duplicates:string[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isObjectLiteralExpression(node)){const names=new Set<string>();for(const member of node.properties){if(!ts.isPropertyAssignment(member))continue;const name=ts.isStringLiteral(member.name)?member.name.text:member.name.getText(source);if(names.has(name))duplicates.push(name);names.add(name);}}ts.forEachChild(node,visit);};
 visit(source);return duplicates;
}

test("shared schemas have no duplicate object keys",()=>{
 expect([schema,claimSchema,remoteSchema]).toHaveLength(fixture.schemas.length);
 for(const row of fixture.cases)expect(duplicateKeysV1(row.text),row.name).toEqual(row.duplicates);
 for(const path of fixture.schemas)expect(duplicateKeysV1(readFileSync(new URL(path,import.meta.url),"utf8")),path).toEqual([]);
});

test("store receipt entry constraints agree with Ajv",()=>{
 const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Entry",definitions:schema.definitions});
 for(const row of cases){expect(validate(row.entry),row.name).toBe(row.valid);expect(validateJsonSchemaSubset(schema.definitions.Entry,row.entry,schema).length===0,row.name).toBe(row.valid);}
});
