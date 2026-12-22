import {resolve,relative,dirname,join} from "node:path";
import {Database} from "bun:sqlite";
import {tmpdir} from "node:os";
import {CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {existsSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {readFile} from "node:fs/promises";
import ts from "typescript";
import * as routing from "@semio-tech/process/routing";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {readBuildMode,buildModeEnvironment} from "@semio-tech/process/build-mode";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {parse} from "smol-toml";
import cases from "./🧫️fixtures/🔣️.json";
import schema from "./🧫️fixtures/schema.json";
import {wasmRendererPlanV1,wasmRendererObservationDirectoryV1} from "../📋️plan/🟦️.ts";
import {cargoObservationOutputV1} from "@semio-tech/process/native-build";
import {requireCargoSelectedPathEnvelopeV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/🟦️.ts";
import {renderCargoProfileConfigurationV1} from "@semio-tech/repo-lib/cargo";

test("owned browser compiler retains canonical Cargo and transform selection",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases.cases){const projected={...row,raw:resolve(row.raw),binding:resolve(row.binding),optimized:resolve(row.optimized)},project=(value:string)=>value.startsWith("/")?resolve(value):value,selected=wasmRendererPlanV1(projected);expect(selected.cargo).toEqual(row.expectedCargo);expect(selected.bindgen).toEqual(row.expectedBindgen.map(project));expect(selected.optimizer).toEqual(row.expectedOptimizer?.map(project)??null);const issued=renderCargoProfileConfigurationV1({version:1,mode:row.mode,target:"wasm32-unknown-unknown",producer:"browser-canvas",operation:"build"},"Cargo.toml","repository"),text=issued.selectors.join("\n");expect(Bun.TOML.parse(text)).toEqual(parse(text));expect(parse(text).profile).toHaveProperty(row.mode);}
 for(const mode of cases.refusals)expect(()=>wasmRendererPlanV1({...cases.cases[0],mode})).toThrow();
});

test("browser compiler entry preserves the issued store phase and cancellation",async()=>{
 const {verifyHeldWgpuRendererV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/🟦️.ts"));
 const source=await readFile(new URL("../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true),declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="buildWasmRenderer");expect(declaration).toBeDefined();
 const code=ts.transpileModule(declaration!.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const row of cases.lifecycle)await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"renderer:entry-law",maximumElapsedMilliseconds:5000},{fixture:"browser-compiler"},Date.now()),async invocation=>{
  const parent=routing.createIssuedResourceControlV1(invocation,"renderer:parent",0),controller=new AbortController(),events:string[]=[],storage={},products={},sourceMemo={},store={storage,sourceBoundary:{},buildDirectory:"/owned/build",environment:{SENTINEL:"issued",SEMIO_BUILD_MODE:row.mode}},result={kind:"wgpu-wasm",profile:row.mode};
  let productPhase: ResourceLeaseControl;
  const values={requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,readBuildMode,scriptInvocationEnvironment:routing.scriptInvocationEnvironment,createRequestedIssuedResourceControlV1:routing.createRequestedIssuedResourceControlV1,buildBudgetMs:()=>0,relative,resolve,buildModeEnvironment,verifyHeldWgpuRendererV1,
   withRepositoryCacheStoreV1:async(_workspace:string,_kind:string,original:unknown,control:ResourceLeaseControl,body:(products:unknown,phase:ResourceLeaseControl)=>Promise<unknown>)=>{expect(original).toBe(invocation);routing.requireIssuedResourceControlRefinementV1(parent,control);productPhase=routing.createRequestedIssuedResourceControlV1(control,3000);events.push("products");try{return await body(products,productPhase);}finally{events.push("products-close");}},
   withRepositoryCompilerLaneV1:async(_workspace:string,mode:string,control:ResourceLeaseControl,environment:Record<string,string>,request:{crates:readonly string[]},body:(store:unknown,phase:ResourceLeaseControl)=>Promise<unknown>)=>{expect(control).toBe(productPhase);expect(mode).toBe(row.mode);expect(environment.SENTINEL).toBe("request");expect(request.crates).toEqual(["renderer"]);events.push("lane");const phase=routing.createRequestedIssuedResourceControlV1(control,1000);try{const value=await body(store,phase);checkResourceLeaseControl(phase);return value;}finally{events.push("lane-close");}},
   repositoryCargoSourceMemoV1:(owner:unknown)=>{expect(owner).toBe(store);return sourceMemo;},
   compileWasmRenderer:async(options:{storage:unknown;products:unknown;sourceMemo:unknown;environment:Record<string,string>;control:ResourceLeaseControl})=>{expect(options.storage).toBe(storage);expect(options.products).toBe(products);expect(options.sourceMemo).toBe(sourceMemo);expect(options.environment.SENTINEL).toBe("issued");expect(options.environment.SEMIO_BUILD_MODE).toBe(row.mode);routing.requireIssuedResourceControlRefinementV1(productPhase,options.control);events.push("compile");if(row.cancel)controller.abort(Error("Cancelled browser compile"));return result;}
  },run=Function(...Object.keys(values),code+";return buildWasmRenderer;")(...Object.values(values)),work=run({workspace:"/workspace",rustPackageRoot:"/workspace/renderer",componentRoot:"/workspace/component",profile:row.mode,invocation,control:parent,signal:controller.signal,environment:{SENTINEL:"request",SEMIO_BUILD_MODE:row.mode}});
  if(row.cancel)await expect(work).rejects.toThrow("Cancelled browser compile");else expect(await work).toEqual(result);expect(events).toEqual(row.events);expect(invocation.control.signal.aborted).toBe(false);
 });
});

test("renderer cut admission requires the issued owner and exact managed snapshot",async()=>{
 const source=await readFile(new URL("../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true),declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="rendererSourceCutV1");expect(declaration).toBeDefined();
 const code=ts.transpileModule(declaration!.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,digest="a".repeat(64),cut={sourceRoot:"/cut",sourceDigest:digest},events:string[]=[],invocation={},control={};
 const run=Function("requireOwnedPlaygroundSourceCutControlV1","repositoryCargoSnapshotEnvironmentV1",code+";return rendererSourceCutV1;")((original:unknown,value:unknown,phase:unknown)=>{expect(original).toBe(invocation);expect(value).toBe(cut);expect(phase).toBe(control);events.push("authority");return cut;},async(root:string,workspace:string)=>{expect(root).toBe("/cut");expect(workspace).toBe("/workspace");events.push("snapshot");return{SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:digest};});
 expect(await run({workspace:"/workspace",sourceCut:cut,invocation,control})).toEqual({cut,environment:{SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:digest}});expect(events).toEqual(["authority","snapshot","authority"]);
});

test("renderer rejects copied, foreign, retired and cancelled actual cuts",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"wc-")),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts")),{withOwnedPlaygroundSourceCutV1}=await import(join(library,"🎛️commands/🛠️dev/📸️cut/🟦️.ts")),{rendererSourceCutV1}=await import("../📜️script.ts"),argv=["dev","playground","generation3d","react","prototype","--source-cut"];
 try{writeFileSync(join(workspace,"package.json"),"original");const capabilities=createNativeBuildCallerCapabilitiesV1(workspace,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:renderer-cut",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async invocation=>{let escaped:unknown,phase!:ResourceLeaseControl;await withOwnedPlaygroundSourceCutV1(workspace,invocation,argv,async(cut,control)=>{escaped=cut;phase=control;const actual=await rendererSourceCutV1({workspace,invocation,control,sourceCut:cut});expect(actual?.cut).toBe(cut);expect(actual?.environment.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST).toBe(cut.sourceDigest);await expect(rendererSourceCutV1({workspace,invocation,control,sourceCut:{...cut}})).rejects.toThrow();const foreign=routing.createIssuedResourceControlV1(invocation,"test:foreign",0);await expect(rendererSourceCutV1({workspace,invocation,control:foreign,sourceCut:cut})).rejects.toThrow();const stop=new AbortController(),cancelled=routing.createRequestedIssuedResourceControlV1(control,0,stop.signal);stop.abort();await expect(rendererSourceCutV1({workspace,invocation,control:cancelled,sourceCut:cut})).rejects.toThrow();});await expect(rendererSourceCutV1({workspace,invocation,control:phase,sourceCut:escaped as never})).rejects.toThrow();});}finally{rmSync(workspace,{recursive:true,force:true});}
});

test("browser compiler retains the renewable Cargo deadline",async()=>{
 const source=await readFile(new URL("../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true);
 const compile=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="compileWasmRenderer");
 if(!compile||!ts.isFunctionDeclaration(compile)||!compile.body)throw Error("Browser compiler body required");
 const policy=compile.body.statements.filter(ts.isVariableStatement).flatMap(node=>[...node.declarationList.declarations]).find(node=>node.name.getText(tree)==="policy")?.initializer;
 if(!policy)throw Error("Browser Cargo policy required");
 const values={mode:"prototype",workspace:resolve("workspace"),sourceRoot:resolve("workspace"),options:{buildDirectory:resolve("build")},join,owned:(path:string)=>path,storage:{backing:{root:resolve("storage")}},control:{},compilerAdmissionBudgetV1:()=>3600000};
 const selected=Function(...Object.keys(values),"return ("+policy.getText(tree)+");")(...Object.values(values));
 expect(selected.budgetMs).toBe(0);
 const cargo=compile.body.statements.find(node=>ts.isExpressionStatement(node)&&ts.isAwaitExpression(node.expression)&&ts.isCallExpression(node.expression.expression)&&node.expression.expression.expression.getText(tree)==="buildCargoArtifacts");
 if(!cargo||!ts.isExpressionStatement(cargo)||!ts.isAwaitExpression(cargo.expression)||!ts.isCallExpression(cargo.expression.expression))throw Error("Browser Cargo call required");
 const [,,actualPolicy,actualOptions]=cargo.expression.expression.arguments;
 expect(actualPolicy?.getText(tree)).toBe("policy");
 expect(actualOptions&&ts.isObjectLiteralExpression(actualOptions)&&actualOptions.properties.some(property=>ts.isShorthandPropertyAssignment(property)&&property.name.text==="control")).toBe(true);
 if(!actualOptions||!ts.isObjectLiteralExpression(actualOptions))throw Error("Browser Cargo options required");
 const bound=actualOptions.properties.find(property=>ts.isPropertyAssignment(property)&&property.name.getText(tree)==="maximumObservationBytes");
 if(!bound||!ts.isPropertyAssignment(bound))throw Error("Browser Cargo observation limit required");
 const project=Function("authority","CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1","return "+bound.initializer.getText(tree));
 const db=new Database(":memory:");
 try{
  const independent=db.query("SELECT min(?1,?2) AS bytes");
  for(const row of cases.observationBounds){
   expect(independent.get(row.transportBytes,CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1)).toEqual({bytes:row.expectedBytes});
   expect(project({transport:{maximumBytes:row.transportBytes}},CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1)).toBe(row.expectedBytes);
  }
 }finally{db.close();}

});

test("browser compiler forwards the held lane recipe registration to Cargo",async()=>{
 const source=await readFile(new URL("../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true);
 const registration=(callee:string,index:number)=>{
  let initializer:ts.Expression|undefined;
  const visit=(node:ts.Node):void=>{
   if(ts.isCallExpression(node)&&node.expression.getText(tree)===callee){
    const options=node.arguments[index];
    if(options&&ts.isObjectLiteralExpression(options))for(const property of options.properties)if(ts.isPropertyAssignment(property)&&property.name.getText(tree)==="registerRecipeTarget")initializer=property.initializer;
   }
   ts.forEachChild(node,visit);
  };
  visit(tree);
  if(!initializer)throw Error("Missing browser recipe registration for "+callee);
  return Function("store","options","return "+initializer.getText(tree));
 };
 const target=resolve(cases.observation.expected),seen:string[]=[],registerRecipeTarget=(value:string)=>{seen.push(value);return value===target;};
 const forwarded=registration("compileWasmRenderer",0)({registerRecipeTarget},undefined);
 const cargo=registration("buildCargoArtifacts",3)(undefined,{registerRecipeTarget:forwarded});
 expect(cargo).toBe(registerRecipeTarget);
 expect(cargo(target)).toBe(true);
 expect(seen).toEqual([target]);
});

test("browser raw compiler evidence belongs to its fresh compiler observation namespace",()=>{const row=cases.observation,selected=wasmRendererObservationDirectoryV1(resolve(row.build),row.identity);expect(selected).toBe(resolve(row.expected));expect(cargoObservationOutputV1({version:1,directory:selected},resolve(row.build))).toBe(selected);expect(()=>cargoObservationOutputV1({version:1,directory:resolve(row.build,"semio-wasm-provenance",row.identity,"c")},resolve(row.build))).toThrow("fresh and belong");for(const identity of row.invalid)expect(()=>wasmRendererObservationDirectoryV1(resolve(row.build),identity)).toThrow();});


test("canonical package families fit the browser compiler envelope",async()=>{
 let codeRoot=import.meta.dirname;while(!existsSync(join(codeRoot,"MODULE.bazel"))){const parent=dirname(codeRoot);if(parent===codeRoot)throw Error("Defining source checkout required");codeRoot=parent;}
 for(const row of [...cases.fontPackages,...cases.rendererPackages,...cases.domainPackages]){const manifest=join(codeRoot,row.manifest),text=await readFile(manifest,"utf8"),native=Bun.TOML.parse(text) as {package:{name:string};lib?:{name?:string}},independent=parse(text) as {package:{name:string};lib?:{name?:string}};expect(native.package.name).toBe(row.name);expect(independent).toEqual(native);for(const flavor of ["posix","win32"] as const)expect(()=>requireCargoSelectedPathEnvelopeV1(cases.fontBuildDirectories[flavor],[{packageName:native.package.name,name:native.lib?.name??native.package.name.replaceAll("-","_"),platform:"wasm32-unknown-unknown",profileName:"prototype",kind:"library",operation:"build"}],flavor)).not.toThrow();}
});

test("managed WGPU rebases the exact held lane before Cargo can reuse an external source fingerprint",async()=>{
 const source=await readFile(new URL("../📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true);
 const compile=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="compileWasmRenderer");
 if(!compile||!ts.isFunctionDeclaration(compile)||!compile.body)throw Error("Browser compiler body required");
 const statements=compile.body.statements;
 const rebase=statements.findIndex(node=>ts.isIfStatement(node)&&node.expression.getText(tree)==="held"&&node.getText(tree).includes("rebaseBuildDirectoryToSnapshotV1"));
 const cargo=statements.findIndex(node=>ts.isExpressionStatement(node)&&ts.isAwaitExpression(node.expression)&&ts.isCallExpression(node.expression.expression)&&node.expression.expression.expression.getText(tree)==="buildCargoArtifacts");
 expect(rebase).toBeGreaterThanOrEqual(0);
 expect(rebase).toBeLessThan(cargo);
 const code=ts.transpileModule(statements[rebase]!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],control={};
 const ports={sourceRoot:"/new-cut",control,options:{buildDirectory:"/owned/lane"},owned:(path:string)=>{expect(path).toBe("/owned/lane");return path;},checkResourceLeaseControl:(phase:unknown)=>expect(phase).toBe(control),storage:{recheck:async()=>{events.push("storage");}},rendererSourceCutV1:async()=>{events.push("cut");},rebaseBuildDirectoryToSnapshotV1:async(args:{buildDirectory:string;root:string;check:()=>void})=>{expect(args.buildDirectory).toBe("/owned/lane");expect(args.root).toBe("/new-cut");args.check();events.push("rebase");return{rewritten:0,invalidated:0};}};
 const run=Function("held",...Object.keys(ports),"return (async()=>{"+code+"})();");
 await run(undefined,...Object.values(ports));
 expect(events).toEqual([]);
 await run({},...Object.values(ports));
 expect(events).toEqual(["rebase","storage","cut"]);
});
