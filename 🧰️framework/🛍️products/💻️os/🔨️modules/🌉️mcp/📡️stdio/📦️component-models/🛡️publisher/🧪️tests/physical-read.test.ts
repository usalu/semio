import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {lstat} from "node:fs/promises";
import {join} from "node:path";
import ts from "typescript";
import {readPhysicalFileV1,type FileObservationControlV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import cases from "./physical-read.json" with {type:"json"};

for(const row of cases)test(`publisher rejects physical ${row.mutation} during its bounded read`,async()=>{
 const source=readFileSync(join(import.meta.dir,"../🟦️.ts"),"utf8"),tree=ts.createSourceFile("publisher.ts",source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="read");
 if(!owner)throw Error("Actual publisher read owner required");
 const compiled=ts.transpileModule(owner.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext}}).outputText;
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"publisher-read-")),path=join(directory,"catalog.json");writeFileSync(path,"initial content");
 const observing=(file:string,control:FileObservationControlV1)=>readPhysicalFileV1(file,{...control,onProgress:step=>{control.onProgress(step);if(step.phase==="opened"){if(row.mutation==="replace"){renameSync(path,path+".old");writeFileSync(path,"initial content");}else writeFileSync(path,"changed content");}}});
 const read=new Function("lstat","readPhysicalFileV1",compiled+";return read;")(lstat,observing) as (path:string,signal:AbortSignal)=>Promise<string>;
 const db=new Database(":memory:");try{let refusal="";try{await read(path,new AbortController().signal);}catch(error){refusal=(error as {code?:string}).code??"";}expect(refusal).toBe(row.refusal);expect(db.query("select 'changed' as refusal").get()).toEqual({refusal});}finally{db.close();rmSync(directory,{recursive:true,force:true});}
});
