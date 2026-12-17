import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import ts from "typescript";
import fixture from "./native-scope.json" with {type:"json"};

test("the retained selected space is the actual MCP child scope",async()=>{
 const source=ts.createSourceFile("support.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="startMcpBoundWorkspaceChild");
 expect(fn).toBeDefined();const code=ts.transpileModule(fn!.getText(source).replace(/^export /u,"")+";return startMcpBoundWorkspaceChild;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token="fixture-only-token",envelope={capability:token},calls:unknown[][]=[],child={};
 const ports={requireMcpBinary:()=>"/held/mcp",existsSync:()=>true,deliverCredentialEnvelopeToChild:async(...args:unknown[])=>{calls.push(args);return child}};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));expect(await run("/repo",{port:7654},envelope,fixture.spaceId,{})).toBe(child);
 expect(calls).toHaveLength(1);expect(calls[0]![1]).toEqual(fixture.expectedArgs);expect(JSON.stringify(calls[0]![1])).not.toContain(token);expect((calls[0]![2] as {capability:string}).capability).toBe(token);
 using db=new Database(":memory:");expect(db.query("select ?1 = ?2 as exact").get((calls[0]![1] as string[])[4],fixture.spaceId)).toEqual({exact:1});
 const owner=readFileSync(new URL("../../🎛️commands/🏗️build-and-dev/🟦️.ts",import.meta.url),"utf8");expect(owner).toContain("withSuiteDelegatedCredentialV1(run,envelope,nativeSelection,nativeSurface");
});


test("delegated credential stays under its paid owner through callback terminal",async()=>{
 const path="../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎫️session/📦️published/🟦️.ts";
 const source=ts.createSourceFile("published.ts",readFileSync(new URL(path,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withDelegatedMcpCredentialV1");expect(fn).toBeDefined();
 const code=ts.transpileModule(fn!.getText(source).replace(/^export /u,"")+";return withDelegatedMcpCredentialV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],secret="fixture-secret",request={hubOrigin:"http://127.0.0.1:7654",spaceId:fixture.spaceId,token:secret,scopes:"workspace.read,artifact.write"};let active=false;
 const ports={requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>1,readDelegatedMcpRequestV1:(v:unknown)=>v,readNativeCallerAuthorityV1:()=>({repositoryRoot:"/held",original:{buildMode:"debug"}}),withRepositoryCacheStoreV1:(_a:unknown,_b:unknown,_c:unknown,_d:unknown,f:Function)=>f({storage:{},control:{}}),withArtifactScratchV1:(_a:unknown,f:Function)=>f({}),withArtifactDestinationTaskV1:async(_a:unknown,_b:unknown,f:Function)=>{active=true;events.push("admit");try{return await f({directory:"/held",control:{}})}finally{events.push("retire");active=false}},join:(a:string,b:string)=>a+"/"+b,policy:{maximumCredentialBytes:4096,maximumPathUnits:256},open:async()=>({writeFile:async(bytes:Buffer)=>{expect(bytes.toString()).toContain(secret);events.push("write")},stat:async()=>({isFile:()=>true,nlink:1,size:Buffer.byteLength(JSON.stringify({schema:"semio.hub.agent-credential/v1",hubOrigin:request.hubOrigin,spaceId:request.spaceId,audience:"edit",token:secret})+"\n"),mode:0o600}),close:async()=>{events.push("close")}})};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
 expect(await run({capabilities:{}},{},request,async(_path:string,_request:unknown)=>{expect(active).toBe(true);events.push("terminal");return 7})).toBe(7);
 expect(events).toEqual(["admit","write","close","terminal","retire"]);
 using db=new Database(":memory:");expect(db.query("select instr(?1, ?2) < instr(?1, ?3) as ordered").get(events.join(","),"terminal","retire")).toEqual({ordered:1});
 events.length=0;await expect(run({capabilities:{}},{},request,async()=>{events.push("terminal");throw Error("child failed")})).rejects.toThrow("child failed");expect(events.at(-1)).toBe("retire");expect(active).toBe(false);
});


test("the real child close owner settles before Hub retirement",async()=>{
 const source=ts.createSourceFile("owner.ts",readFileSync(new URL("../../🎛️commands/🏗️build-and-dev/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const declarations=["awaitMcpHubChildV1","retireMcpBeforeHubV1"].map(name=>{const f=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);expect(f).toBeDefined();return f!.getText(source).replace(/^export /u,"")});
 const code=ts.transpileModule(declarations.join("\n")+";return {awaitMcpHubChildV1,retireMcpBeforeHubV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const owner=new Function(code)(),child=new EventEmitter(),events:string[]=[];const terminal=owner.awaitMcpHubChildV1(child);const done=owner.retireMcpBeforeHubV1(terminal,async()=>{events.push("hub")});
 child.emit("exit",0,null);await Promise.resolve();expect(events).toEqual([]);events.push("close");child.emit("close",0,null);await done;expect(events).toEqual(fixture.shutdown);
 using db=new Database(":memory:");expect(db.query("select instr(?1, ?2) < instr(?1, ?3) as ordered").get(events.join(","),"close","hub")).toEqual({ordered:1});
});


test("delegation requires the exact writable selected document and human",()=>{
 const source=ts.createSourceFile("delegated.ts",readFileSync(new URL("./delegated.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireSuiteEditPlanV1");expect(fn).toBeDefined();
 const code=ts.transpileModule(fn!.getText(source).replace(/^export /u,"")+";return requireSuiteEditPlanV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,admit=new Function(code)();
 for(const row of fixture.delegationCases){const selection={userId:"user",spaceId:"space",documentId:"doc",pluginId:"note",appId:"editor"},session={sessionKind:"development-local",userId:"user",expiresAt:200},plan={expiresAtUnixMs:4102444800000,scope:{spaceId:"space",documentId:"doc"},package:{pluginId:"note"},surface:{appId:"editor",surfaceId:"surface",rendererTarget:"wgpu"},grant:{read:true,write:true}};if(row.change==="subject")session.userId="other";if(row.change==="space")plan.scope.spaceId="other";if(row.change==="document")plan.scope.documentId="other";if(row.change==="write")plan.grant.write=false;if(row.change==="expired")session.expiresAt=100;if(row.change==="app")plan.surface.appId="other";let allowed=true;try{admit(session,plan,selection,"surface",100)}catch{allowed=false}expect(allowed).toBe(row.allowed);using db=new Database(":memory:");expect(db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?7 = 1 and ?8 > ?9 and ?10 = ?11 as allowed").get(session.userId,selection.userId,plan.scope.spaceId,selection.spaceId,plan.scope.documentId,selection.documentId,+plan.grant.write,session.expiresAt,100,plan.surface.appId,selection.appId)).toEqual({allowed:+row.allowed});}
});


test("the real delegated owner revokes after its child terminal on success and failure",async()=>{
 const source=ts.createSourceFile("delegated.ts",readFileSync(new URL("./delegated.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),names=["requireSuiteEditPlanV1","bounded","withSuiteDelegatedCredentialV1"];
 const declarations=names.map(name=>{const f=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);expect(f).toBeDefined();return f!.getText(source).replace(/^export /u,"")});
 const code=ts.transpileModule(declarations.join("\n")+";return withSuiteDelegatedCredentialV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],secret="fixture-human",token="fixture-agent",selection={origin:fixture.origin,userId:"human",spaceId:"space",documentId:"doc",pluginId:"note",appId:"editor"},session={sessionKind:"development-local",userId:"human",authorizationGeneration:2,expiresAt:4102444800000,sessionBindingSha256:"binding"},plan={expiresAtUnixMs:4102444800000,scope:{spaceId:"space",documentId:"doc"},package:{pluginId:"note"},surface:{appId:"editor",surfaceId:"surface",rendererTarget:"wgpu"},grant:{read:true,write:true}};
 let badReceipt=false;const ports={withLocalHubRunTaskV1:async(_run:unknown,f:Function)=>f(),parseDirectorySessionAuthorityJsonV1:JSON.parse,parseDocumentOpenPlanV1:(v:unknown)=>v,randomBytes:()=>Buffer.from("fixture"),withDelegatedMcpCredentialV1:async(_i:unknown,_p:unknown,r:{token:string;scopes:string},f:Function)=>{events.push("credential");expect(r.token).toBe(token);expect(r.scopes).toBe("workspace.read,artifact.write");return f("/held/credential.json",r,{})},withMcpDelegationCleanupV1:async(work:Function,revoke:Function)=>{try{return await work()}finally{await revoke()}},fetch:async(url:string,init:RequestInit)=>{expect((init.headers as Record<string,string>).authorization).toBe(`Bearer ${secret}`);if(url.endsWith("/auth/sessions/me")){events.push("session");return new Response(JSON.stringify(session),{status:200})}if(url.endsWith("/open-plan")){events.push("plan");expect(JSON.parse(String(init.body)).requestedSurfaceId).toBe("surface");return new Response(JSON.stringify(plan),{status:200})}if(url.endsWith("/auth/agent-delegations")){events.push("create");return new Response(JSON.stringify({schema:"semio.hub.auth.agent-delegation-receipt/v1",delegationId:"fixture-id",agentPrincipalId:badReceipt?"agent:wrong":"agent:fixture-id",agentLabel:"Secure suite workspace agent",expiresAtMs:Date.now()+1800000,spaceId:"space",audience:"edit",token}),{status:201})}if(url.endsWith("/fixture-id/revoke")){events.push("revoke");return new Response(null,{status:204})}throw Error("unexpected route")}};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));for(const fail of [false,true]){events.length=0;const work=run({port:7654},{capability:secret,clientClass:"mcp",sessionKind:"development-local",authorizationGeneration:2,expiresAt:session.expiresAt},selection,"surface",{}, {},async()=>{events.push("child-close");if(fail)throw Error("child failed");return 9});if(fail)await expect(work).rejects.toThrow("child failed");else expect(await work).toBe(9);expect(events).toEqual(fixture.delegationLifecycle);using db=new Database(":memory:");expect(db.query("select instr(?1, ?2) < instr(?1, ?3) as ordered").get(events.join(","),"child-close","revoke")).toEqual({ordered:1});}
 events.length=0;badReceipt=true;await expect(run({port:7654},{capability:secret,clientClass:"mcp",sessionKind:"development-local",authorizationGeneration:2,expiresAt:session.expiresAt},selection,"surface",{}, {},async()=>{throw Error("unreachable")})).rejects.toThrow("Exact Hub edit delegation receipt required");expect(events.at(-1)).toBe("revoke");expect(events).not.toContain("credential");
 events.length=0;badReceipt=false;plan.grant.write=false;await expect(run({port:7654},{capability:secret,clientClass:"mcp",sessionKind:"development-local",authorizationGeneration:2,expiresAt:session.expiresAt},selection,"surface",{}, {},async()=>{throw Error("unreachable")})).rejects.toThrow("Exact writable");expect(events).not.toContain("create");
});
