import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import ts from "typescript";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
test("model issuer forwards only the authenticated publication callback",async()=>{
 const p=base+"📦️model/🟦️.ts",source=await readFile(p,"utf8"),tree=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true),calls:import("typescript").CallExpression[]=[];
 function visit(n:import("typescript").Node){if(ts.isCallExpression(n)&&n.expression.getText(tree)==="stageRepositoryArtifacts")calls.push(n);ts.forEachChild(n,visit)}visit(tree);
 const db=new Database(":memory:");try{const oracle=db.query("select 4 n").get() as {n:number};expect(calls).toHaveLength(1);expect(calls[0]!.arguments.length).toBe(oracle.n);expect(calls[0]!.arguments[3]!.getText(tree)).toContain("onPublished:options.onModelPublished")}finally{db.close()}
});
test("describe forwards a distinct model proof callback",async()=>{
 const files=[base+"🏗️build/🧩️driver-stages/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts"];
 for(const p of files)expect(await readFile(p,"utf8"),p).toContain("onModelPublished");
});

test("real describe wrapper preserves both callbacks and the Original",async()=>{
 const {resolve}=await import("node:path"),{spyOn}=await import("bun:test"),workspace=process.cwd();
 const release=await import(resolve(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts"));
 const wrapper=await import(resolve(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts"));
 const runtime=await import(resolve(workspace,"🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
 const support=async()=>{},model=async()=>{};let observed:unknown[]=[];
 const spy=spyOn(release.ComponentsScript.prototype,"run").mockImplementation(async function(args,a,b){observed=[this.invocation,args,a,b]});
 try{await runtime.withScriptProcessEnvelope(runtime.createScriptProcessEnvelope({version:1,owner:"model-proof-handoff-test",maximumElapsedMilliseconds:5000},{fixture:"model"},Date.now()),async original=>{
  await wrapper.describeBrowserComponentsV1(workspace,workspace,original,["flow"],support,model);
  expect(observed[0]).toBe(original);expect(observed[2]).toBe(support);expect(observed[3]).toBe(model);
 });expect(spy).toHaveBeenCalledTimes(1)}finally{spy.mockRestore()}
});

test("coordinator forwards a genuine publisher proof into the frozen collector",async()=>{
 const {resolve,join}=await import("node:path"),{mkdir,mkdtemp,writeFile,rm}=await import("node:fs/promises"),workspace=process.cwd(),load=(p:string)=>import(resolve(workspace,p));
 const site=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts"),held=await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts"),publication=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"),birth=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts"),runtime=await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"),capacity=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
 const generated=resolve(workspace,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const directory=await mkdtemp(join(generated,"model-proof-"));
 try{const source=join(directory,"source"),destination=join(directory,"model"),leaseDirectory=join(directory,"leases");await writeFile(source,"model proof witness");await mkdir(leaseDirectory);const capabilities=await birth.rootDevBrowserFreshCapabilitiesV1(workspace,["dev","browser-site","flow","release","--component-source="+"a".repeat(64)],{});
 await runtime.withScriptProcessEnvelope(runtime.createScriptProcessEnvelope({version:1,owner:"site-model-callback-test",maximumElapsedMilliseconds:20000},capabilities,Date.now()),async(invocation:unknown)=>{const control=capacity.scriptCompilerAdmissionControlV1(invocation,"browser:site",0);let consumed=false;await held.withFrozenLocalSiteGenerationsV1(invocation,control,async(report:(proof:unknown)=>Promise<void>)=>publication.stageArtifacts(destination,"test:model",new Map([["value",source]]),{control,leaseDirectory,onPublished:site.nativeSiteModelPublicationV1(report)}),async()=>{consumed=true});expect(consumed).toBe(true)});
 }finally{await rm(directory,{recursive:true,force:true})}
});

test("serial pinned site captures each genuine support publication and both model proofs",async()=>{
 const {resolve,join}=await import("node:path"),{mkdir,mkdtemp,writeFile,readFile,rm}=await import("node:fs/promises"),repo=process.cwd(),load=(p:string)=>import(resolve(repo,p));
 const site=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts"),plan=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🟦️.ts"),generations=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts"),held=await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts"),publication=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"),caller=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts"),runtime=await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"),capacity=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts"),paths=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
 const generated=resolve(repo,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const workspace=await mkdtemp(join(generated,"serial-"));
 try{const products=paths.repositoryCachePartitionRootDataV1(workspace,"products"),leaseDirectory=join(workspace,"leases"),source=join(workspace,"source"),outputs=[{path:join(products,"preview"),owner:"support:preview"},{path:join(products,"shard"),owner:"support:shard"}];await mkdir(products,{recursive:true});await mkdir(leaseDirectory);const capabilities=caller.createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site","flow","release","--component-source="+"a".repeat(64)],"repo",{SEMIO_BUILD_MODE:"release"});const declaration={version:1,mode:"release",outputs};
 await runtime.withScriptProcessEnvelope(runtime.createScriptProcessEnvelope({version:1,owner:"site-serial-custody-test",maximumElapsedMilliseconds:20000},capabilities,Date.now()),async(invocation:unknown)=>{const control=capacity.scriptCompilerAdmissionControlV1(invocation,"browser:site",0);let previous:any,last:any,modelReports=0,entered=false;const events:string[]=[];
 await generations.withNativeSiteGenerationsV1(invocation,control,declaration,async(finalSupport:any)=>{last=finalSupport;await held.withFrozenLocalSiteGenerationsV1(invocation,control,async(modelReport:(proof:unknown)=>Promise<void>)=>{await plan.runNativeSiteComponentPublicationsV1({signal:control.signal,components:["alpha","beta"],pinned:true,produce:async(ids:string[],retain:boolean)=>{const publish=async(scope:any)=>scope.produce(outputs,async(report:(proof:unknown)=>Promise<void>)=>{for(const output of outputs){await writeFile(source,ids[0]+":"+output.owner);await publication.stageArtifacts(output.path,output.owner,new Map([["value",source]]),{control,leaseDirectory,onPublished:async(_generation:unknown,proof:unknown)=>{events.push(ids[0]+":"+output.owner);await report(proof)}})}await writeFile(source,ids[0]+":model");await publication.stageArtifacts(join(products,ids[0]+"-model"),"model:"+ids[0],new Map([["value",source]]),{control,leaseDirectory,onPublished:site.nativeSiteModelPublicationV1(async(proof:unknown)=>{modelReports++;await modelReport(proof)})})});if(retain)await publish(finalSupport);else await generations.withNativeSiteGenerationsV1(invocation,control,declaration,async(scope:any)=>{previous=scope;await publish(scope)})}})},async()=>{entered=true;expect(generations.requireNativeSiteGenerationsV1(finalSupport,invocation,outputs)).toBe(finalSupport);expect(await readFile(join(outputs[0].path,"value"),"utf8")).toBe("beta:support:preview");expect(await readFile(join(outputs[1].path,"value"),"utf8")).toBe("beta:support:shard")})});
 expect(entered).toBe(true);expect(modelReports).toBe(2);expect(events).toEqual(["alpha:support:preview","alpha:support:shard","beta:support:preview","beta:support:shard"]);expect(()=>generations.requireNativeSiteGenerationsV1(previous,invocation,outputs)).toThrow();expect(()=>generations.requireNativeSiteGenerationsV1(last,invocation,outputs)).toThrow();
 });
 }finally{await rm(workspace,{recursive:true,force:true})}
});
