import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { spawn } from "node:child_process";
import { constants,type BigIntStats } from "node:fs";
import { lstat,mkdtemp,open,realpath } from "node:fs/promises";
import { basename,dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { createInterface } from "node:readline";
import { bimCombinedScheduleIntentV1 } from "./bim-final-source.ts";
import { collectBimCandidateArtifactsV1 } from "./bim-candidate-artifacts.ts";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";

const digest=/^[a-f0-9]{64}$/u;
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const phases=["browser","speed","upgrade"] as const;
type Phase=typeof phases[number];
const proofName=(phase:Phase)=>"pages-"+phase+"-proof.json";
type Pointer=Readonly<{path:string;pin:string}>;
type Identity=Readonly<{buildPin:string;candidatePin:string;suitePin:string}>;
type Request=Identity&Readonly<{root:string;baselinePin:string;signal:AbortSignal}>;
type Marker=Identity&Pointer&Readonly<{phase:Phase;baselinePin?:string}>;
type Ports<Visual>=Readonly<{
  read(path:string):Promise<Buffer|undefined>;
  publish(path:string,receipt:Marker):Promise<void>;
  produce(phase:Phase,browser:Pointer|undefined):Promise<string>;
  verify(phase:Phase,source:Pointer,bytes:Buffer):Promise<Visual|undefined>;
}>;
const contained=(root:string,path:string)=>{
  const child=relative(root,path);
  return Boolean(child)&&!isAbsolute(child)&&child!==".."&&!child.startsWith(".."+sep);
};
const decode=(bytes:Buffer)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));

/** 🧾 Keeps acceptance bound to its candidate and upgrade evidence to its Pages baseline. */
export function bimEvidenceCheckpointPathsV1({root,buildPin,candidatePin,suitePin,baselinePin}:Omit<Request,"signal">){
  assert.ok(isAbsolute(root)&&resolve(root)===root&&[buildPin,candidatePin,suitePin,baselinePin].every(pin=>digest.test(pin)),"Expected exact BIM evidence identity");
  const pins=[buildPin,candidatePin,suitePin];
  const key=sha(Buffer.from(JSON.stringify(pins))).slice(0,24);
  const upgradeKey=sha(Buffer.from(JSON.stringify([...pins,baselinePin]))).slice(0,24);
  return {browser:join(root,"bim-browser-"+key+".json"),speed:join(root,"bim-speed-"+key+".json"),upgrade:join(root,"bim-upgrade-"+upgradeKey+".json"),
    review:join(root,"bim-pending-review-"+upgradeKey+".json")};
}

/** 🗂️ Allocates an owned upgrade proof folder and keeps browser work directly under generated. */
export async function createBimUpgradeProofLocationV1(root:string){
  const folder=await mkdtemp(join(root,"q-"));
  return {work:root,proof:join(folder,proofName("upgrade"))};
}

/** 📋 Resumes browser, speed and upgrade evidence and returns the pending visual checklist. */
export async function runBimCandidateEvidenceV1<Visual>(request:Request,ports:Ports<Visual>){
  const paths=bimEvidenceCheckpointPathsV1(request);
  const {root,buildPin,candidatePin,suitePin,baselinePin,signal}=request,identity={buildPin,candidatePin,suitePin};
  signal.throwIfAborted();
  const snapshots=await Promise.all(phases.map(phase=>ports.read(paths[phase])));
  const missing=snapshots.indexOf(undefined);
  assert.ok(missing<0||snapshots.slice(missing).every(value=>value===undefined),"A retained BIM proof has no earlier release checkpoint");
  const pointers=new Map<Phase,Pointer>();
  let visual:Visual|undefined;
  for(const [index,phase] of phases.entries()){
    signal.throwIfAborted();
    const snapshot=snapshots[index],record:Marker|undefined=snapshot===undefined?undefined:decode(snapshot);
    const baseline=phase==="upgrade"?baselinePin:undefined;
    if(snapshot!==undefined)assert.ok(record&&typeof record==="object"&&typeof record.path==="string"&&typeof record.pin==="string"&&
      record.phase===phase&&record.buildPin===buildPin&&record.candidatePin===candidatePin&&record.suitePin===suitePin&&record.baselinePin===baseline&&
      digest.test(record.pin),"BIM evidence checkpoint identifies a different release");
    const path=record?.path??await ports.produce(phase,pointers.get("browser"));
    assert.ok(typeof path==="string"&&isAbsolute(path)&&resolve(path)===path&&contained(root,dirname(path))&&
      basename(path)===proofName(phase),"Expected an owned "+phase+" proof");
    signal.throwIfAborted();
    const bytes=await ports.read(path);
    assert.ok(bytes,"BIM "+phase+" producer did not publish its proof");
    const pointer={path,pin:sha(bytes)};
    assert.ok(record===undefined||record.pin===pointer.pin,"Retained BIM "+phase+" proof changed");
    const validated=await ports.verify(phase,pointer,bytes);
    if(phase==="browser")visual=validated;
    signal.throwIfAborted();
    if(!record)await ports.publish(paths[phase],{...identity,...pointer,phase,...(baseline?{baselinePin:baseline}:{})});
    pointers.set(phase,pointer);
  }
  assert.ok(visual!==undefined,"The BIM browser proof lacks its verified visual checklist");
  for(const [phase,pointer] of pointers){
    signal.throwIfAborted();
    const current=await ports.read(pointer.path);
    assert.ok(current&&sha(current)===pointer.pin,"BIM "+phase+" proof changed during release verification");
  }
  return {browser:pointers.get("browser")!,speed:pointers.get("speed")!,upgrade:pointers.get("upgrade")!,visual};
}

/** 📄 Reads bounded evidence through its verified physical descriptor. */
export async function readBimReleaseEvidenceFileV1(path:string,signal:AbortSignal){
  signal.throwIfAborted();
  let stat:BigIntStats;
  try {stat=await lstat(path,{bigint:true});}
  catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
  assert.ok(stat.isFile()&&stat.size<=4_194_304n&&await realpath(dirname(path))===dirname(path),"Expected bounded physical BIM acceptance evidence");
  const file=await open(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
  const same=(other:typeof stat)=>other.isFile()&&other.dev===stat.dev&&other.ino===stat.ino&&other.size===stat.size&&
    other.mtimeNs===stat.mtimeNs&&other.ctimeNs===stat.ctimeNs;
  try{
    assert.ok(same(await file.stat({bigint:true})),"BIM acceptance evidence moved before reading");
    const bytes=Buffer.alloc(Number(stat.size));
    let offset=0;
    while(offset<bytes.length){
      signal.throwIfAborted();
      const {bytesRead}=await file.read(bytes,offset,bytes.length-offset,offset);
      assert.ok(bytesRead>0,"BIM acceptance evidence ended early");
      offset+=bytesRead;
    }
    assert.ok(same(await file.stat({bigint:true}))&&same(await lstat(path,{bigint:true})),"BIM acceptance evidence changed while reading");
    signal.throwIfAborted();
    return bytes;
  }finally{await file.close();}
}

async function runChild(script:string,args:string[],signal:AbortSignal,capture=false,environment:NodeJS.ProcessEnv={}){
  signal.throwIfAborted();
  const child=spawn("repo",["tools","exec","--light","bun","--",join(import.meta.dirname,script),...args],
    {signal,stdio:["ignore",capture?"pipe":"inherit","inherit"],env:{...process.env,...environment,SEMIO_LANGUAGE:"en"}});
  const exit=new Promise<number|null>((done,fail)=>{child.once("error",fail);child.once("close",done);});
  const observe=async()=>{
    if(!child.stdout)return undefined;
    let folder:string|undefined,seen=0;
    for await(const line of createInterface({input:child.stdout,crlfDelay:Infinity})){
      console.log(line);
      const match=/^(?:Acceptance passed|Automated acceptance passed; [0-9]+ visual checks? pending); scenarios: .+; evidence: (.+)$/u.exec(line);
      if(match){
        seen++;
        folder=match[1];
      }
    }
    assert.ok(seen<=1,"Multiple full browser acceptance result paths");
    return folder;
  };
  const [code,folder]=await Promise.all([exit,observe()]);
  assert.equal(code,0,"BIM release producer failed: "+script);
  return folder;
}

/** 🪪 Parses the explicitly selected final source identity. */
export function parseBimCandidateEvidenceArgumentsV1(args:readonly string[]){
  const [sourcePin,flag,intent,...extra]=args;
  assert.ok(sourcePin&&digest.test(sourcePin)&&extra.length===0&&((flag===undefined&&intent===undefined)||(flag==="--source-intent"&&intent===bimCombinedScheduleIntentV1)),"Provide the final BIM source receipt SHA-256 and optional exact source intent");
  return {sourcePin,...(intent?{sourceIntent:bimCombinedScheduleIntentV1}:{})};
}
async function main(args:string[]){
  const {sourcePin,sourceIntent}=parseBimCandidateEvidenceArgumentsV1(args);
  const controller=new AbortController(),{signal}=controller,stop=()=>controller.abort(new Error("BIM acceptance interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try{
    const root=join(import.meta.dirname,"🗑️generated"),artifacts=await collectBimCandidateArtifactsV1(sourcePin,signal,{sourceIntent});
    const {runBimCandidateMountedDxfV1}=await import("./bim-candidate-mounted-dxf.ts");
    const mountedDxf=await runBimCandidateMountedDxfV1(sourcePin,signal,{sourceIntent});
    const [{browserSuiteIdentityV1},{verifyPagesBrowserProofV1},{preparePagesVisualChecklistV1},
      {verifyBimSpeedProofV1},{verifyUpgradeProofV1}]=await Promise.all([
      import("./bim-browser-suite.mjs"),import("./bim-acceptance-runner.mjs"),import("./bim-pages-visual-authoring.mjs"),
      import("./bim-speed-proof.ts"),import("./site/upgrade-proof.mjs"),
    ]);
    const suite=await browserSuiteIdentityV1({signal,profile:artifacts.suiteProfile});
    const {candidatePin,candidate,releaseSha256,sourceCut,componentSha256,provenanceSha256,build,historical,sourceOrigin}=artifacts;
    const committed="/Users/ueli/.sbct/pubtest";
    assert.equal(await realpath(committed),committed,"Expected the physical committed Pages cohort");
    const archived=await readBimReleaseEvidenceFileV1(join(committed,"release.json"),signal);
    assert.ok(archived&&sha(archived)===historical.cohorts[0]?.oldReleaseSha256,"Committed Pages cohort differs from its reviewed descriptor");
    const expected={candidateSha256:candidatePin,releaseSha256,sourceCut,componentSha256,provenanceSha256,suiteSha256:suite.digest};
    const request={root,buildPin:build.pin,candidatePin,suitePin:suite.digest,baselinePin:historical.baselinePin,signal};
    const result=await runBimCandidateEvidenceV1(request,{
      read:path=>readBimReleaseEvidenceFileV1(path,signal),
      async publish(path,receipt){await publishBimCandidateReceiptV1(path,receipt,signal);},
      async produce(phase,browser){
        if(phase==="browser"){
          const folder=await runChild("bim-acceptance-runner.mjs",artifacts.browserArgs,signal,true,
            {BIM_BROWSER_SUITE_PROFILE:artifacts.suiteProfile});
          assert.ok(folder,"Full browser acceptance returned no evidence folder");
          return join(folder,proofName(phase));
        }
        assert.ok(browser,"Expected the verified full browser proof");
        if(phase==="speed"){
          const out=join(root,"bim-speed-"+randomBytes(8).toString("hex"));
          await runChild("bim-speed-run.ts",["--candidate",candidate,"--browser-proof",browser.path,"--browser-proof-pin",browser.pin,
            "--out",out,"--source-origin",sourceOrigin,"--guarded-build",build.path,"--guarded-build-sha256",build.pin],signal);
          return join(out,proofName(phase));
        }
        const {work,proof}=await createBimUpgradeProofLocationV1(root);
        await runChild("site/upgrade-proof-run.mjs",[committed,historical.checkout,candidate,work,proof,
          historical.baseline,historical.baselinePin,candidatePin,browser.path,browser.pin,sourceOrigin,build.path,build.pin],signal);
        return proof;
      },
      async verify(phase,source,bytes){
        if(phase==="browser"){
          const browser=verifyPagesBrowserProofV1(bytes,source.pin,expected);
          assert.equal(browser.suiteSha256,suite.digest,"Browser proof uses a different authored suite");
          return preparePagesVisualChecklistV1({evidenceDir:dirname(source.path),candidateSha256:candidatePin,browserProofBytes:bytes,signal});
        }
        if(phase==="speed")await verifyBimSpeedProofV1(bytes,expected,dirname(source.path),signal);
        else verifyUpgradeProofV1(decode(bytes),{...expected,baselineSha256:historical.baselinePin,cohorts:historical.cohorts});
      },
    });
    const review={schema:"semio.bim.pages-pending-review/v1",candidate,candidatePin,build,sourcePin,mountedDxf,
      baseline:historical.baseline,baselinePin:historical.baselinePin,checkout:historical.checkout,
      browser:result.browser,speed:result.speed,upgrade:result.upgrade};
    const {review:reviewPath}=bimEvidenceCheckpointPathsV1(request);
    const previous=await readBimReleaseEvidenceFileV1(reviewPath,signal);
    const expectedReview=Buffer.from(JSON.stringify(review,null,2)+"\n");
    if(previous)assert.deepEqual(previous,expectedReview,"The pending visual review has different evidence");
    const reviewPin=previous?sha(previous):await publishBimCandidateReceiptV1(reviewPath,review,signal);
    console.log(JSON.stringify({reviewPath,reviewPin,...review,visual:result.visual}));
  }finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
if(import.meta.main)await main(process.argv.slice(2));
