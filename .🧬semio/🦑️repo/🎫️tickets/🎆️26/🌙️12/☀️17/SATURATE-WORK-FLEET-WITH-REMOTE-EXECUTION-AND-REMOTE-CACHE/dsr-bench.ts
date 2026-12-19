import{test,expect}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{withBuildTestInvocationV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import*as issued from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import*as leases from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import*as after from"../../🟦️.ts";
import*as before from"../../🟦️.before.ts";

declareLibraryBuildTestEnvelopeV1({suite:"bootstrap-dependencies",maximumElapsedMilliseconds:3000000});
const link=(target:string,path:string)=>symlinkSync(target,path,process.platform==="win32"?"junction":"dir");
const put=(path:string,value:unknown)=>{mkdirSync(path,{recursive:true});writeFileSync(join(path,"package.json"),JSON.stringify(value));};
const spin=(milliseconds:number)=>{for(const until=performance.now()+milliseconds;performance.now()<until;);};
const members=Number(process.env.BENCH_MEMBERS??"8"),deps=Number(process.env.BENCH_DEPS??"100"),turnMilliseconds=Number(process.env.BENCH_TURN_MS??"10");
const sequence=[[".","b"],...Array.from({length:8},()=>[["."],["b"]]).flat(),[".","b"],[".","b"]]as string[][];
const scope=(workspace:string,folder:string,stage:string,prefix:string,version:string)=>{
 put(join(workspace,folder),{name:"scope-"+prefix,version:"1.0.0"});put(stage,{name:"scope-"+prefix,version:"1.0.0"});
 for(let dep=0;dep<deps;dep++)put(join(stage,"node_modules","dep"+dep),{name:"dep"+dep,version});
 const names:string[]=[];
 for(let index=0;index<members;index++){
  const path=(folder?folder+"/":"")+prefix+index,slot=join(stage,"w",String(index)),dependencies=Object.fromEntries(Array.from({length:deps},(_,edge)=>["dep"+edge,"^1.0.0"]));
  names.push(path);put(join(workspace,path),{name:prefix+index,version:"1.0.0",dependencies});put(slot,{name:prefix+index,version:"1.0.0",dependencies});mkdirSync(join(slot,"node_modules"));
  for(let edge=0;edge<deps;edge++)link(join(stage,"node_modules","dep"+edge),join(slot,"node_modules","dep"+edge));
  link(join(slot,"node_modules"),join(workspace,path,"node_modules"));
 }
 link(join(stage,"node_modules"),join(workspace,folder,"node_modules"));
 return names;
};
type Api=typeof after;
const run=async(api:Api,fixture:{workspace:string;cache:string;packagesA:string[];packagesB:string[]},label:string)=>withBuildTestInvocationV1(async original=>{
 const control=issued.createIssuedResourceControlV1(original,"dependencies:bench:"+label,0),context=Object.freeze({root:fixture.cache,invocation:original,control,check:()=>leases.checkResourceLeaseControl(control),recheck:async()=>{leases.checkResourceLeaseControl(control);}});
 let turns=0;const identities:string[]=[],walls:number[]=[],started=performance.now();
 await issued.withIssuedResourceActivityV1(control,activity=>{if(activity.resource.startsWith("javascript-source-provider")){turns++;spin(turnMilliseconds);}},async()=>{
  for(const requested of sequence){
   const input={version:1,requested,owners:{version:1,scopes:[{manifest:"package.json",packages:fixture.packagesA},{manifest:"b/package.json",packages:fixture.packagesB}]},generations:[{scope:".",generation:"a".repeat(64)},{scope:"b",generation:"b".repeat(64)}]},at=performance.now(),result=await api.readJavascriptDependencySourceOwnerExecutionV1(fixture.workspace,context as never,control,input);
   walls.push(Math.round(performance.now()-at));identities.push(JSON.stringify([result.sha256,result.scopes,result.relations]));
  }
 });
 return{wall:Math.round(performance.now()-started),turns,walls,identities};
});

test("bench: nineteen provider reads of one preparation before and after",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"bn-")),workspace=join(root,"s"),cache=join(root,"n");
 try{
  put(workspace,{name:"root",version:"1.0.0"});
  const packagesA=scope(workspace,"",join(cache,"j","a".repeat(20)),"p","1.2.3"),packagesB=scope(workspace,"b",join(cache,"j","b".repeat(20)),"q","1.2.4"),fixture={workspace,cache,packagesA,packagesB};
  await new Promise(accept=>setTimeout(accept,5200));
  const old=process.env.BENCH_AFTER_ONLY?undefined:await run(before as unknown as Api,fixture,"before"),current=await run(after,fixture,"after");
  if(old)expect(current.identities).toEqual(old.identities);
  console.log("[BENCH] "+JSON.stringify({purpose:"provider-reads-per-preparation",reads:sequence.length,members:members*2,edgesPerScope:members*deps,turnMilliseconds,before:old?{wallMs:old.wall,turns:old.turns,readMs:old.walls}:null,after:{wallMs:current.wall,turns:current.turns,walks:after.javascriptDependencySourceOwnerWalksV1(),readMs:current.walls}}));
 }finally{rmSync(root,{recursive:true,force:true});}
},3000000);
