import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};

test("the narrow preparation preserves the full CLI generator contract",()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["args","allowed"],properties:{args:{type:"array",items:{type:"string"}},allowed:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
 const project=JSON.parse(readFileSync(new URL("../../../../📦️packages/🦀️rust/📋️project.json",import.meta.url),"utf8")),narrow=readFileSync(new URL("../../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("narrow.ts",narrow,ts.ScriptTarget.Latest,true),fn=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="runSemioPreparationV1");expect(fn).toBeDefined();expect(project.targets["composition-prepare"].dependsOn).toEqual(["@semio-tech/stdio-semio-conversions:prepare"]);
 const source=ts.transpileModule(fn!.getText(tree).replace("export function","function")+";return runSemioPreparationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){let calls=0,completed=0;const api=new Function("prepareSemioConversionDefinitionV1","completeCargoPreparationObservationV1","console",source)((workspace:string,artifact:string)=>{expect(workspace).toBe("/workspace");expect(artifact).toBe("/artifact");calls++;return 7;},()=>completed++,{log:()=>{}});let allowed=true;try{api(row.args,"/workspace","/artifact");}catch{allowed=false;}const oracle=db.query("select json_array_length(?1)=1 and json_extract(?1,'$[0]')='prepare' allowed").get(JSON.stringify(row.args)) as {allowed:number};expect(allowed).toBe(row.allowed);expect(allowed).toBe(Boolean(oracle.allowed));expect(calls).toBe(Number(row.allowed));expect(completed).toBe(Number(row.allowed));}}finally{db.close();}
 expect(narrow).not.toContain("🧪️tests/");expect(readFileSync(new URL("../../../../📦️packages/🦀️rust/Cargo.toml",import.meta.url),"utf8")).toContain('script = "../../🧩️composition/🔗️conversions/📜️script.ts"');
});
