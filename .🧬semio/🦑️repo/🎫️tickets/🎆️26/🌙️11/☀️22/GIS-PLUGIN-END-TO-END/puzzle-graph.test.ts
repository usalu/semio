import {test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";

test("observe Puzzle source closures",async()=>{
 const root=process.cwd(),base=join(root,"🧰️framework/🔨️modules/🏃️process"),routing=await import(join(base,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
 await routing.receiveScriptProcessInvocation(process.env,async original=>{
  const control=routing.createIssuedResourceControlV1(original,"puzzle:source-observation",0),wasm=await import(join(base,"📦️artifacts/🕸️wasm-build/🟦️.ts")),capture=await import(join(base,"📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts")),source=await import(join(base,"📦️artifacts/🏗️native-build/📥️source/🟦️.ts")),admission=await import(join(base,"📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts")),owned=await import(join(base,"🎛️owned-execution/🟦️.ts"));
  const cwd=join(root,"🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"),manifest=join(cwd,"Cargo.toml"),env={...process.env,RUST_MIN_STACK:"8388608",SEMIO_BUILD_MODE:"prototype"},selection=wasm.wasmCompilerSelectionArgumentsV1({mode:"prototype",manifest,configuration:join(root,".cargo/config.toml"),selectors:[],threads:false,features:[],noDefaultFeatures:false});
  const {graph}=await capture.captureCargoCompilationPlanV1({workspaceRoot:root,cwd,program:"cargo",prefix:[],args:selection.cargo,environment:env,maximumOutputBytes:134217728},control,capture.actualCargoCompilerPlanningPortV1());
  const units=graph.units.filter((u:any)=>u.provenance.kind==="workspace"),cfgs=new Map<string,readonly string[]>(),rows=[];
  for(const [index,u] of units.entries()){
   if(index<733||!u.packageName.includes("puzzle"))continue;
   const args=["--print","cfg",...u.compilerArguments,...u.compilerFlags,...(u.platform?["--target",u.platform]:[]),...(u.kind==="proc-macro"?["--crate-type=proc-macro"]:[]),...(u.kind==="test"?["--test"]:[])],key=JSON.stringify(args);
   try{let cfg=cfgs.get(key);if(!cfg){cfg=(await owned.captureOwnedCommandV1("rustc",args,cwd,{control,env})).trim().split("\n");cfgs.set(key,cfg);}const inputs=await source.readRustSourceClosureV1([u.entry],root,admission.mergeCargoCfgFeaturesV1(cfg,u.features),async(path:string)=>{try{return await readFile(path);}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dirname(u.manifest),generated:()=>undefined});rows.push({index:index+1,unit:u.packageName,features:u.features,files:inputs.length,bytes:inputs.reduce((n:number,x:any)=>n+x.bytes,0),lines:inputs.reduce((n:number,x:any)=>n+x.activeLines,0)});}catch(e){rows.push({index:index+1,unit:u.packageName,error:String(e)});}
  }
  await writeFile(join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/puzzle-source-observation.json"),JSON.stringify({units:units.length,rows},null,2));
 },);
},180000);
