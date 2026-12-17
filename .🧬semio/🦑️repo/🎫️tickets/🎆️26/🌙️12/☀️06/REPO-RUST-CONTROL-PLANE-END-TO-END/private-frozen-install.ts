import {createHash,generateKeyPairSync,sign,verify} from "node:crypto";
import {copyFile,mkdir,mkdtemp,readFile,realpath,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [mode,...args]=process.argv.slice(2);
if(!mode||mode==="--help"){
 console.log("Usage: repo tools exec --light bun -- <ticket>/private-frozen-install.ts --bundle <frozen-dir> <installer-tests> [--trace] --language=en|de");
 console.log("       repo tools exec --light bun -- <ticket>/private-frozen-install.ts --fixture <frontend> <dispatcher> <installer-tests> --language=en|de");
 process.exit(0);
}
const languageArg=args.pop();
const trace=mode==="--bundle"&&args.at(-1)==="--trace";
if(trace)args.pop();
if(!["--language=en","--language=de"].includes(languageArg??"")||!(mode==="--bundle"&&args.length===2||mode==="--fixture"&&args.length===3)){
 throw Error("Provide the frozen bundle or the two fixture executables, installer test binary, and language");
}
const language=languageArg!.slice(11);
const workspace=await realpath(process.cwd());
const ticket=await realpath(dirname(fileURLToPath(import.meta.url)));
const generated=join(ticket,"🗑️generated");
if(await realpath(generated)!==generated)throw Error("Physical ticket generated directory required");
const scratch=await mkdtemp(join(generated,"iq-"));
const installer=await realpath(args.at(-1)!);
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const fleet="⚡️caching/🚀️bootstrap/🛰️fleet-fetch";
const moduleAt=(...paths:string[])=>pathToFileURL(join(workspace,...paths)).href;
const sha=(text:string|Uint8Array)=>createHash("sha256").update(text).digest("hex");
const suffix=process.platform==="win32"?".exe":"",name="repo"+suffix,dispatcherName="repo-dispatch"+suffix,receiptName="release-source.json";
const env={...process.env,SEMIO_LANGUAGE:language};
delete env.SEMIO_REPO_PROFILE;
delete env.SEMIO_MCP_FRONT;

async function spawn(argv:string[],extra:Record<string,string>={}){
 const child=Bun.spawn(argv,{cwd:workspace,env:{...env,...extra},stdout:"pipe",stderr:"pipe"});
 const [status,output,errors]=await Promise.all([child.exited,new Response(child.stdout).arrayBuffer(),new Response(child.stderr).text()]);
 return {status,output:Buffer.from(output),errors};
}
function requireThat(ok:unknown,message:string):asserts ok {if(!ok)throw Error(message);}

try{
 const [{createNativeBuildCallerCapabilitiesV1},{createScriptProcessEnvelope,createIssuedResourceControlV1,withScriptProcessEnvelope},
  {nativeRepoExecutableEvidenceV1,nativeRepoLayoutV1,verifyNativeReleaseReceiptV1,verifiedNativeRepoV1},
  {withNativeRepoInstallationArtifactV1},{readBuiltArtifactsManifestV1},{greenReceiptOfBuildV1,greenReceiptTextV1,greenVerifiedV1,greenReceiptVerifiedV1,greenTripleV1},
  {signedReleaseBinaryV1}]=await Promise.all([
  import(moduleAt(library,"🏗️build/📥️caller/🟦️.ts")),
  import(moduleAt("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")),
  import(moduleAt(owner,"📥️installation/✅️verification/🟨️.mjs")),
  import(moduleAt(owner,"📥️installation/✅️verification/📦️release/🟦️.ts")),
  import(moduleAt(library,fleet,"🏗️built-artifacts/🟦️.ts")),
  import(moduleAt(library,fleet,"🟢️green-generation/🟦️.ts")),
  import(moduleAt(owner,"🔨️build/📦️release/🔏️signed/🟦️.ts")),
 ]);
 const bundle=mode==="--bundle"?await realpath(args[0]!):join(scratch,"fixture");
 function executable(path:string,artifact:string){
  const found=nativeRepoExecutableEvidenceV1(path,()=>{},process.platform);
  return {name:artifact,sha256:found.digest,bytes:found.bytes};
 }
 async function writeManifest(directory:string,facts:any){
  const text=JSON.stringify(facts)+"\n";
  await writeFile(join(directory,receiptName),text,{flag:"wx"});
  const artifacts=[facts.binary,{name:receiptName,sha256:sha(text),bytes:Buffer.byteLength(text)},...facts.dispatcher?[facts.dispatcher]:[]];
  await writeFile(join(directory,"built-artifacts.json"),JSON.stringify({version:1,kind:"native-repo",name:"repo-release",sourceClosure:facts.source,
   identity:facts.toolchainIdentity,artifacts:artifacts.map(({name,...row})=>({path:name,...row}))})+"\n",{flag:"wx"});
 }
 if(mode==="--fixture"){
  await mkdir(bundle);
  const front=await realpath(args[0]!),thin=await realpath(args[1]!);
  const publish=async(path:string,artifact:string)=>{
   const signed=await signedReleaseBinaryV1(path,{binary:executable(path,artifact)},bundle);
   await copyFile(signed.source,join(bundle,artifact));
   return signed.facts.binary;
  };
  await writeManifest(bundle,{version:1,source:sha("qualification fixture"),lock:sha("lock"),configuration:sha("config"),toolchain:sha("toolchain"),
   toolchainIdentity:sha("compiler"),recipe:sha("recipe"),plan:sha("plan"),observation:sha("observation"),
   binary:await publish(front,name),dispatcher:await publish(thin,dispatcherName)});
 }
 const mono=join(scratch,"mono");
 await mkdir(mono);
 await copyFile(join(bundle,name),join(mono,name));
 const raw=await readFile(join(bundle,receiptName),"utf8"),binary=executable(join(bundle,name),name);
 const {dispatcher,...single}=verifyNativeReleaseReceiptV1(raw,process.platform,binary.sha256,binary.bytes);
 requireThat(dispatcher,"Attested separate dispatcher required");
 await writeManifest(mono,single);

 const generationPolicy=JSON.parse(await readFile(join(workspace,owner,"📥️installation/🧬️schema/🧬️generation.json"),"utf8")).$defs.Protocol.const;
 const key=generateKeyPairSync("ed25519");
 async function preflight(base:string){
  const manifest=await readBuiltArtifactsManifestV1(base);
  requireThat(manifest,"Owned built artifact manifest required");
  const source=join(base,name),file=executable(source,name),text=await readFile(join(base,receiptName),"utf8");
  const release=verifyNativeReleaseReceiptV1(text,process.platform,file.sha256,file.bytes);
  const receipt={name:receiptName,sha256:sha(text),bytes:Buffer.byteLength(text)};
  requireThat(manifest.kind==="native-repo"&&manifest.name==="repo-release"&&manifest.sourceClosure===release.source,
   "Frozen source and artifact manifest do not bind the same release");
  const artifacts=[file,receipt];
  if(release.dispatcher)artifacts.push(executable(join(base,release.dispatcher.name),release.dispatcher.name));
  requireThat(artifacts.every((expected,index)=>{const actual=manifest.artifacts[index];return actual?.path===expected.name&&actual.sha256===expected.sha256&&actual.bytes===expected.bytes;})
   &&artifacts.length===manifest.artifacts.length,"The manifest must name the exact physical artifacts");
  const body=greenReceiptOfBuildV1({manifest,releaseReceipt:release,triple:greenTripleV1(),generation:sha([generationPolicy.releaseDomain,process.platform,file.sha256,receipt.sha256].join("\0")),
   publisher:"private-test-origin",nowMs:Date.now(),contracts:{qualification:sha("private receipt qualification")},smoke:{help:true,toolDispatch:true}});
  requireThat(body,"Closed Green receipt required");
  const signature={origin:"private-test-origin",value:sign(null,Buffer.from(greenReceiptTextV1(body)),key.privateKey).toString("base64")};
  const signed={...body,signature},fake={...signed,release:{...signed.release,sha256:sha("rewritten")}};
  const verified=await greenVerifiedV1(async(origin:string,value:string,sig:string)=>origin===signature.origin&&verify(null,Buffer.from(value),key.publicKey,Buffer.from(sig,"base64")),[signed,fake]);
  requireThat(greenReceiptVerifiedV1(signed,verified)&&!greenReceiptVerifiedV1(fake,verified),"Signed receipt binding changed");
  return {source,generation:signed.generation,expectedRelease:{binaryDigest:signed.binary.sha256,receiptDigest:signed.release.sha256},publicDigest:signed.dispatcher?.sha256??signed.binary.sha256};
 }
 const previous=await preflight(mono),next=await preflight(bundle);
 const home=join(scratch,"h");
 await mkdir(home);
 await writeFile(join(home,".semio-private-install-proof"),"private-serve-repo-release-proof\n",{flag:"wx"});
 const layout=nativeRepoLayoutV1(process.platform,home,home);
 const route=["run","repo-mcp:build:release"],capabilities=createNativeBuildCallerCapabilitiesV1(workspace,route,"semio",{...env,SEMIO_BUILD_MODE:"release"});
 const policy={version:1,owner:"qualification:private-release-install",maximumElapsedMilliseconds:0};
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"qualification:private-release-install",0);
  let unverifiedProbe=false;
  try{
   await withNativeRepoInstallationArtifactV1({
    ...next,expectedRelease:{...next.expectedRelease,receiptDigest:sha("different release receipt")},mode:"release",
    platform:process.platform,leaseDirectory:join(scratch,"l"),control,check:()=>control.signal.throwIfAborted(),
   },async()=>{unverifiedProbe=true;},async()=>{unverifiedProbe=true;});
   throw Error("A substituted release pin was accepted");
  }catch(error){
   requireThat(!unverifiedProbe&&String(error).includes("Verified native release receipt"),"A substituted pin reached probing or publication");
  }
  const install=(candidate:typeof previous,edge:number)=>withNativeRepoInstallationArtifactV1({
   ...candidate,mode:"release",platform:process.platform,leaseDirectory:join(scratch,"l"),control,check:()=>control.signal.throwIfAborted(),
  },async()=>{},async(binarySha:string,receiptSha:string)=>{
   const proof=await spawn([installer,"--exact","dispatch::attestation_tests::private_release_install_driver"],{
    SEMIO_TEST_PRIVATE_INSTALL_ROOT:home,SEMIO_TEST_PRIVATE_INSTALL_FRONTEND:candidate.source,SEMIO_TEST_PRIVATE_INSTALL_BINARY_SHA:binarySha,
    SEMIO_TEST_PRIVATE_INSTALL_RECEIPT_SHA:receiptSha,SEMIO_TEST_PRIVATE_INSTALL_EDGE:String(edge),
   });
   requireThat(proof.status===(edge===0?0:86),"Private installation driver failed: "+proof.status+" "+proof.output.toString()+proof.errors);
  });
  const commands=["--version","--help"];
  const baseline=await Promise.all(commands.map(option=>spawn([next.source,option,"--language="+language])));
  requireThat(baseline.every(row=>row.status===0&&row.output.length>0),"Immutable frontend smoke failed");
  async function stable(publicDigest:string){
   requireThat(verifiedNativeRepoV1({platform:process.platform,home,localAppData:home})===layout.executable,"Private stable entry could not be verified");
   requireThat(executable(layout.executable,name).sha256===publicDigest,"Private dispatcher changed unexpectedly");
   for(const [index,option] of commands.entries()){
    const observed=await spawn([layout.executable,option,"--language="+language]);
    const reference=baseline[index]!;
    requireThat(observed.status===reference.status&&observed.output.equals(reference.output)&&observed.errors===reference.errors,"Private stable output differed for "+option);
   }
  }
  await install(previous,0);
  const pointer=join(layout.root,"current.json"),before=await readFile(pointer,"utf8");
  requireThat(JSON.parse(before).generation===previous.generation,"Baseline activation is not the signed generation");
  await stable(previous.publicDigest);
  for(const edge of [1,2]){
   await install(next,edge);
   requireThat(await readFile(pointer,"utf8")===before,"Interrupted promotion changed active frontend");
   await stable(edge===1?previous.publicDigest:next.publicDigest);
  }
  await install(next,0);
  const final=await readFile(pointer,"utf8");
  requireThat(final!==before&&JSON.parse(final).generation===next.generation,"Recovered promotion did not activate the signed generation");
  await stable(next.publicDigest);
  await install(next,0);
  requireThat(await readFile(pointer,"utf8")===final,"Repeat installation changed the activation");
  await stable(next.publicDigest);
  if(trace){
   const observed=await spawn(["repo","tools","exec","--light","python","--",join(ticket,"dispatcher-qualification.py"),"--installed-trace",layout.executable,next.source,scratch]);
   requireThat(observed.status===0,"Private installed trace failed: "+observed.output.toString()+observed.errors);
   console.log(observed.output.toString().trimEnd());
  }
 });
 console.log(JSON.stringify({kind:"semio-private-frozen-install",fixture:mode==="--fixture",frontend:next.expectedRelease.binaryDigest,dispatcher:next.publicDigest,receipt:next.expectedRelease.receiptDigest,interruptions:[1,2],repeat:true,...trace?{trace:true}:{}}));
}finally{await rm(scratch,{recursive:true,force:true});}
