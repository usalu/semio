import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import ts from"typescript";

test("the overlay child reuses the owner-held implementation pin",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cut.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withOwnedPlaygroundOverlayChildV1"&&row.body);
 if(!node)throw Error("Actual overlay child required");const code=ts.transpileModule(node.getText(tree).replace("export async function","async function")+";return withOwnedPlaygroundOverlayChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const invocation={},control={},cut={sourceRoot:"/cut",sourceDigest:"digest"},overlay={root:"/overlay",sourceDigest:"digest"},environment={SEMIO_SEALED_PARTITION_PIN:"owner-token"},cutOwner={workspace:"/live",argv:[]},overlayOwner={invocation,cut,control,dev:1n,ino:2n},cuts=new WeakMap([[cut,cutOwner]]),overlays=new WeakMap([[overlay,overlayOwner]]),overlaySeals=new WeakMap([[overlay,{invocation,cut,control,environment}]]);let children=0;
 const ports={requireOwnedPlaygroundSourceCutV1:()=>{},requireOwnedPlaygroundSourceOverlayV1:()=>{},cuts,overlays,overlaySeals,requireIssuedResourceControlRefinementV1:()=>{},lstat:async()=>({isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino:2n}),readOwnedBuildInvocationV1:()=>({native:{transport:{maximumBytes:1024,maximumLines:8},child:{maximumElapsedMilliseconds:1000}}}),requireCheckoutSnapshotRootV1:async()=>({digest:"digest"}),join,playgroundChildEnvironmentV1:(env:object)=>env,scriptInvocationEnvironment:()=>({}),withOwnedResidentCommandChannelV1:async(_exec:unknown,_args:unknown,_cwd:unknown,options:{env:Record<string,string>})=>{children++;expect(options.env.SEMIO_SEALED_PARTITION_PIN).toBe("owner-token");return {value:{status:0,signal:null}};},refuseDevV1:()=>Error("wrong owner")};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));await run(invocation,cut,overlay,control,{sinks:{}});expect(children).toBe(1);overlaySeals.set(overlay,{invocation:{},cut,control,environment});await expect(run(invocation,cut,overlay,control,{sinks:{}})).rejects.toThrow("wrong owner");expect(children).toBe(1);
});
