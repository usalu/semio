import {strict as assert} from "node:assert";
import {mkdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(process.cwd()),generated=resolve(process.argv[2]!),framework=join(root,"🧰️framework/🔨️modules/🏃️process"),product=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const routing=await import(join(framework,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const {captureOwnedCommandResultV1}=await import(join(framework,"🎛️owned-execution/🟦️.ts"));
const {createBuildBootstrapCapabilitiesV1}=await import(join(product,"🏗️build/📥️caller/📤️child/🟦️.ts"));
const {readDefaultBuildCliPolicyV1}=await import(join(product,"🏗️build/📜️script.ts"));
const fixture=join(product,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent");
const cases=JSON.parse(readFileSync(join(fixture,"🔣️.json"),"utf8")).artifactInputGroupWorkerCases as {mode:string;failed:boolean;wrote:boolean}[];
const selected=process.argv.slice(3);
const environment={...process.env,SEMIO_TEST_ARTIFACT_DIR:generated};
mkdirSync(generated,{recursive:true});
const capabilities=await createBuildBootstrapCapabilitiesV1(root,["tools","setup","all"],environment),policy=readDefaultBuildCliPolicyV1();
let accepted=0;
await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope(policy,capabilities,Date.now()),(original:any)=>routing.withIssuedResourceControlV1(original,"verify:artifact-custody",0,async(control:any)=>{
 for(const row of cases.filter(row=>!selected.length||selected.includes(row.mode))){
  const result=await captureOwnedCommandResultV1(process.execPath,["test",join(fixture,"🟦️.ts"),"--test-name-pattern","^protected artifact input group worker$"],root,{control,env:routing.scriptInvocationEnvironment(original,{...environment,SEMIO_PROTECTED_ARTIFACT_CASE:row.mode}),input:{version:1,text:""},output:{maximumBytes:2097152,maximumLines:8192}});
  const line=result.stdout.split("\n").find((line:string)=>line.startsWith("[DATA] ArtifactInputGroupWorker "));
  if(!line){process.stderr.write(result.stdout+result.stderr);throw Error(row.mode+" did not produce its verified terminal");}
  const observed=JSON.parse(line.slice("[DATA] ArtifactInputGroupWorker ".length));
  const status=result.status===75&&result.stderr.includes("SEMIO_CONCURRENT_EDIT")?1:result.status;
  if(status!==(row.failed?1:0))process.stderr.write(result.stdout+result.stderr);
  assert.equal(status,row.failed?1:0,row.mode);assert.equal(result.signal,null,row.mode);
  assert.equal(observed.mode,row.mode);assert.equal(observed.failed,row.failed);assert.equal(observed.wrote,row.wrote);assert.equal(observed.nativeEffects,0);assert.equal(observed.wholeAllocationRetired,false);
  for(const timing of result.stdout.split("\n").filter((line:string)=>line.startsWith("[DATA] ArtifactInputGroupTiming ")))console.log(timing);
  console.log(line);accepted++;
 }
}));
console.log(JSON.stringify({cases:accepted}));
