import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-prospect.json";
import closedCases from "./mounted-closed.json" with {type:"json"};

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const nodes=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&["captureFixedMountedProspectV1","requireFixedMountedProspectV1"].includes(node.name?.text??""));
 expect(nodes).toHaveLength(2);
 const js=ts.transpileModule(nodes.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return {captureFixedMountedProspectV1,requireFixedMountedProspectV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token={},control={},request={directory:"/child",filesystemBytes:10,maximumPhysicalBytes:11},enrollment={},writer={},creatorControl={},parent={},fixedMountedProspects=new WeakMap();let effects=0;
 const ports={fixedMountedProspects,withFixedFundedMountedParentV1:async(actual:unknown,_control:unknown,run:Function)=>{if(actual!==token)throw Error("token");return run({request,parent,enrollment,writer,creatorControl,check:()=>{}});},requireIssuedResourceControlRefinementV1:()=>{}};
 const api=new Function(...Object.keys(ports),js)(...Object.values(ports));
 const options={directory:"/child",filesystemBytes:row.fault==="geometry"?9:10,maximumPhysicalBytes:11,control};
 const db=new Database(":memory:");
 try{
  const expected=db.query("select case when ?1='none' then 'accepted' else 'refused' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
  const operation=async()=>{const prospect=await api.captureFixedMountedProspectV1(token,options,async()=>{effects++;},async()=>{effects++;});api.requireFixedMountedProspectV1(row.fault==="copy"?{}:prospect,token,request,enrollment,row.fault==="writer"?{}:writer,creatorControl);};
  if(row.outcome==="accepted")await operation();else await expect(operation()).rejects.toThrow();
  expect(effects).toBe(0);
 }finally{db.close();}
});

test("only the exact completely closed mounted reader proves its handoff",()=>{const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="requireFixedMountedReceiverClosedV1");if(!node)throw Error("Closed receiver owner required");const js=ts.transpileModule(node.getText(source).replace(/^export /u,"")+";return requireFixedMountedReceiverClosedV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;using db=new Database(":memory:");for(const row of closedCases){const token={},receiver={},owner={},mounted={stage:row.fault==="stage"?"ready":"closed",guard:row.fault==="guard"?{}:undefined,guardOwner:owner,unresolvedChild:row.fault==="unresolved"?{}:undefined} as Record<string,unknown>,fixed={token,mounted:receiver,receiver:mounted};mounted.fixedParent=row.fault==="parent"?{}:fixed;const fixedMountedReceivers=new WeakMap([[receiver,{token,opened:true,fixedParent:fixed}]]),run=Function("fixedMountedReceivers","nativeImageBorrowerReleasedV1",js)(fixedMountedReceivers,()=>row.fault!=="borrower"),oracle=db.query("SELECT ?1='none' AS accepted").get(row.fault) as{accepted:number};let accepted=true;try{run(receiver,row.fault==="token"?{}:token);}catch{accepted=false;}expect(accepted,row.fault).toBe(row.accepted);expect(Boolean(oracle.accepted),row.fault).toBe(row.accepted);}});

test("accepted Fixed writer enters its own mounted receiver once and keeps failed cleanup charged", async () => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const names=["requireFixedMountedProspectV1","acceptFixedMountedProspectV1","requireFixedMountedReceiverV1","openFixedMountedReceiverV1","settleFixedMountedReceiverV1"];
 const nodes=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(nodes).toHaveLength(names.length);
 const js=ts.transpileModule(nodes.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return {acceptFixedMountedProspectV1,requireFixedMountedReceiverV1,openFixedMountedReceiverV1,settleFixedMountedReceiverV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token={},prospect={},request={directory:"/child"},enrollment={},writer={},creatorControl={},lease={},loan={},parent={},control={},stage=()=>{},verifyMounted=()=>{},image={};
 const sourceScope={token,request,enrollment,writer,creatorControl,parent,stage,verifyMounted,options:{directory:"/child",leaseDirectory:"/lease",control},attached:false};
 const fixedMountedProspects=new WeakMap([[prospect,sourceScope]]),fixedMountedReceivers=new WeakMap();let opens=0;
 const ports={fixedMountedProspects,fixedMountedReceivers,requireFixedFundedMountedParentLifetimeV1:()=>{},resourceLeasePathV1:()=>"/lease/file",requireAcceptedResourceLeaseRetainedBodyV1:(actual:unknown)=>expect(actual).toBe(loan),requireResourceLeaseWriterProofV1:()=>{},captureResourceLeaseWriterProofV1:(actual:unknown)=>{expect(actual).toBe(lease);return writer;},withFixedFundedMountedTransferV1:async(actual:unknown,_receiver:unknown,_control:unknown,run:Function)=>{expect(actual).toBe(token);return run({parent,request,enrollment,writer,creatorControl,check:()=>{}});},withNativeOpenLifetimeV1:async(_control:unknown,run:Function)=>run(control,()=>{}),openPersistentNativeImageBodyV1:async(_input:unknown,_control:unknown,_parent:unknown,_lifetime:unknown,_preparation:unknown,_existing:unknown,fixed:Record<string,any>)=>{opens++;expect(fixed.token).toBe(token);expect(fixed.parent).toBe(parent);expect([fixed.disposable.lease,fixed.disposable.loan,fixed.disposable.stage,fixed.disposable.verifyMounted]).toEqual([lease,loan,stage,verifyMounted]);return image;}};
 const api=new Function(...Object.keys(ports),js)(...Object.values(ports));
 const receiver=api.acceptFixedMountedProspectV1(prospect,token,request,enrollment,writer,creatorControl,lease,loan);
 api.requireFixedMountedReceiverV1(receiver,prospect,token,request,enrollment,lease,loan);
 expect(()=>api.acceptFixedMountedProspectV1(prospect,token,request,enrollment,writer,creatorControl,lease,loan)).toThrow();
 expect(await api.openFixedMountedReceiverV1(receiver,token)).toBe(image);
 expect(()=>api.openFixedMountedReceiverV1(receiver,token)).toThrow();
 await expect(api.settleFixedMountedReceiverV1(receiver,token,enrollment)).rejects.toThrow("Original Fixed mounted receiver cleanup required");
 expect(opens).toBe(1);
});
