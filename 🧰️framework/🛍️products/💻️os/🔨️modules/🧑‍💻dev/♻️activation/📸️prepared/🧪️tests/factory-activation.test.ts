import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./factory-activation.json" with {type:"json"};
test("only a verified held factory group can supply grouped freshness",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","group","factories"],additionalProperties:false,properties:{name:{type:"string"},group:{type:"boolean"},factories:{type:"array",items:{type:"string"}},expected:{type:"array",items:{type:"string"}},reject:{type:"boolean"}}}}}},source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("activation.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="preparedFactoryVerdictsV1");
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);expect(node).toBeDefined();
 const code=ts.transpileModule(node!.getText(file).replace(/^export /u,"")+";return preparedFactoryVerdictsV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,fn=new Function("preparedComponentVerdict",code)((row:any)=>({pluginId:row.pluginId,kind:row.kind})),db=new Database(":memory:");
 try{for(const row of fixture.cases){const facts=[{pluginId:"pdf",kind:"unattested"},{pluginId:"stdio",kind:"current"}],oracle=Boolean(db.query("select ?1=0 and ?2>0").values(Number(row.group),row.factories.length)[0]![0]);if(oracle)expect(()=>fn(facts,new Set(row.factories),undefined),row.name).toThrow();else expect(fn(facts,new Set(row.factories),row.group?{}:undefined).map((v:any)=>v.kind),row.name).toEqual(row.expected);}}
 finally{db.close();}
});
