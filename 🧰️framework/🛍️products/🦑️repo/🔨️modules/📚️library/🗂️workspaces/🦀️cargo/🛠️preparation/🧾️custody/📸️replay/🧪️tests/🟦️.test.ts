import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {createRetainedCargoPreparationBridgeV1,retainedCargoPreparationEnvironmentV1} from "../../🟦️.ts";
import {assertRetainedRecipeRowsV1} from "../🟦️.ts";

test("neutral retained recipe compares real overlay and held cut bytes",()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("Ticket artifact root required");const box=mkdtempSync(join(resolve(artifacts),"recipe-")),overlay=join(box,"o"),cut=join(box,"c"),sha=(value:string)=>createHash("sha256").update(value).digest("hex"),db=new Database(":memory:");
 try{
  for(const root of [overlay,cut]){mkdirSync(root,{recursive:true});for(const [name,value] of Object.entries(fixture.files))writeFileSync(join(root,name),value);}
  const row=(name:string)=>({path:join(overlay,name),kind:"file" as const,sha256:sha(fixture.files[name as keyof typeof fixture.files])}),recipe={version:1 as const,root:overlay,sourceRoot:overlay,script:join(overlay,"script.js"),command:["generate"],sources:[row("script.js")],resolverInputs:[],inputs:[row("input.json")],outputs:[row("output.json")],resolutions:[]},rows=new Map(Object.entries(fixture.files).map(([name,value])=>[name,sha(value)]));
  assertRetainedRecipeRowsV1(overlay,cut,rows,[recipe]);expect(()=>assertRetainedRecipeRowsV1(overlay,cut,rows,[{...recipe,sourceRoot:resolve(".")}])).toThrow();expect(()=>assertRetainedRecipeRowsV1(overlay,cut,rows,[{...recipe,resolutions:[{source:recipe.script,specifier:"x",selected:join(overlay,"missing.js")}]}])).toThrow();expect(()=>assertRetainedRecipeRowsV1(overlay,cut,new Map(),[recipe])).toThrow();expect(db.query("select ?1=?2 as equal").get(recipe.outputs[0].sha256,rows.get("output.json"))).toEqual({equal:1});
  writeFileSync(join(overlay,"output.json"),"changed");expect(()=>assertRetainedRecipeRowsV1(overlay,cut,rows,[recipe])).toThrow();writeFileSync(join(overlay,"output.json"),fixture.files["output.json"]);
  writeFileSync(join(cut,"input.json"),"changed");expect(()=>assertRetainedRecipeRowsV1(overlay,cut,rows,[recipe])).toThrow();
 }finally{db.close();rmSync(box,{recursive:true,force:true});}
});

test("forged overlay cannot issue a retained preparation bridge",()=>{expect(()=>createRetainedCargoPreparationBridgeV1({} as never,{} as never,{} as never,{} as never)).toThrow();});

test("forged bridge cannot project child authority",()=>{expect(()=>retainedCargoPreparationEnvironmentV1({} as never,{} as never,{})).toThrow();});

test("retained child projection preserves the authored native grant",async()=>{
 const ts=(await import("typescript")).default,Ajv=(await import("ajv")).default,{readFileSync}=await import("node:fs"),{createNativeBuildCallerCapabilitiesV1}=await import("../../../../../../🏗️build/📥️caller/🟦️.ts"),{readNativeCallerAuthorityV1}=await import("../../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"),schema=(await import("../../../../../../🏗️build/🧬️schema/📥️caller.json",{with:{type:"json"}})).default;
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="retainedCargoPreparationEnvironmentV1");if(!fn)throw Error("Actual projection required");const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),workspace=resolve("."),overlay=resolve("/tmp/recipe-overlay"),cut=resolve("/tmp/recipe-cut"),caps=createNativeBuildCallerCapabilitiesV1(workspace,["dev","playground","s","react","prototype"],"nx",{SEMIO_BUILD_MODE:"prototype"}),bridge={},control={},owner={invocation:{},cut:{},overlay:{},control:{}},facts={workspace,sourceRoot:cut,overlayRoot:overlay},original={version:1,policy:{version:1,owner:"test",maximumElapsedMilliseconds:1000},capabilities:caps,deadlineEpochMilliseconds:null};let issued:unknown;
 const ports={retainedBridges:new WeakMap([[bridge,owner]]),retainedRootV1:()=>overlay,requireRetainedPlaygroundPreparationOverlayV1:()=>facts,readIssuedScriptProcessEnvelopeV1:()=>original,readNativeCallerAuthorityV1,scriptProcessEnvironment:(v:unknown)=>{issued=v;return {};},scriptResourceProcessEnvironmentV1:(_:unknown,x:unknown)=>x};const project=new Function(...Object.keys(ports),code+";return retainedCargoPreparationEnvironmentV1;")(...Object.values(ports));project(bridge,control,{});const result=issued as typeof original;expect(new Ajv().validate(schema,result.capabilities)).toBe(true);expect(result.capabilities.workspaceRoot).toBe(overlay);expect(result.capabilities.codeRoot).toBe(overlay);expect(result.capabilities.sourceRoot).toBe(cut);expect(result.capabilities.originalRoot).toBe(workspace);expect(result.capabilities.native).toEqual(caps.native);expect(result.capabilities.arguments).toEqual(caps.arguments);expect(result.policy).toEqual(original.policy);
});
