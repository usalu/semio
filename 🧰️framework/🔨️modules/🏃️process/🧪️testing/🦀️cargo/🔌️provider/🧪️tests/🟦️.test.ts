import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};

test("published provider retains the actual digest receipt through the live callback",async()=>{
 const source=ts.createSourceFile("provider.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withAdmittedPublishedCargoExecutableV1"),contract=source.statements.find(row=>ts.isInterfaceDeclaration(row)&&row.name.text==="CargoAdmissionProviderV1");
 expect(fn).toBeDefined();expect(contract).toBeDefined();expect(fn!.getText(source)).toContain("artifact:PublishedCargoExecutableV1");expect(contract!.getText(source)).toContain("artifact:PublishedCargoExecutableV1");
 const code=ts.transpileModule(fn!.getText(source).replace(/^export /u,"")+";return withAdmittedPublishedCargoExecutableV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,receipt=Object.freeze({...fixture.receipt}),artifact=Object.freeze({path:"/held/executable",receipt,environment:Object.freeze({})}),control={},calls:string[]=[];
 const provider=async()=>({withPublishedExecutable:async(_m:unknown,_n:unknown,_w:unknown,_mode:unknown,_i:unknown,actual:unknown,body:Function)=>{expect(actual).toBe(control);calls.push("enter");try{return await body(artifact,control)}finally{calls.push("leave")}}});
 const owner=new Function("provider",code)(provider);expect(await owner("manifest",receipt.name,"workspace","release",{},control,async(actual:typeof artifact,phase:unknown)=>{expect(actual.receipt).toBe(receipt);expect(phase).toBe(control);calls.push("body");return 9})).toBe(9);expect(calls).toEqual(["enter","body","leave"]);
 const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧬️schema/🔣️.json","utf8")),validate=new Ajv({strict:true}).compile(schema);using db=new Database(":memory:");for(const row of fixture.cases){const value:any={...receipt};if(row.name==="wrong-digest")value.digest="not-a-digest";if(row.name==="invented-source")value.sourceCutSha256="b".repeat(64);const valid=Boolean(validate(value));expect(valid).toBe(row.accepted);const result=db.query("select json_extract(?1, '$.version')=1 and length(json_extract(?1, '$.digest'))=64 and json_type(?1, '$.sourceCutSha256') is null as accepted").get(JSON.stringify(value));expect(result).toEqual({accepted:+row.accepted});}
});
