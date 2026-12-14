import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./factory-boot.json" with {type:"json"};
test("held factory declarations split the boot and require every result",async()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","grouped","serial","split","failClosed"],additionalProperties:false,properties:{name:{type:"string"},grouped:{type:"boolean"},serial:{type:"boolean"},split:{type:"boolean"},failClosed:{type:"boolean"}}}}}},source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="preparedBootSelectionsV1");
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);expect(node).toBeDefined();
 const code=ts.transpileModule(node!.getText(file).replace(/^export /u,"")+";return preparedBootSelectionsV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){let calls=0;const split=(ids:ReadonlySet<string>)=>[...ids].map(id=>new Set([id])),fn=new Function("requirePreparedComponentFactoryRostersV1","requirePreparedIndependentComponentSelectionsV1",code)(async()=>row.grouped?[{plugin:"pdf"}]:[],(_p:unknown,_i:unknown,_c:unknown,ids:ReadonlySet<string>)=>{calls++;return split(ids);}),boot=new Set(["stdio","pdf"]),result=await fn({}, {}, {}, boot,row.serial),oracle=Boolean(db.query("select ?1 or ?2").values(Number(row.grouped),Number(row.serial))[0]![0]);expect(result.grouped,row.name).toBe(row.failClosed);expect(result.selections.length,row.name).toBe(oracle?2:1);expect(Boolean(calls),row.name).toBe(row.split);}}
 finally{db.close();}
});

test("grouped boot refuses any failed selection",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="requirePreparedFactoryBootOutcomeV1")!,code=ts.transpileModule(node.getText(file).replace(/^export /u,"")+";return requirePreparedFactoryBootOutcomeV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,fn=new Function(code)();
 expect(()=>fn(true,{failed:["pdf"]})).toThrow("Complete prepared factory boot required");expect(()=>fn(true,{failed:[]})).not.toThrow();expect(()=>fn(false,{failed:["pdf"]})).not.toThrow();
});
