import {test,expect} from "bun:test";
import Ajv from "ajv";
import {resolve} from "node:path";
import {cargoDependencyFetchArgumentsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import flagViews from "./🧫️fixtures/🎯️flag-views/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import "./📥️consumption/🟦️.ts";
import "./🔒️fetch-order/🟦️.ts";

test("neutral dependency acquisition takes only the closed network grant, never the child offline argument, and fetches the complete platform set planning reads",()=>{
 const validate=new Ajv({strict:false}).compile(schema),manifest=resolve(process.cwd(),fixture.manifest);
 for(const row of fixture.cases){expect(validate(row.network)).toBe(true);expect(cargoDependencyFetchArgumentsV1(manifest,row.network)).toEqual(["fetch","--locked","--manifest-path",manifest,...row.suffix]);}
 for(const network of [undefined,{}, {offline:false,ambient:true}]){expect(validate(network)).toBe(false);expect(()=>cargoDependencyFetchArgumentsV1(manifest,network as any)).toThrow("network grant");}
});

test("flag views are compared per target: the guard agrees with node:util parseArgs on every fixture case",async()=>{
  const {requireCompatibleCargoFlagViewsV1}=await import("../🟦️.ts"),{parseArgs}=await import("node:util"),rows=flagViews.cases;
  const oracle=(selections:readonly{args:string[];flags:string}[])=>selections.some((row,at)=>selections.slice(0,at).some(peer=>parseArgs({args:row.args.slice(1),options:{target:{type:"string"},bins:{type:"boolean"}},allowPositionals:true,strict:false}).values.target===parseArgs({args:peer.args.slice(1),options:{target:{type:"string"},bins:{type:"boolean"}},allowPositionals:true,strict:false}).values.target&&row.flags!==peer.flags));
  for(const row of rows){
    const run=()=>requireCompatibleCargoFlagViewsV1(row.selections.map(item=>item.args),row.selections.map(item=>({environment:{CARGO_ENCODED_RUSTFLAGS:item.flags,CARGO_ENCODED_RUSTDOCFLAGS:""}})));
    if(row.refused)expect(run,row.name).toThrow("Distinct Cargo target flag views");else expect(run,row.name).not.toThrow();
    expect(oracle(row.selections),row.name).toBe(row.refused);
  }
});

test("an adopted declared input is named by its exact request: only an identical request reuses the held configuration view",async()=>{
  const {adoptedCargoSelectionKeyV1}=await import("../🟦️.ts"),{isDeepStrictEqual}=await import("node:util"),consumption={kind:"compiler",producer:"artifact",operation:"build"} as const,args=["build","--locked","--manifest-path","/w/Cargo.toml","--target","wasm32-wasip2"],environment={CARGO_HOME:"/h",CARGO_TARGET_DIR:"/t",GONE:undefined};
  const key=adoptedCargoSelectionKeyV1("/w/./Cargo.toml","/w/x/..",args,consumption,environment);
  expect(key).toBe(adoptedCargoSelectionKeyV1("/w/Cargo.toml","/w",args,consumption,{CARGO_TARGET_DIR:"/t",CARGO_HOME:"/h"}));
  const oracle=(left:Record<string,string|undefined>,right:Record<string,string|undefined>)=>isDeepStrictEqual(Object.entries(left).filter(([,v])=>v!==undefined).sort(),Object.entries(right).filter(([,v])=>v!==undefined).sort());
  for(const other of [{...environment,CARGO_TARGET_DIR:"/u"},{...environment,EXTRA:"1"}])expect(key===adoptedCargoSelectionKeyV1("/w/Cargo.toml","/w",args,consumption,other)).toBe(oracle(environment,other));
  expect(key).not.toBe(adoptedCargoSelectionKeyV1("/w/Cargo.toml","/w",[...args,"--unit-graph"],consumption,environment));
  expect(key).not.toBe(adoptedCargoSelectionKeyV1("/w/Cargo.toml","/w",args,{...consumption,operation:"check"},environment));
  expect(key).not.toBe(adoptedCargoSelectionKeyV1("/w/Other.toml","/w",args,consumption,environment));
});

test("a nested pass group borrows its exact declared views under the registry reader",async()=>{
 const {readFile}=await import("node:fs/promises"),ts=(await import("typescript")).default,{repositoryCargoManifestArgumentsV1}=await import("../🟦️.ts");
 const source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cargo.ts",source,ts.ScriptTarget.Latest,true);
 const declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCargoPassInputsV1")!;
 const code=ts.transpileModule(declaration.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const {join}=await import("node:path"),{parseArgs}=await import("node:util"),{cargoConfigurationArgumentsV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts");
 const vectors=fixture.passSelectors,workspace=process.cwd(),build=join(workspace,vectors.writer),configuration=join(workspace,vectors.workspaceSelector);
 const environment={CARGO_HOME:join(workspace,"home"),CARGO_TARGET_DIR:join(workspace,"target"),CARGO_BUILD_BUILD_DIR:build},control={},storage={};
 const rows=vectors.passes.map((arguments_,index)=>({manifest:String(index),cwd:workspace,arguments:arguments_,environment,control}));
 const selectors=(args:string[])=>parseArgs({args,options:{config:{type:"string",multiple:true}},allowPositionals:true,strict:false}).values.config;
 const expected=[configuration,"build.build-dir="+JSON.stringify(build)];
 let captures=0,rechecks=0;
 const scope={repositoryCargoManifestArgumentsV1,requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireNativeStorageReservationV1:()=>{},passRosterMaximumV1:257,passRosterAuthorityV1:Symbol(),adoptedCargoSelections:new (await import("node:async_hooks")).AsyncLocalStorage(),repositoryCargoConsumptionV1:()=>({kind:"compiler"}),join,cargoConfigurationArgumentsV1,adoptedCargoSelectionKeyV1:(manifest:string,_cwd:string,args:string[])=>{expect(selectors(args)).toEqual(expected);return manifest;},
  withRequestedIssuedResourceControlV1:(scope:unknown,_ms:number,body:(control:unknown)=>unknown)=>body(scope),
  withRepositoryCargoInputsV1:(request:{args:string[];additionalManifests:{args:string[]}[]},body:(view:unknown)=>unknown)=>{captures++;const selections=[request.args,...request.additionalManifests.map(row=>row.args)];for(const args of selections)expect(selectors(args)).toEqual(expected);return body({control,recheck:async()=>{},selections:rows.map(()=>({configuration:{environment,digest:"digest",recheck:async()=>{rechecks++;}}}))});}
 };
 const run=Function(...Object.keys(scope),code+";return withRepositoryCargoPassInputsV1;")(...Object.values(scope));
 const options={workspace,storage,control};
 const result=await run(options,rows,()=>run(options,rows.slice(1),()=>"compiled"));
 expect(result).toBe("compiled");expect(captures).toBe(1);expect(rechecks).toBe(2);
 let started!:()=>void,release!:()=>void;
 const ready=new Promise<void>(resolve=>{started=resolve;}),resume=new Promise<void>(resolve=>{release=resolve;});
 const first=run(options,rows,async()=>{started();await resume;});
 await ready;
 try{await run(options,rows,()=>"sibling");}finally{release();await first;}
 expect(captures).toBe(3);
});

 test("declared pass roster boundaries agree with JSON Schema",async()=>{
 const {readFile}=await import("node:fs/promises"),ts=(await import("typescript")).default,fixture=JSON.parse(await readFile(new URL("./🧫️fixtures/pass-roster.json",import.meta.url),"utf8"));
 const source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cargo.ts",source,ts.ScriptTarget.Latest,true),declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCargoPassInputsV1")!;
 const code=ts.transpileModule(declaration.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const environment={CARGO_HOME:"/home",CARGO_TARGET_DIR:"/target",CARGO_BUILD_BUILD_DIR:"/build"},control={},storage={},seen:string[]=[];
 const scope={requireIssuedResourceControlInvocationV1:()=>{},requireNativeStorageReservationV1:()=>{},requireIssuedResourceControlRefinementV1:(_:unknown,row:unknown)=>{if(row!==control)throw Error("foreign control");seen.push("refinement");},continuationSchema:{const:{maximumInputs:32}},passRosterMaximumV1:257,passRosterAuthorityV1:Symbol(),repositoryCargoConsumptionV1:()=>({kind:"compiler"}),repositoryCargoManifestArgumentsV1:(_:unknown,_m:unknown,args:unknown)=>args,adoptedCargoSelectionKeyV1:(manifest:string)=>manifest,adoptedCargoSelections:new (await import("node:async_hooks")).AsyncLocalStorage(),withRepositoryCargoInputsV1:(options:any,body:any)=>body({control,recheck:async()=>{},selections:[options,...options.additionalManifests].map(()=>({configuration:{environment,digest:"digest",recheck:async()=>{}}}))})};
 const planSchema=JSON.parse(await readFile(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json"),"utf8")),run=Function(...Object.keys(scope),code+";return withRepositoryCargoPassInputsV1;")(...Object.values(scope)),validate=new Ajv({strict:false}).compile({type:"array",minItems:1,maxItems:planSchema.properties.passes.maxItems+1});
 for(const row of fixture.cases){const requests=Array.from({length:row.count},(_,i)=>({manifest:String(i),cwd:"/",arguments:["build"],environment,control}));expect(validate(requests),String(row.count)).toBe(row.accepted);seen.length=0;if(row.accepted){expect(await run({workspace:"/",storage,control},requests,()=>"done")).toBe("done");expect(seen.length).toBe(row.count);}else expect(()=>run({workspace:"/",storage,control},requests,()=>"done")).toThrow("Finite actual declared Cargo pass inputs required");}
 const request={manifest:"/Cargo.toml",cwd:"/",arguments:["build"],environment,control};
 for(const name of ["CARGO_HOME","CARGO_TARGET_DIR","CARGO_BUILD_BUILD_DIR"]){expect(()=>run({workspace:"/",storage,control},[request,{...request,environment:{...environment,[name]:"/other"}}],()=>"done")).toThrow("Exact common declared pass storage required");expect(()=>run({workspace:"/",storage,control},[{...request,environment:{...environment,[name]:undefined}}],()=>"done")).toThrow("Exact common declared pass storage required");}
 expect(()=>run({workspace:"/",storage,control},[request,{...request,control:{}}],()=>"done")).toThrow("foreign control");
 });

test("component plan maximum agrees with independent schema validation",async()=>{
 const {readFile}=await import("node:fs/promises"),{pathToFileURL}=await import("node:url"),root=resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass"),schema=JSON.parse(await readFile(resolve(root,"🧬️schema/🔣️.json"),"utf8")),{admitNativeBuildPlanV1}=await import(pathToFileURL(resolve(root,"📋️contract/🟦️.ts")).href),validate=new Ajv({strict:false}).compile(schema);
 for(const count of [256,257]){const plan={version:1,passes:Array.from({length:count},(_,i)=>({id:String(i),manifest:"/Cargo.toml",packages:[{name:"p"+i,manifest:"/p"+i+"/Cargo.toml"}],target:"wasm32-wasip2",profile:"prototype"}))};expect(validate(plan)).toBe(count===256);if(count===256)expect(admitNativeBuildPlanV1(plan).passes).toHaveLength(count);else expect(()=>admitNativeBuildPlanV1(plan)).toThrow("Invalid native build plan");}
});

test("general dependency selection keeps its independent bound",async()=>{
 const {readFile}=await import("node:fs/promises"),ts=(await import("typescript")).default,source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cargo.ts",source,ts.ScriptTarget.Latest,true),declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="admitRepositoryCargoInputsV1")!,code=ts.transpileModule(declaration.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token=Symbol(),sentinel=Error("fetch reached"),ports={checkResourceLeaseControl:()=>{},requireIssuedResourceControlInvocationV1:()=>{},readCargoProfileConsumptionV1:()=>{},cargoDependencyFetchArgumentsV1:()=>{throw sentinel;},requireNativeStorageReservationV1:()=>{}},scope={ADMIT_PORTS_V1:ports,passRosterAuthorityV1:token,passRosterMaximumV1:257},run=Function(...Object.keys(scope),code+";return admitRepositoryCargoInputsV1;")(...Object.values(scope));
 for(const [count,allowed,issued] of [[64,true,false],[65,false,false],[65,true,true],[257,true,true],[258,false,true]] as const){const options={control:{},storage:{},manifest:"/Cargo.toml",cwd:"/",args:[],additionalManifests:Array.from({length:count-1},()=>({manifest:"/Cargo.toml",cwd:"/",args:[]})),...(issued?{[token]:true}:{})};if(allowed)await expect(run(options,null)).rejects.toBe(sentinel);else await expect(run(options,null)).rejects.toThrow("Original Cargo dependency selection limit exceeded");}
});
