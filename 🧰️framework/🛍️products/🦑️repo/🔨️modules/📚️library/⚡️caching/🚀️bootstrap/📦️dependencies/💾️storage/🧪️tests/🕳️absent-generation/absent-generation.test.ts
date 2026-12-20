import{test,expect}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{withBuildTestInvocationV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import*as issued from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import*as leases from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{javascriptDependencyDeclaredProviderFaultV1,javascriptDependencyDeclaredProvidersMissingV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";

declareLibraryBuildTestEnvelopeV1(corpus.birth);

const link=(target:string,path:string)=>symlinkSync(target,path,process.platform==="win32"?"junction":"dir");
const put=(path:string,value:unknown)=>{mkdirSync(path,{recursive:true});writeFileSync(join(path,"package.json"),JSON.stringify(value));};
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));

const build=()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Original artifact root required");
 const root=mkdtempSync(join(base,"ag-")),workspace=join(root,"s"),cache=join(root,"n"),stages={a:join(cache,"j","a".repeat(20)),b:join(cache,"j","b".repeat(20))};
 for(const[folder,name,range]of[[workspace,"scope-a",null],[join(workspace,"b"),"scope-b",null],[join(workspace,"p"),"member-a","^1.0.0"],[join(workspace,"b/q"),"member-b","^2.0.0"]]as const)put(folder,{name,version:"1.0.0",...(range?{dependencies:{dep:range}}:{})});
 put(join(stages.a,"node_modules/dep"),{name:"dep",version:"1.2.3"});put(join(stages.b,"node_modules/dep"),{name:"dep",version:"2.4.0"});
 put(join(stages.a,"w/0"),{name:"member-a",version:"1.0.0",dependencies:{dep:"^1.0.0"}});put(join(stages.b,"w/0"),{name:"member-b",version:"1.0.0",dependencies:{dep:"^2.0.0"}});
 for(const stage of Object.values(stages))mkdirSync(join(stage,"w/0/node_modules"));
 for(const stage of Object.values(stages))link(join(stage,"node_modules/dep"),join(stage,"w/0/node_modules/dep"));
 for(const[folder,target]of[[workspace,join(stages.a,"node_modules")],[join(workspace,"p"),join(stages.a,"w/0/node_modules")],[join(workspace,"b"),join(stages.b,"node_modules")],[join(workspace,"b/q"),join(stages.b,"w/0/node_modules")]]as const)link(target,join(folder,"node_modules"));
 return{root,workspace,cache,stages};
};
const damage=(fixture:ReturnType<typeof build>,row:string)=>{
 const[action,scope]=row.split(":")as[string,"a"|"b"],stage=fixture.stages[scope];
 if(action==="remove-generation")rmSync(stage,{recursive:true,force:true});else if(action==="remove-provider")rmSync(join(stage,"node_modules/dep"),{recursive:true,force:true});else throw Error("Known damage required");
};
const oracle=(fixture:ReturnType<typeof build>,requested:readonly string[])=>{
 const scopes=requested.map(scope=>scope==="."?"a":"b");
 for(const scope of scopes as ("a"|"b")[])if(!existsSync(join(fixture.stages[scope],"node_modules/dep/package.json")))return"j/"+(scope==="a"?"a":"b").repeat(20);
 return null;
};
const input=(requested:readonly string[])=>({version:1,requested,owners:{version:1,scopes:[{manifest:"package.json",packages:["p"]},{manifest:"b/package.json",packages:["b/q"]}]},generations:[{scope:".",generation:"a".repeat(64)},{scope:"b",generation:"b".repeat(64)}]});

test("the declared provider walk names the generation it refuses, a missing generation included, and nothing else",async()=>{
 for(const row of corpus.cases){
  const fixture=build();
  try{
   await sleep(corpus.settleMilliseconds);
   for(const item of row.damage)damage(fixture,item);
   await withBuildTestInvocationV1(async original=>{
    const control=issued.createIssuedResourceControlV1(original,"dependencies:absent-generation",0),context=Object.freeze({root:fixture.cache,invocation:original,control,check:()=>leases.checkResourceLeaseControl(control),recheck:async()=>{leases.checkResourceLeaseControl(control);}});
    const from=await javascriptDependencyDeclaredProviderFaultV1(fixture.workspace,context as never,control,input(row.requested));
    expect(from,row.name).toBe(row.from);
    expect(await javascriptDependencyDeclaredProvidersMissingV1(fixture.workspace,context as never,control,input(row.requested)),row.name).toBe(row.from!==null);
    expect(oracle(fixture,row.requested),row.name).toBe(row.from);
   });
  }finally{rmSync(fixture.root,{recursive:true,force:true});}
 }
},240000);
