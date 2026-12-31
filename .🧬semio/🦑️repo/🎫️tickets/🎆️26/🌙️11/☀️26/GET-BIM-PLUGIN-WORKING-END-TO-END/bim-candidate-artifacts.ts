import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { spawn } from "node:child_process";
import { lstat,readFile } from "node:fs/promises";
import { dirname,isAbsolute,join,resolve,relative,sep } from "node:path";

import { bimPagesDestinationV1 } from "./bim-pages-destination.ts";

const digest=/^[a-f0-9]{64}$/u;
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
type Receipt=Readonly<{path:string;pin:string}>;
type Build=Readonly<{candidateReceipt:string;candidateDigest:string;compiler:Readonly<{componentSha256:string}>}>;
type Package=Readonly<{
  candidateReceipt:string;buildReceipt:string;baselinePin:string;sourceCut:string;componentSha256:string;
  candidateSha256:string;compact:string;rawReceiptPath:string;rawReceiptSha256:string;
}>;
type Request=Readonly<{root:string;sourcePath:string;sourcePin:string;baselinePin:string;previous:readonly string[];signal:AbortSignal}>;
type Phase="build"|"package";
type Ports<T extends Build>=Readonly<{
  read(path:string):Promise<Uint8Array|undefined>;
  execute(stage:Phase,args:string[]):Promise<void>;
  verifyBuild(receipt:Receipt):Promise<T>;
  verifyPackage(receipt:Package,build:T):Promise<void>;
  output():string;
}>;

/** 🏗️ Identifies the guarded build for one exact source. */
export function bimBuildReceiptPathV1(root:string,sourcePin:string){
  assert.ok(isAbsolute(root)&&digest.test(sourcePin),"Exact generated root and BIM source SHA-256 required");
  return join(root,"bim-build-"+sourcePin.slice(0,24)+".json");
}

/** 🧾 Identifies a package by the exact source and its reviewed Pages baseline. */
export function bimArtifactReceiptPathsV1(root:string,sourcePin:string,baselinePin:string){
  assert.ok(digest.test(baselinePin),"Exact Pages baseline SHA-256 required");
  const key=sha(Buffer.from(JSON.stringify([sourcePin,baselinePin]))).slice(0,24);
  return {build:bimBuildReceiptPathV1(root,sourcePin),package:join(root,"bim-package-"+key+".json")};
}

/** 📦 Resumes the release build and raw pack only from independently readable native receipts. */
export async function runBimCandidateArtifactsV1<T extends Build>(request:Request,ports:Ports<T>){
  const {root,sourcePath,sourcePin,baselinePin,previous,signal}=request,paths=bimArtifactReceiptPathsV1(root,sourcePin,baselinePin);
  assert.ok(isAbsolute(sourcePath)&&dirname(sourcePath)===root&&sourcePath!==paths.build&&sourcePath!==paths.package,"Expected the final owned source receipt");
  signal.throwIfAborted();
  const supplied=await ports.read(sourcePath);
  assert.ok(supplied&&sha(supplied)===sourcePin,"BIM source receipt differs from its pin");
  const source=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(supplied));
  assert.ok(source.schema==="semio.bim.candidate-source/v1"&&digest.test(source.digest),"Invalid BIM candidate source");
  let [built,packaged]=await Promise.all([ports.read(paths.build),ports.read(paths.package)]);
  assert.ok(!packaged||built,"The package receipt has no native build receipt");
  if(!built){
    signal.throwIfAborted();
    await ports.execute("build",[sourcePath,sourcePin]);
    built=await ports.read(paths.build);
  }
  signal.throwIfAborted();
  assert.ok(built,"The native build did not publish its receipt");
  const buildReceipt={path:paths.build,pin:sha(built)};
  const build=await ports.verifyBuild(buildReceipt);
  assert.ok(build.candidateReceipt===sourcePin&&build.candidateDigest===source.digest&&digest.test(build.compiler.componentSha256),
    "Native BIM build belongs to a different source");
  const validateSite=(compact:string)=>assert.ok(isAbsolute(compact)&&resolve(compact)===compact&&dirname(compact)===root&&
    compact!==sourcePath&&compact!==paths.build&&compact!==paths.package,"Expected an owned compact output path");
  let selected:string|undefined;
  if(!packaged){
    signal.throwIfAborted();
    selected=ports.output();
    validateSite(selected);
    await ports.execute("package",[sourcePath,sourcePin,paths.build,buildReceipt.pin,selected,baselinePin,...previous]);
    packaged=await ports.read(paths.package);
  }
  signal.throwIfAborted();
  assert.ok(packaged,"The candidate packager did not publish its receipt");
  const receipt:Package=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(packaged));
  assert.ok(receipt.candidateReceipt===sourcePin&&receipt.buildReceipt===buildReceipt.pin&&receipt.baselinePin===baselinePin&&receipt.sourceCut===source.digest&&
    receipt.componentSha256===build.compiler.componentSha256&&digest.test(receipt.candidateSha256)&&digest.test(receipt.rawReceiptSha256)&&
    isAbsolute(receipt.rawReceiptPath)&&(selected===undefined||receipt.compact===selected),"Packaged candidate differs from the native build");
  validateSite(receipt.compact);
  await ports.verifyPackage(receipt,build);
  signal.throwIfAborted();
  return {build:buildReceipt,package:{path:paths.package,pin:sha(packaged)},candidate:receipt.compact,candidatePin:receipt.candidateSha256};
}

/** 📤 Verifies or produces release artifacts and returns their exact acceptance inputs. */
export async function collectBimCandidateArtifactsV1(sourcePin:string,signal:AbortSignal){
  assert.ok(digest.test(sourcePin),"Provide the final BIM source receipt SHA-256");
  const root=join(import.meta.dirname,"🗑️generated"),sourcePath=join(root,"bim-candidate-source-release.json");
  const {baseline,baselinePin,checkout}=bimPagesDestinationV1(root);
  const read=async(path:string)=>{
    try{
      assert.ok((await lstat(path)).isFile(),"Expected a physical BIM artifact receipt");
      return await readFile(path,{signal});
    }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
  };
  const [{expectedUpgradeCohortPinsV1},{assertGuardedBimComponentReceiptV1,readGuardedBimBuildV1},
    {readSealedBimPagesCandidateV1,verifyBimPagesCheckoutV1},{siteModuleRouteV1}]=await Promise.all([
    import("./site/upgrade-custody.mjs"),import("./bim-compiled-component.ts"),import("./pages-install.ts"),import("./bim-site-route.mjs"),
  ]);
  const review=await read(baseline);
  assert.ok(review&&sha(review)===baselinePin,"The reviewed Pages baseline changed");
  const reviewed=JSON.parse(review.toString("utf8"));
  assert.equal(reviewed.root,checkout,"Unexpected Pages checkout in the release baseline");
  await verifyBimPagesCheckoutV1(reviewed,signal);
  const cohorts=await expectedUpgradeCohortPinsV1(reviewed,checkout,signal);
  const previous=["--baseline",baseline,baselinePin,"--checkout",checkout];
  for(const entry of cohorts){
    const path=join(root,"pages-"+entry.cohort+"-descriptor.json"),bytes=await read(path);
    assert.ok(bytes&&sha(bytes)===entry.oldReleaseSha256,"Historical Pages descriptor differs from the reviewed checkout");
    previous.push("--previous",path,entry.oldReleaseSha256);
  }
  const sourceBytes=await read(sourcePath);
  assert.ok(sourceBytes&&sha(sourceBytes)===sourcePin,"BIM source receipt differs from its pin");
  const source=JSON.parse(sourceBytes.toString("utf8"));
  assert.ok(isAbsolute(source.root)&&isAbsolute(source.origin),"Expected exact candidate source and origin");
  const {bimBrowserAcceptanceArgsV1,bimBrowserCompilerInputV1}=await import("./bim-candidate-browser-input.ts");
  let browser:Pick<Awaited<ReturnType<typeof readGuardedBimBuildV1>>,"compiler">&{input:Awaited<ReturnType<typeof bimBrowserCompilerInputV1>>}|undefined;
  let releasePin:string|undefined;
  const result=await runBimCandidateArtifactsV1({root,sourcePath,sourcePin,baselinePin,previous,signal},{
    read,output:()=>join(root,"bim-site-"+randomBytes(8).toString("hex")),
    async execute(phase,args){
      signal.throwIfAborted();
      const script=phase==="build"?"bim-candidate-build.ts":"bim-candidate-package.ts";
      const child=spawn("repo",["tools","exec","--light","bun","--",join(import.meta.dirname,script),...args],
        {signal,stdio:"inherit",env:{...process.env,SEMIO_LANGUAGE:"en"}});
      const code=await new Promise<number|null>((done,fail)=>{child.once("error",fail);child.once("close",done);});
      assert.equal(code,0,"BIM "+phase+" did not complete");
    },
    async verifyBuild({path,pin}){
      const build=await readGuardedBimBuildV1(path,pin,signal);
      assert.ok(build.candidateReceipt===sourcePin&&build.candidateDigest===source.digest,"Native BIM build belongs to a different source");
      const native=await read(build.compiler.provenance);
      assert.ok(native&&sha(native)===build.compiler.provenanceSha256,"Native compiler provenance changed");
      browser={compiler:build.compiler,input:await bimBrowserCompilerInputV1(JSON.parse(native.toString("utf8")),build.compiler.sourceRoot,source.root,signal)};
      return build;
    },
    async verifyPackage(receipt,build){
      const rawPath=relative(build.state,receipt.rawReceiptPath);
      assert.ok(rawPath&&!isAbsolute(rawPath)&&rawPath!==".."&&!rawPath.startsWith(".."+sep),"Raw receipt is outside the private build");
      const raw=await read(receipt.rawReceiptPath);
      assert.ok(raw&&sha(raw)===receipt.rawReceiptSha256,"Raw BIM export receipt changed");
      const {view}=await readSealedBimPagesCandidateV1(receipt.compact,receipt.candidateSha256,signal);
      const releaseBytes=await view.readFile("release.json");
      releasePin=sha(releaseBytes);
      const release=JSON.parse(releaseBytes.toString("utf8"));
      const module=siteModuleRouteV1(release).slice(1);
      assertGuardedBimComponentReceiptV1((await view.readFile(module+"🧾️receipt.json")).toString("utf8"),build.compiler);
    },
  });
  assert.ok(browser&&releasePin,"Expected verified browser inputs");
  const browserArgs=bimBrowserAcceptanceArgsV1({...result,sourceRoot:source.root,sourceOrigin:source.origin,sourceCut:source.digest,
    provenance:browser.compiler.provenance,component:browser.compiler.componentSha256,compilerInput:browser.input});
  return {...result,browserArgs,sourceOrigin:source.origin as string,sourceCut:source.digest as string,
    componentSha256:browser.compiler.componentSha256,provenanceSha256:browser.compiler.provenanceSha256,releaseSha256:releasePin,
    historical:{baseline,baselinePin,checkout,cohorts}};
}

if(import.meta.main){
  const [sourcePin,...extra]=process.argv.slice(2);
  assert.ok(sourcePin&&extra.length===0,"Provide the final BIM source receipt SHA-256");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("BIM artifact handoff cancelled"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try{console.log(JSON.stringify(await collectBimCandidateArtifactsV1(sourcePin,controller.signal)));}
  finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
