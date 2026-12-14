import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
test("compiler evidence binds exactly one manifest, model digest and retained extent",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","manifest","hash","bytes","count","expected"],additionalProperties:false,properties:{name:{type:"string"},manifest:{type:"string"},hash:{type:"string"},bytes:{type:"integer"},count:{type:"integer"},expected:{type:"boolean"}}}}}},source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("evidence.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="matchRetainedFactoryCompilerOutputV1");
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree).replace(/^export /u,"")+";return matchRetainedFactoryCompilerOutputV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,fn=new Function(code)(),db=new Database(":memory:");
 try{for(const row of fixture.cases){const units=[{message:{manifest_path:row.manifest},artifacts:Array.from({length:row.count},()=>({path:"/target/a.wasm",sha256:row.hash}))}],files=new Map([["blobs/a",{sha256:"a",byteLength:row.bytes}]]),oracle=Boolean(db.query("select ?1='/cut/a/Cargo.toml' and ?2='a' and ?3=3 and ?4=1").values(row.manifest,row.hash,row.bytes,row.count)[0]![0]);let accepted=true;try{accepted=fn(units,"/cut/a/Cargo.toml",{wasmSha256:"a",wasmBytes:3},files)!==undefined;}catch{accepted=false;}expect(accepted,row.name).toBe(oracle);expect(oracle).toBe(row.expected);}}finally{db.close();}
});
