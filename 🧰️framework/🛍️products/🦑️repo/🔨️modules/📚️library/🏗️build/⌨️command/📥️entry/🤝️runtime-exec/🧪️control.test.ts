import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createConnection,createServer} from "node:net";
import {randomBytes} from "node:crypto";
import {mkdtemp,rmdir,unlink,readFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import ts from "typescript";
import {createHeldBuildChildRequestsV1} from "./🟦️children.ts";
import {withHeldBuildClientV1} from "./🟦️client.ts";

test("private held control joins requests and rejects replay",async()=>{
 const text=await readFile(new URL("./🕸️control.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("control.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find((item):item is ts.FunctionDeclaration=>ts.isFunctionDeclaration(item)&&item.name?.text==="withHeldBuildControlV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,scope={},signal=new AbortController().signal,control={signal},parent={},db=new Database(":memory:"),calls:string[]=[];
 const bindings={createServer,randomBytes,mkdtemp,rmdir,unlink,tmpdir,join,requireReceivedExecRuntimeV1:()=>scope,requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},createHeldBuildChildRequestsV1},run=new Function(...Object.keys(bindings),code+";return withHeldBuildControlV1;")(...Object.values(bindings)),argv=["--tool=semio","--workers=off","run","@example/pdf:check","--language=en","--parallel=1"];
 try{await expect(run(parent,control,[argv],async(args:string[])=>{calls.push(JSON.stringify(args));},async(connection:{endpoint:string;nonce:string})=>{await new Promise<void>((accept,reject)=>{const intruder=createConnection(connection.endpoint);intruder.once("error",reject);intruder.once("connect",()=>intruder.write(JSON.stringify({nonce:"0".repeat(32)})+"\n"));intruder.once("close",()=>accept());});return withHeldBuildClientV1(connection,signal,async request=>{await request(argv);await expect(request(argv)).rejects.toThrow();});})).rejects.toThrow();expect((db.query("select count(*) n from json_each(?)").get(JSON.stringify(calls)) as {n:number}).n).toBe(1);expect(calls).toEqual([JSON.stringify(argv)]);}finally{db.close();}
});
