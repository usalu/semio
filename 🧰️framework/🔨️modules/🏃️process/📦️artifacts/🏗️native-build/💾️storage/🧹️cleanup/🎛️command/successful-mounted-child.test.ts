import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import cases from "./successful-mounted-child.json" with {type:"json"};
import schema from "./successful-mounted-child.schema.json" with {type:"json"};

test("successful mounted child provenance requires its exact closed receiver",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("owner.ts",source,ts.ScriptTarget.Latest,true),names=new Set(["captureFixedMountedSuccessfulChildV1","requireFixedMountedSuccessfulChildV1"]),nodes=tree.statements.filter((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&!!n.name&&names.has(n.name.text));expect(nodes).toHaveLength(2);
 const code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {captureFixedMountedSuccessfulChildV1,requireFixedMountedSuccessfulChildV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of cases){const token={},mounted={},enrollment={},facts={},image={},guard={},parent={},request={},source={request,enrollment,parent},child:any={stage:"ready",facts,image,guard,guardOwner:{}},fixed={receiver:child,parent,disposable:{request,enrollment}},_childParent=(child.fixedParent=fixed),scope:any={token,source,opened:true,fixedParent:fixed},fixedMountedReceivers=new WeakMap([[mounted,scope]]),fixedSuccessfulMountedChildren=new WeakMap(),ports={fixedMountedReceivers,fixedSuccessfulMountedChildren,requireFixedFundedMountedParentLifetimeV1:()=>{},verifyPersistentFacts:()=>{},checkAcceptedPhysicalCleanupV1:()=>{}};const owner=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=false;try{const witness=owner.captureFixedMountedSuccessfulChildV1(mounted,token);child.stage=row.closed?"closed":"ready";child.guard=row.closed?undefined:guard;if(!row.facts)child.facts={};owner.requireFixedMountedSuccessfulChildV1(witness,row.same?mounted:{},token,enrollment);accepted=true}catch{}const oracle=db.query("select ?1 and ?2 and ?3 as accepted").get(Number(row.same),Number(row.closed),Number(row.facts)) as {accepted:number};expect(accepted,row.id).toBe(row.expected);expect(accepted,row.id).toBe(Boolean(oracle.accepted));}}finally{db.close();}
});
