import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import cases from "./cleanup-reacquire.json" with {type:"json"};
import schema from "./cleanup-reacquire.schema.json" with {type:"json"};

test("released original mapping lends only its accepted cleanup writer",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("mapping.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&n.name?.text==="withNativeStorageMappingCleanupWriterV1");
 expect(node).toBeDefined();const guard=tree.statements.find((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&n.name?.text==="requireNativeStorageMappingReacquiredCleanupWriterV1");expect(guard).toBeDefined();
 const code=ts.transpileModule([node!,guard!].map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {withNativeStorageMappingCleanupWriterV1,requireNativeStorageMappingReacquiredCleanupWriterV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of cases){const writer={},enrollment={},loan={},binding={root:"/parent",identity:"same",leaseDirectory:"/lease"},scope={live:!row.released,mode:"exclusive",enrollment:row.same?enrollment:{},loan:row.loan?loan:undefined,binding},writers=new WeakMap([[writer,scope]]),cleanupMappingWriters=new WeakMap(),events:string[]=[],ports={writers,cleanupMappingWriters,withAcceptedResourceLeaseCleanupRetirementWriterV1:async(actual:unknown,run:Function)=>{if(actual!==loan)throw Error("loan");events.push("lock");try{return await run({})}finally{events.push("unlock")}},requireAcceptedResourceLeaseCleanupWriterV1:()=>events.push("proof")};const owner=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=false,escaped:unknown;try{await owner.withNativeStorageMappingCleanupWriterV1(writer,enrollment,async(token:unknown)=>{escaped=token;expect(cleanupMappingWriters.get(token)?.live).toBe(true);owner.requireNativeStorageMappingReacquiredCleanupWriterV1(token,enrollment,binding);expect(()=>owner.requireNativeStorageMappingReacquiredCleanupWriterV1(token,enrollment,{...binding,identity:"other"})).toThrow();events.push("body")});accepted=true}catch{}const oracle=db.query("select ?1 and ?2 and ?3 as accepted").get(Number(row.released),Number(row.same),Number(row.loan)) as {accepted:number};expect(accepted,row.id).toBe(row.expected);expect(accepted,row.id).toBe(Boolean(oracle.accepted));if(accepted){expect(events).toEqual(["lock","proof","proof","body","proof","unlock"]);expect(cleanupMappingWriters.get(escaped)?.live).toBe(false);expect(()=>owner.requireNativeStorageMappingReacquiredCleanupWriterV1(escaped,enrollment,binding)).toThrow();}}}finally{db.close();}
});
