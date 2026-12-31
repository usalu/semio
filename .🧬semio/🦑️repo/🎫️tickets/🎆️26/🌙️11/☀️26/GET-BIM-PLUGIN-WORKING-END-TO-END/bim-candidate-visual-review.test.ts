import { spawn } from "node:child_process";
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,readFile,rm,writeFile } from "node:fs/promises";
import { basename,join } from "node:path";
import { writeCandidate } from "./site/compact-candidate.mjs";
import { sealBimPagesCandidateV1 } from "./pages-install.ts";
import { writeGapReportFixtureV1 } from "./bim-gap-report-fixture.mjs";
import { pagesBrowserProofV1,scenariosV1,optionalScenariosV1,houseExportPhasesV1 } from "./bim-acceptance-runner.mjs";
import { createBimCandidateVisualReviewV1 } from "./bim-candidate-visual-review.ts";

const sha=(x:Uint8Array|string)=>createHash("sha256").update(x).digest("hex");
const text=(x:unknown)=>JSON.stringify(x,null,2)+"\n";
test("curated approvals bind the exact pending review and save idempotently",async()=>{
 const root=join(import.meta.dirname,"🗑️generated");await mkdir(root,{recursive:true});
 const work=await mkdtemp(join(root,"vr-")),candidate=join(root,"vc-"+basename(work)),signal=new AbortController().signal;
 let output:string|undefined;
 try{
  const trees=["/🔌️plugin-modules.aaaaaaaaaaaaaaaa/","/renderer-modules.bbbbbbbbbbbbbbbb/","/🖼️assets.cccccccccccccccc/","/🧶️bundles.dddddddddddddddd/"],module=trees[0]!.slice(1)+"🏬️bim/",componentSha256="4".repeat(64);
  const component={schema:"semio.plugin.component-receipt/v1",pluginId:"bim",packageId:"semio:bim",profile:"release",target:"wasm32-wasip2",wasmSha256:componentSha256,wasmBytes:8,semanticDescriptorSha256:"1".repeat(64),toolchain:"rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",sourceTreeDigest:"2".repeat(64),provenanceSha256:"3".repeat(64)};
  const incoming:[string,string][]=[["index.html","candidate"],[".nojekyll",""],["storage-worker.js","worker"],["release.json",JSON.stringify({trees,large:{}})],...trees.map(tree=>[tree.slice(1)+"leaf.txt","asset"] as [string,string]),[module+"🧾️receipt.json",text(component)],[module+"🧾️transpile.json",JSON.stringify({rawComponentSha256:componentSha256})]];
  await writeCandidate(candidate,incoming.map(([path,value])=>({path,source:Buffer.from(value)})));
  const sealed=await sealBimPagesCandidateV1(candidate,componentSha256,signal,{componentSha256,componentReceiptSha256:sha(text(component))});
  const evidence=join(work,"evidence");await mkdir(evidence);
  const {reports,checks,suiteSha256}=await writeGapReportFixtureV1(evidence);
  const manifest=text({status:"pending",checks,reports});await writeFile(join(evidence,"visual-review.json"),manifest);
  const scenarios=[...scenariosV1.filter(x=>x.name!=="house"),...houseExportPhasesV1,...optionalScenariosV1].map(x=>x.name);
  const proof=Buffer.from(text(pagesBrowserProofV1({candidateSha256:sealed.receiptSha256,componentSha256,sourceCut:"5".repeat(64),provenanceSha256:"6".repeat(64),releaseSha256:"7".repeat(64),visualManifestSha256:sha(manifest),suiteSha256,scenarios})));
  const browserPath=join(evidence,"pages-browser-proof.json");await writeFile(browserPath,proof);
  const pointer={path:join(work,"placeholder.json"),pin:"8".repeat(64)};
  const marker={schema:"semio.bim.pages-pending-review/v1",candidate,candidatePin:sealed.receiptSha256,build:pointer,sourcePin:"9".repeat(64),mountedDxf:pointer,baseline:join(work,"baseline.json"),baselinePin:"a".repeat(64),checkout:join(work,"checkout"),browser:{path:browserPath,pin:sha(proof)},speed:pointer,upgrade:pointer};
  const markerBytes=Buffer.from(text(marker)),reviewPath=join(work,"review.json");await writeFile(reviewPath,markerBytes);
  const approvals={reviewer:"Independent reviewer",approvals:checks.map(({group,check,screenshot,sha256}:any)=>({group,check,screenshot,sha256,result:"pass"}))};
  const approvalsBytes=Buffer.from(text(approvals)),approvalsPath=join(work,"approvals.json");await writeFile(approvalsPath,approvalsBytes);
  const request={root,reviewPath,reviewPin:sha(markerBytes),approvalsPath,approvalsPin:sha(approvalsBytes),signal};
  const result=await createBimCandidateVisualReviewV1(request);output=result.path;const verdict=JSON.parse(await readFile(result.path,"utf8"));
  expect(verdict.reviewer).toBe(approvals.reviewer);expect(verdict.checks).toEqual(approvals.approvals);expect(result.pin).toBe(sha(await readFile(result.path)));
  expect(await createBimCandidateVisualReviewV1(request)).toEqual(result);
  const child=spawn("repo",["tools","exec","--light","bun","--",join(import.meta.dirname,"bim-candidate-visual-review.ts"),reviewPath,request.reviewPin,approvalsPath,request.approvalsPin],{env:{...process.env,SEMIO_LANGUAGE:"en"},stdio:["ignore","pipe","pipe"],signal:AbortSignal.timeout(45_000)});
  let stdout="",stderr="";child.stdout.setEncoding("utf8");child.stderr.setEncoding("utf8");child.stdout.on("data",x=>stdout+=x);child.stderr.on("data",x=>stderr+=x);
  const status=await new Promise<number|null>((resolve,reject)=>{child.once("error",reject);child.once("close",resolve);});if(status!==0)throw Error("CLI failed: "+stdout+stderr);
  expect(JSON.parse(stdout.split("\n").find(line=>line.startsWith("{"))!)).toEqual(result);
  await expect(createBimCandidateVisualReviewV1({...request,reviewPath:work+"/../"+basename(work)+"/review.json"})).rejects.toThrow();
  const wrongMarker=Buffer.from(text({...marker,browser:{...marker.browser,pin:"0".repeat(64)}}));await writeFile(reviewPath,wrongMarker);
  await expect(createBimCandidateVisualReviewV1({...request,reviewPin:sha(wrongMarker)})).rejects.toThrow();await writeFile(reviewPath,markerBytes);
  const screenshot=join(evidence,checks[0].screenshot),originalImage=await readFile(screenshot);
  for(const mode of ["tamper","cancel","replace"]){
   const alternate=Buffer.from(text({...approvals,reviewer:"Alternate "+mode}));await writeFile(approvalsPath,alternate);
   const approvalPin=sha(alternate),key=sha(Buffer.from(JSON.stringify([request.reviewPin,approvalPin]))).slice(0,24),path=join(root,"bim-visual-verdict-"+key+".json");
   const abort=new AbortController();let visits=0;
   try {
    await expect(createBimCandidateVisualReviewV1({...request,approvalsPin:approvalPin,signal:abort.signal,progress:async message=>{
     if(message!=="Rechecking visual evidence"||++visits!==2)return;
     if(mode==="tamper")await writeFile(screenshot,"changed");
     if(mode==="cancel")abort.abort();
     if(mode==="replace"){await rm(path);await writeFile(path,"foreign");}
    }})).rejects.toThrow();
    if(mode==="replace")expect(await readFile(path,"utf8")).toBe("foreign");
    else await expect(readFile(path)).rejects.toHaveProperty("code","ENOENT");
   }finally{await rm(path,{force:true});await writeFile(screenshot,originalImage);}
  }
  await writeFile(approvalsPath,approvalsBytes);
  const cancelledExisting=new AbortController();
  await expect(createBimCandidateVisualReviewV1({...request,signal:cancelledExisting.signal,progress:message=>{if(message==="Rechecking visual evidence")cancelledExisting.abort();}})).rejects.toThrow();
  expect(sha(await readFile(result.path))).toBe(result.pin);
  await expect(createBimCandidateVisualReviewV1({...request,reviewPin:"0".repeat(64)})).rejects.toThrow();
  await expect(createBimCandidateVisualReviewV1({...request,approvalsPin:"0".repeat(64)})).rejects.toThrow();
  const incomplete=Buffer.from(text({...approvals,approvals:approvals.approvals.slice(1)}));await writeFile(approvalsPath,incomplete);
  await expect(createBimCandidateVisualReviewV1({...request,approvalsPin:sha(incomplete)})).rejects.toThrow();
  const extra=Buffer.from(text({...approvals,unknown:true}));await writeFile(approvalsPath,extra);
  await expect(createBimCandidateVisualReviewV1({...request,approvalsPin:sha(extra)})).rejects.toThrow();
  await writeFile(approvalsPath,approvalsBytes);
  const cancelled=new AbortController();cancelled.abort();await expect(createBimCandidateVisualReviewV1({...request,signal:cancelled.signal})).rejects.toThrow();
  await writeFile(join(evidence,checks[0].screenshot),"changed");
  await expect(createBimCandidateVisualReviewV1(request)).rejects.toThrow();
 }finally{if(output)await rm(output,{force:true});await rm(candidate,{recursive:true,force:true});await rm(work,{recursive:true,force:true});}
},50_000);
