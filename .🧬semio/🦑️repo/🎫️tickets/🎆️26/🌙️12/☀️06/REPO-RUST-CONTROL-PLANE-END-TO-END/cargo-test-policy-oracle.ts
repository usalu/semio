import{mkdtempSync,mkdirSync,writeFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{cargoTestPlanV1,cargoLintPlanV1,cargoTestExecutionArgumentsV1,partitionNextestExecutionFilters,readCargoTestPolicyV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🟦️.ts";
import{TEST_LEVELS,TEST_LEVEL_BUDGET_MS,resolveTestLevel}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🟦️.ts";
import{planTestWorkersV1,readTestWorkerPolicyV1,testWorkerFactsV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/🟦️.ts";
import{hostProfileV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import{buildBudgetMs}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/⏱️budget/🟦️.ts";
import{PACKAGE_TEST_BUDGET_MS,packageTestBudgetMs}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/⏱️budget/🟦️.ts";
import{cargoNextestAvailableV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🔣️policy/🟦️.ts";
import{cargoNextestConfiguration,cargoWorkspaceForManifest}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import{coverageSlug}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts";
import{createHash}from"node:crypto";

const attempt=<T>(body:()=>T):{ok:T}|{refused:true}=>{try{return{ok:body()};}catch{return{refused:true};}};
const integer=(value:number):{ok:number}|{refused:true}=>Number.isSafeInteger(value)&&value>=0?{ok:value}:{refused:true};
const outcome=(body:()=>number)=>{try{return integer(body());}catch{return{refused:true as const};}};

const levelCases:unknown[]=[];
for(const segments of [[],["quick"],["quick","--lib"],["--lib"],["exhaustive","a"],["long"],["fundamental","x","y"],["bogus","x"],["exhaustive"]])
 for(const minimum of [undefined,"fundamental","quick","long","exhaustive"] as const)
  for(const env of [{},{SEMIO_TEST_LEVEL:"long"},{SEMIO_TEST_LEVEL:"nonsense"},{SEMIO_TEST_LEVEL:"exhaustive",SEMIO_COVERAGE:"0"},{SEMIO_COVERAGE:"1"},{SEMIO_TEST_LEVEL:"quick",SEMIO_COVERAGE:"1"}]){
   delete process.env.SEMIO_TEST_LEVEL;delete process.env.SEMIO_COVERAGE;Object.assign(process.env,env);
   const result=resolveTestLevel([...segments],minimum);
   levelCases.push({segments,minimum:minimum??null,environment:env,expect:{level:result.level,rest:result.rest,environment:{SEMIO_TEST_LEVEL:process.env.SEMIO_TEST_LEVEL??null,SEMIO_COVERAGE:process.env.SEMIO_COVERAGE??null}}});
  }
delete process.env.SEMIO_TEST_LEVEL;delete process.env.SEMIO_COVERAGE;

const floorNames=Object.keys(PACKAGE_TEST_BUDGET_MS);
const budgetCases:unknown[]=[];
for(const packages of [[],["semio-framework-x"],[floorNames[0]!],[floorNames[0]!,floorNames[3]!],floorNames.slice(0,5),["semio-hub-fem","other"],["semio-hub-writer","semio-hub-vcs"]])
 for(const level of TEST_LEVELS)
  for(const override of [undefined,"","1500","0","abc","1.5","-3","9007199254740991","9007199254740992"]){
   const environment=override===undefined?{}:{SEMIO_TEST_BUDGET_MS:override};
   budgetCases.push({packages,level,environment,expect:outcome(()=>packageTestBudgetMs(packages,level,environment))});
  }
const buildCases=[undefined,"","0","42","abc","-1","1.5","21600000","9007199254740991","9007199254740992"].map(value=>{const environment=value===undefined?{}:{SEMIO_BUILD_BUDGET_MS:value};return{environment,expect:outcome(()=>buildBudgetMs(environment))};});

const workerPolicy=readTestWorkerPolicyV1(),workerCases:unknown[]=[];
for(const cores of [1,2,3,4,8,10,12,16,32,64])
 for(const memoryMegabytes of [256,448,512,1024,2048,4096,8192,16384,65536])
  for(const override of [undefined,"1","2","7","32","33","0","abc","100","1000"]){
   const facts={source:"host" as const,cores,hostCores:cores,memoryMegabytes},environment=override===undefined?{}:{SEMIO_CARGO_TEST_THREADS:override};
   const row=attempt(()=>{const plan=planTestWorkersV1(workerPolicy,"cargo-test",facts,{override},environment);return{workers:plan.workers,wanted:plan.wanted,bound:plan.bound,workerMegabytes:plan.workerMegabytes,declaredMegabytes:plan.declaredMegabytes};});
   workerCases.push({cores,memoryMegabytes,override:override??null,expect:row});
  }

const factCases:unknown[]=[];
for(const [cores,totalMegabytes] of [[8,16384],[1,1024],[64,262144],[10,7]])
 for(const environment of [{},{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"2048"},{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"99"},{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"123456789"},{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"1234567890"},{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"0512"},{SEMIO_HOST_CAPACITY_CORES:"2"},{SEMIO_HOST_CAPACITY_CORES:"0"},{SEMIO_HOST_CAPACITY_CORES:"abc"},{SEMIO_HOST_CAPACITY_CORES:"99",SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"4096"},{SEMIO_HOST_CAPACITY_CORES:"3",SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"8192"}]){
  const facts=testWorkerFactsV1(environment,workerPolicy,hostProfileV1(environment,{cores,totalMegabytes,declared:false}));
  factCases.push({cores,totalMegabytes,environment,expect:{cores:facts.cores,hostCores:facts.hostCores,memoryMegabytes:facts.memoryMegabytes}});
 }

const partitionInputs:string[][]=[[],["--lib"],["--lib","-E","test(a) | test(b)","--","--nocapture"],["-Etest(a)"],["--no-fail-fast","--success-output","immediate"],["--status-level","pass","--final-status-level","fail"],["--status-level","a","--status-level","b"],["--status-level=a","--status-level","b"],["-E"],["-E","--lib"],["--partition","count:1/2"],["--partition="],["--features","a,b","-F","c","-Fd"],["--features"],["--features="],["--timings"],["--timings=html"],["--timings=" ],["-p","x","--package=y","-pz"],["--test","t","filter","--","--exact","name"],["filter1","filter2"],["--run-ignored","all"],["--run-ignored"],["--nocapture","--no-capture","--ignore-default-filter"],["--test-threads","4"],["--test-threads=4"],["--","--test-threads=2","--nocapture"],["--target","x86_64-unknown-linux-gnu","--target-dir","/x"],["--jobs","2","-j3"],["--config","a=b"],["--manifest-path"],["-P","ci","-Pdefault"],["--message-format","json"],["--color","never"],["-Z","unstable"],["--success-output=immediate","--failure-output","never"],["--archive-file","a.tar"],["--bin","b","--bench","c","--example","e"],["--offline","--frozen","--locked"],["--workspace","--exclude","x"],["--exclude"]];
const partitionCases=partitionInputs.map(args=>({args,expect:attempt(()=>partitionNextestExecutionFilters(args))}));

const budgets={fundamental:15000,quick:300000,long:900000,exhaustive:1800000};
const base=(over:Record<string,unknown>)=>({version:1,mode:"prototype",manifestPath:"/r/crates/a/Cargo.toml",targetDirectory:"/r/t",buildDirectory:"/r/b",leaseDirectory:"/r/l",nextest:true,configPath:"/r/.config/nextest.toml",level:"quick",assertionBudgets:budgets,buildBudgetMs:0,assertionThreads:4,artifactDirectory:"/r/c",retainArtifacts:false,coverageEnabled:false,coveragePath:null,rustMinStack:"134217728",...over});
const configs:Record<string,unknown>[]=[];
for(const nextest of [true,false])for(const coverage of [false,true])for(const mode of ["prototype","release"])configs.push({nextest,mode,coverageEnabled:coverage,coveragePath:coverage?"/r/c/a.lcov":null});
const extrasA:string[][]=[[],["--lib"],["--lib","-E","test(a) | test(b)","--","--nocapture","skipme"],["--no-fail-fast","--success-output","immediate","--features","x,y"]];
const specials:string[][]=[["--test-threads","3"],["--","--test-threads=2"],["--","--test-threads","2"],["--status-level","pass"],["--final-status-level=all","--status-level","slow"],["--offline"],["--locked","--"],["-pfoo","filter"],["--test","t","filter"],["--release"],["-r"],["--profile","x"],["--profile=x"],["--cargo-profile","x"],["--cargo-profile=x"],["-Pci"],["--target-dir","/x"],["--target-dir=/x"],["-E"],["--status-level","a","--status-level","b"],["--manifest-path"],["--features="],["--","--release"],["--lib","--","--target-dir","/x"],["--timings"],["--partition","hash:1/2"],["-j","3","--jobs=4"],["a","b","--","c","--","d"]];
const planCases:unknown[]=[],cases=(policy:Record<string,unknown>,extra:string[],packages:string[],meta:number)=>{
 const request={manifestPath:policy.manifestPath as string,packages,cwd:"/r/crates/a",extraArgs:extra},metadataPath="/r/c/semio-nextest-x/binaries-metadata.json";
 const cargoMetadataPath=meta===0?undefined:"/r/c/semio-nextest-x/cargo-metadata.json",metadataManifest=meta===0?undefined:meta===1?"/r/crates/a/Cargo.toml":"/r/Cargo.toml";
 const test=attempt(()=>{const steps=cargoTestPlanV1(request,policy as never,metadataPath,cargoMetadataPath,metadataManifest);return{steps,executionArgs:steps.map(step=>cargoTestExecutionArgumentsV1(step))};});
 const lint=meta!==0?null:attempt(()=>{const step=cargoLintPlanV1(request,policy as never);return{steps:[step],executionArgs:[cargoTestExecutionArgumentsV1(step)]};});
 planCases.push({policy,request,metadataPath,cargoMetadataPath:cargoMetadataPath??null,metadataManifest:metadataManifest??null,test,lint});
};
for(const config of configs)for(const level of TEST_LEVELS)for(const extra of extrasA)for(const packages of [["a"],["a","b"]])cases(base({...config,level}),extra,packages,0);
for(const config of [configs[0]!,configs[4]!])for(const level of ["fundamental","exhaustive"])for(const extra of extrasA)for(const meta of [1,2])cases(base({...config,level}),extra,["a"],meta);
for(const config of [configs[0]!,configs[2]!,configs[4]!,configs[6]!])for(const extra of specials)for(const packages of [[],["a"]])cases(base({...config}),extra,packages,0);
for(const bad of [{coverageEnabled:true,coveragePath:null},{configPath:"rel/nextest.toml"},{coveragePath:"rel.lcov",coverageEnabled:true},{manifestPath:"/other/Cargo.toml"},{version:2},{assertionThreads:0},{level:"bogus"},{mode:"debug"},{rustMinStack:"0"},{targetDirectory:"rel"}])cases(base(bad),["--lib"],["a"],0);
cases(base({}),["--lib"],["-bad"],0);cases(base({}),["--lib"],[""],0);

const readCases:unknown[]=[],policyJson=base({level:"quick",coverageEnabled:false,coveragePath:null});
for(const level of [undefined,"fundamental","long","exhaustive","nonsense"])for(const coverage of [undefined,"0","1","true"])for(const withPolicy of [true,false]){
 const environment:Record<string,string>={};if(withPolicy)environment.SEMIO_CARGO_TEST_POLICY=JSON.stringify(policyJson);if(level)environment.SEMIO_TEST_LEVEL=level;if(coverage!==undefined)environment.SEMIO_COVERAGE=coverage;
 readCases.push({policy:withPolicy?policyJson:null,environment:{...(level?{SEMIO_TEST_LEVEL:level}:{}),...(coverage!==undefined?{SEMIO_COVERAGE:coverage}:{})},expect:attempt(()=>{const read=readCargoTestPolicyV1(environment);return{level:read.level,coverageEnabled:read.coverageEnabled};})});
}

const availableCases:unknown[]=[];
for(const [platform,environment,present] of [["linux",{PATH:"/a:/b"},["/b/cargo-nextest"]],["linux",{PATH:"/a:/b"},[]],["linux",{PATH:""},["/cargo-nextest"]],["linux",{},["/x/cargo-nextest"]],["darwin",{PATH:"/a::/c"},["/c/cargo-nextest"]],["win32",{Path:"C:\\a;C:\\b"},["C:\\b\\cargo-nextest.exe"]],["win32",{PATH:"C:\\a;C:\\b"},["C:\\a\\cargo-nextest"]],["win32",{PATH:"C:\\a;;C:\\b"},[]],["win32",{PaTh:"C:\\a"},["C:\\a\\cargo-nextest.exe"]]] as const)
 availableCases.push({platform,environment,present,expect:cargoNextestAvailableV1(environment as never,platform,path=>present.includes(path as never))});

const coverageCases=[["semio-framework-x","crates/a/Cargo.toml"],["semio hub/y","✏️s/b/Cargo.toml"],["a.b+c","🧰️framework/x/Cargo.toml"],["",""]].map(([name,relativePath])=>({name,relativePath,expect:`${coverageSlug(name!)}-${createHash("sha256").update(relativePath!).digest("hex").slice(0,16)}.lcov`}));

const scratch=mkdtempSync(join(tmpdir(),"semio-test-policy-oracle-")),configCases:unknown[]=[];
try{
 const put=(path:string,text:string)=>{mkdirSync(join(scratch,path,".."),{recursive:true});writeFileSync(join(scratch,path),text);};
 put(".config/nextest.toml","");put("w1/Cargo.toml","[workspace]\nmembers=[\"p\"]\n");put("w1/.config/nextest.toml","");put("w1/p/Cargo.toml","[package]\nname=\"p\"\n");put("w2/Cargo.toml","[workspace.package]\nversion=\"1\"\n");put("w2/p/Cargo.toml","[package]\nname=\"p\"\nworkspace=\"..\"\n");put("w2/deep/q/Cargo.toml","[package]\nname=\"q\"\nworkspace=\"../..\"\n");
 put("solo/Cargo.toml","[package]\nname=\"s\"\n");
 for(const manifest of ["w1/p/Cargo.toml","w2/p/Cargo.toml","w2/deep/q/Cargo.toml","w1/Cargo.toml","solo/Cargo.toml","w2/Cargo.toml"])
  configCases.push({manifest,expect:attempt(()=>{const directory=cargoWorkspaceForManifest(scratch,manifest).directory;return{directory,configuration:cargoNextestConfiguration(scratch,directory).slice(scratch.length+1)};})});
 const files:Record<string,string>={};for(const path of [".config/nextest.toml","w1/Cargo.toml","w1/.config/nextest.toml","w1/p/Cargo.toml","w2/Cargo.toml","w2/p/Cargo.toml","w2/deep/q/Cargo.toml","solo/Cargo.toml"]){files[path]=require("node:fs").readFileSync(join(scratch,path),"utf8");}
 var configFiles=files;
}finally{rmSync(scratch,{recursive:true,force:true});}

const policies:string[]=[],plans=planCases.map((row:any)=>{const key=JSON.stringify(row.policy);let at=policies.indexOf(key);if(at<0)at=policies.push(key)-1;const{policy,...rest}=row;return{policy:at,...rest};});
const out={version:1,policies:policies.map(text=>JSON.parse(text)),constants:{levels:[...TEST_LEVELS],budgetsMs:TEST_LEVEL_BUDGET_MS,packageFloors:PACKAGE_TEST_BUDGET_MS,workers:{hostShareBasisPoints:workerPolicy.hostShareBasisPoints,runner:workerPolicy.runners.find(row=>row.id==="cargo-test")}},levels:levelCases,budgets:budgetCases,buildBudgets:buildCases,workers:workerCases,facts:factCases,partitions:partitionCases,plans,reads:readCases,available:availableCases,coveragePaths:coverageCases,configurations:{files:configFiles!,cases:configCases}};
await Bun.write(process.argv[2],JSON.stringify(out)+"\n");
