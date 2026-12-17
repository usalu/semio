import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🧭️dispatch.json" with {type:"json"};

test("directory existing recovery dispatch preserves host, mode and original fixed owner",async()=>{
 const source=ts.createSourceFile("directory.ts",readFileSync(new URL("../../../🔌️backends/📁️directory-partition/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),declaration=source.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="openExistingDirectoryPartitionStorageV1");
 if(!declaration)throw Error("Original directory existing receiver required");
 expect(source.text).toContain("openExisting:openExistingDirectoryPartitionStorageV1");
 const script=ts.transpileModule(declaration.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){let calls=0,checked=0;const control={},options={control},owner={};const run=Function("checkResourceLeaseControl","directoryPartitionHostV1","openExistingNativeFixedPlatformV1",script+";return openExistingDirectoryPartitionStorageV1;")((value:unknown)=>{expect(value).toBe(control);checked++;},()=>row.host,(value:unknown)=>{expect(value).toBe(options);calls++;return Promise.resolve(owner);}) as (options:unknown,mode:string)=>Promise<unknown>;let result:unknown;try{result=await run(options,row.mode);}catch{}const oracle=db.query("SELECT (?1 = 1 AND ?2 IN ('mounted','maintenance')) AS admitted").get(Number(row.host),row.mode) as {admitted:number};expect(Boolean(oracle.admitted)).toBe(row.admitted);expect(result===owner).toBe(row.admitted);expect(calls).toBe(Number(row.admitted));expect(checked).toBe(1);}}finally{db.close();}
});
