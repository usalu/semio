import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import ts from "typescript";
import fixture from "./factory-claim.json" with {type:"json"};
test("release factory claim requires its exact held workspace and package set",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","packages","profile","accept"],additionalProperties:false,properties:{name:{type:"string"},packages:{type:"array",items:{type:"string"}},profile:{type:"string"},manifest:{type:"string"},accept:{type:"boolean"}}}}}},source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("retained.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="requireRetainedFactoryBatchV1");
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);expect(node).toBeDefined();
 const code=ts.transpileModule(node!.getText(tree).replace(/^export /u,"")+";return requireRetainedFactoryBatchV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,fn=new Function("relative","sep",code)(relative,sep),db=new Database(":memory:");
 try{for(const row of fixture.cases){const plan={passes:[{manifest:"/work/Cargo.toml",profile:row.profile,target:"wasm32-wasip2",packages:["a","b"].map(name=>({name,manifest:"/work/"+name+"/Cargo.toml"}))}]},rows=[{manifest:row.manifest??"Cargo.toml",packages:row.packages}],oracle=Boolean((db.query("select ?1='release' and ?2='Cargo.toml' and json_array_length(?3)=2 and (select count(*) from json_each(?3) where value in ('a','b'))=2").values(row.profile,row.manifest??"Cargo.toml",JSON.stringify(row.packages))[0] as unknown[])[0]);let accepted=true;try{fn("/work",plan,rows);}catch{accepted=false;}expect(accepted,row.name).toBe(oracle);expect(oracle).toBe(row.accept);}}
 finally{db.close();}
});
