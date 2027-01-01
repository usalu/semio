import {expect,mock,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("native site forwards the exact live proof and verified core observer across its owners",async()=>{
 const base=new URL("../../📜️script.ts",import.meta.url),pin=new URL("../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts",base),collector=new URL("../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts",base),group=new URL("../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts",base);
 mock.module(pin.href,()=>({requirePinnedLocalSiteSelectionV1:()=>{}}));
 mock.module(collector.href,()=>({requireNativeSiteGenerationsV1:(value:unknown)=>value}));
 mock.module(group.href,()=>({localSiteBrowserSupportRequestsV1:()=>[]}));
 const frontend=new URL("../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🌐️frontend/🟦️.ts",base);
 const control={},lane={},frontendEnvironment={SEMIO_WORKSPACE_ROOT:"/frozen"};
 const frozenCalls:unknown[][]=[];
 mock.module(frontend.href,()=>({withFrozenBrowserFrontendV1:async(workspace:unknown,invocation:unknown,heldControl:unknown,heldLane:unknown,build:(root:string,environment:typeof frontendEnvironment)=>Promise<string>)=>{
  frozenCalls.push([workspace,invocation,heldControl,heldLane]);
  return build("/frozen",frontendEnvironment);
 }}));
 const {LocalSiteBuildScript}=await import(base.href),obj=Object.create(LocalSiteBuildScript.prototype),invocation={},generation={},support={},pinned={control,lane},proof={},cores=[{pluginId:"neutral",file:"core",path:"/core",bytes:1,sha256:"a".repeat(64)}];
 obj.invocation=invocation;obj.repoRoot="/";let received:unknown;let receivedFrontend:unknown;obj.buildDistributionV1=async(_args:unknown,options:unknown,_catalog:unknown,frontend:unknown)=>{received=options;receivedFrontend=frontend;return "built";};
 const published=async(value:unknown)=>expect(value).toBe(proof),observe=(value:unknown)=>expect(value).toBe(cores);
 expect(await obj.runWithNativeGenerationsV1(["neutral","react","release"],generation,support,pinned,published,observe)).toBe("built");
 expect(frozenCalls).toHaveLength(1);
 expect(frozenCalls[0]).toEqual(["/",invocation,control,lane]);
 expect(frozenCalls[0]?.[2]).toBe(control);
 expect(frozenCalls[0]?.[3]).toBe(lane);
 expect(receivedFrontend).toEqual({root:"/frozen",environment:frontendEnvironment});
 const options=received as {onPublished:(proof:unknown)=>Promise<void>;onCores:(cores:unknown)=>void};await options.onPublished(proof);options.onCores(cores);
 const source=readFileSync(base,"utf8"),tree=ts.createSourceFile("distribution.ts",source,ts.ScriptTarget.Latest,true),rows:string[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&["buildViteArtifact","withLocalSiteBrowserGroupV1"].includes(node.expression.getText(tree)))rows.push(node.getText(tree));ts.forEachChild(node,visit);};visit(tree);
 const db=new Database(":memory:");db.run("create table calls(text text)");for(const row of rows)db.run("insert into calls values (?)",[row]);
 expect((db.query("select count(*) n from calls where text like '%onPublished%'").get() as {n:number}).n).toBe(1);
 expect((db.query("select count(*) n from calls where text like '%receipts?.onCores?.(cores)%'").get() as {n:number}).n).toBe(1);db.close();
});

test("publication observer preserves native proof and regular release record",async()=>{
 const {distributionPublicationObserverV1}=await import("../../📜️script.ts");
 const generation={path:"/artifact",owner:"owner",files:[]},proof={} as never,seen:unknown[]=[];
 const native=distributionPublicationObserverV1("release",true,false,async(value)=>{seen.push(value)},()=>{throw Error("native must not write regular receipt")});
 await native!(generation,proof);expect(seen).toEqual([proof]);
 const regular=distributionPublicationObserverV1("release",false,false,undefined,value=>seen.push(value));await regular!(generation,proof);expect(seen.at(-1)).toBe(generation);
 expect(distributionPublicationObserverV1("prototype",false,false,undefined,()=>{})).toBeUndefined();
 expect(distributionPublicationObserverV1("release",false,true,undefined,()=>{})).toBeUndefined();
});

test("the Vite artifact publisher forwards its invocation-bound proof",()=>{
 const file=new URL("../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts",import.meta.url);
 const tree=ts.createSourceFile("vite.ts",readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);
 const observerCalls:ts.CallExpression[]=[];
 const visit=(node:ts.Node):void=>{
  if(ts.isCallExpression(node)&&ts.isNonNullExpression(node.expression)&&ts.isPropertyAccessExpression(node.expression.expression)
      &&node.expression.expression.name.text==="onPublished")observerCalls.push(node);
  ts.forEachChild(node,visit);
 };
 visit(tree);
 expect(observerCalls).toHaveLength(1);
 const [generation,proof]=observerCalls[0]!.arguments;
 expect(proof?.getText(tree)).toBe("proof");
 expect(generation&&ts.isCallExpression(generation)&&generation.arguments[0]?.getText(tree)).toBe(proof?.getText(tree));
});
