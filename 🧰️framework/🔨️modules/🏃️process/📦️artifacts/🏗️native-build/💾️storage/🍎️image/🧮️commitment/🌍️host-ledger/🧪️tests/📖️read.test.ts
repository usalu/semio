import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";

test("journal observation requires its exact writer and unchanged private record",()=>{
 const source=readFileSync(new URL("../📤️publication.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("publication.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&n.name?.text==="readHostCommitmentJournalV1");expect(node).toBeDefined();
 const code=ts.transpileModule(node!.getText(tree).replace(/^export /u,"")+";return readHostCommitmentJournalV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of [{writer:1,stable:1,expected:1},{writer:0,stable:1,expected:0},{writer:1,stable:0,expected:0}]){let calls=0;const input={directory:"/private",containerUuid:"a",writer:{},control:{}},ports={hostCommitmentLedgerResourceV1:()=>"resource",resourceLeasePathV1:()=>"/lease",requireResourceLeaseWriterProofV1:()=>{if(!row.writer)throw Error("writer")},privateDirectory:()=>"identity",privateSnapshot:()=>({bytes:Buffer.from('{"version":1,"containerUuid":"a","events":[]}'),stamp:row.stable||calls++===0?"original":"changed"}),projectHostCommitmentJournalV1:()=>({rows:[],heldBytes:0,containerUuid:"a"}),protocol:{snapshotSuffix:".json"},join};const read=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=false;try{accepted=read(input).heldBytes===0}catch{}const oracle=db.query("select ?1 and ?2 as accepted").get(row.writer,row.stable) as {accepted:number};expect(accepted).toBe(Boolean(row.expected));expect(accepted).toBe(Boolean(oracle.accepted));}}finally{db.close();}
});
