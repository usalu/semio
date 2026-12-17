import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import fixture from "./admission.json" with {type:"json"};
import {retryWasmCargoOnTempfailV1} from "../🟦️.ts";

test("every Wasm Cargo branch uses compiler admission and retains the jobserver",()=>{
 const schema={type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",minItems:2,items:{type:"object",additionalProperties:false,required:["threads","command","wrapped"],properties:{threads:{type:"boolean"},command:{type:"string"},wrapped:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("wasm.ts",source,ts.ScriptTarget.Latest,true),calls:string[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node.expression.getText(tree));ts.forEachChild(node,visit);};visit(tree);
 const db=new Database(":memory:");try{db.exec("create table cases(threads integer, command text, wrapped integer)");for(const row of fixture.cases)db.query("insert into cases values(?,?,?)").run(Number(row.threads),row.command,Number(row.wrapped));
 const expected=db.query("select command from cases where wrapped=1 order by threads").all() as {command:string}[];
 for(const row of expected)expect(source).toContain(row.command==='cargo'?'runAdmittedCargo("cargo"':'runAdmittedCargo(policy.wasmPack.command');
 expect(calls).toContain("withArtifactCompilerAdmissionV1");expect(source).toContain("openCargoJobPoolV1");expect(source).toContain("environment,parallelism:capacity!.parallelism");expect(source).not.toContain('postLink?: WasmPostLinkAdmissionV1');
 }finally{db.close();}
});

test("admitted Wasm child receives wrapper broker and original jobserver in both modes",async()=>{
 const {artifactCompilerEnvironmentV1}=await import("../../🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts");
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("    const post=opts.postLink,held=retained,withPostLinkAdmission="),end=source.indexOf("    if (threads) {",start);
 expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const block=ts.transpileModule(source.slice(start,end),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const row of fixture.cases){
  const control={signal:new AbortController().signal},environment={CARGO_MAKEFLAGS:"--jobserver-auth=3,4 -j4",PATH:"/tools"},seen:Record<string,string|undefined>[]=[];
  const options={postLink:{scheduler:"/scheduler",historyRoot:"/history",shimDirectory:"/shim",tools:{"wasm-bindgen":"/bindgen"}}};
  const bindings={retryWasmCargoOnTempfailV1,report:undefined,opts:options,retained:{},environment,capacity:{parallelism:4},policy:{mode:"prototype",leaseDirectory:"/leases",buildDirectory:"/build"},control,componentDir:"/crate",logPrefix:"fixture",sources:{},port:{run:async()=>{}},checkResourceLeaseControl:()=>{},postLinkShimEnvironmentV1:()=>({PATH:"/shim:/tools"}),withArtifactCompilerAdmissionV1:async(input:any,body:any)=>body(artifactCompilerEnvironmentV1(input.environment,input.scheduler,"/broker","artifact"),control),runWasmCargoCommandV1:async(_run:any,_command:any,_args:any,child:any)=>{seen.push(child.environment);}};
  const run=new Function(...Object.keys(bindings),block+";return runAdmittedCargo;")(...Object.values(bindings));
  await run(row.command,[]);expect(seen).toHaveLength(1);expect(seen[0]!.RUSTC_WRAPPER).toBe("/scheduler");expect(seen[0]!.CARGO_MAKEFLAGS).toBe(environment.CARGO_MAKEFLAGS);expect(Object.values(seen[0]!).some(value=>value==="/broker")).toBe(true);
 }
});

test("retained and regular Wasm owners share the issued admission setup",()=>{
 const policy=readFileSync(new URL("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts",import.meta.url),"utf8");
 const prepared=readFileSync(new URL("../../../../../🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts",import.meta.url),"utf8");
 expect(policy).toContain("prepareRepositoryWasmAdmissionV1(options.invocation");expect(prepared).toContain("prepareRepositoryWasmAdmissionV1(invocation,actual,workspace,lane,cut.sourceRoot,policy)");expect(prepared).toContain("buildWasmWebV1({postLink,");
});

test("admission schema rejects unprotected or malformed Wasm launches",async()=>{
 const schema=(await import("../🧬️schema/admission.json")).default,{validateJsonSchemaSubset}=await import("../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
 const accept=new Ajv({strict:true}).compile(schema),valid={scheduler:"/scheduler",historyRoot:"/history",shimDirectory:"/shim",tools:{"wasm-bindgen":"/bindgen"}};
 for(const row of [valid,undefined,{...valid,scheduler:""},{...valid,tools:{}},{...valid,extra:true}])expect(validateJsonSchemaSubset(schema,row).length===0).toBe(Boolean(accept(row)));
 expect(accept(valid)).toBe(true);expect(accept(undefined)).toBe(false);
});

test("shared Wasm admission uses the issued lane and pinned tools",async()=>{
 const {prepareRepositoryWasmAdmissionV1}=await import("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts");
 const lane={root:"/owned",buildDirectory:"/owned/build"},invocation={},control={},seen:unknown[]=[];
 const admission=await prepareRepositoryWasmAdmissionV1(invocation as never,control as never,"/workspace",lane as never,"/cut",{searchPath:"/tools",bindgen:{command:"/bindgen"}} as never,{scheduler:async(...args:unknown[])=>{seen.push(args);return "/scheduler";},which:(name:string)=>name==="wasm-opt"?"/opt":null} as never);
 expect(seen).toEqual([[invocation,control,"/workspace",lane,"/cut"]]);expect(admission as unknown).toEqual({scheduler:"/scheduler",historyRoot:"/owned/components",shimDirectory:"/owned/build/post-link-tools",tools:{"wasm-bindgen":"/bindgen","wasm-opt":"/opt"}});
});
