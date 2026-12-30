import {test,expect} from "bun:test";
import {createHash,randomBytes} from "node:crypto";
import {mkdir,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {snapshotSite} from "./static-site-seal.mjs";
import {staticCoreDirectory} from "./static-core-proof.mjs";
import {readStaticRelease} from "./static-release-authority.mjs";
import {optionalPlan,readCase} from "./optional-sealed-runner-plan.mjs";
import index from "./optional-sealed-index.json";
const digest=(s:string)=>createHash("sha256").update(s).digest("hex");
test("verify CLI accepts matching physical receipts and rejects changed artifact",async()=>{
 const generated=join(import.meta.dir,"🗑️generated"),suffix=randomBytes(4).toString("hex"),release="ot"+suffix,siteName="os"+suffix,run="or"+suffix;
 const site=join(generated,siteName),capture=join(generated,release+".json"),proof=join(generated,release+"-coreproof.json"),seal=join(generated,release+"-site-seal.json"),summary=join(generated,run+"-summary"),dir=join(generated,run+"-00"),browser=join(dir,"browser");
 const paths={site,capture,proof,seal},args=["--release",release,"--site",siteName,"--run",run,"--cases","empty-export"],cleanup=[site,capture,proof,seal,summary,dir];
 try{
  await mkdir(join(site,staticCoreDirectory.slice(1)),{recursive:true});const raw="semio_hub_stdio_pdf_1_7_editor_prototype_component.core.wasm";await writeFile(join(site,staticCoreDirectory.slice(1),raw),"test file");await writeFile(join(site,"index.html"),"fixture");
  const captureText=JSON.stringify({schema:"semio.cargo.capture/v1",exit:{status:0}}),captureHash=digest(captureText);await writeFile(capture,captureText);
  await writeFile(proof,JSON.stringify({schema:"semio.pdf.pages-core-proof/v1",captureSha256:captureHash,componentSha256:digest("component"),directory:staticCoreDirectory,files:{[raw]:{sha256:digest("test file"),bytes:9,raw,stagedSha256:digest("test file")}}}));
  await writeFile(seal,JSON.stringify({...await snapshotSite(site,captureHash),site:siteName}));const identity=await readStaticRelease(paths),inputs={capture:digest(captureText),proof:digest(await Bun.file(proof).text()),seal:digest(await Bun.file(seal).text())};
  await mkdir(browser,{recursive:true});await mkdir(summary);const journey="[]",artifact=join(browser,"file.pdf");await writeFile(artifact,"asset");await writeFile(join(browser,"journey.json"),journey);
  for(const n of ["seal-before.json","seal-after.json"])await writeFile(join(dir,n),JSON.stringify(identity));await writeFile(join(dir,"terminal.json"),JSON.stringify({site,identity,childExit:0,pass:true,evidence:{pass:true,journeySha256:digest(journey),artifacts:[{path:artifact,sha256:digest("asset")}]},error:""}));
  const plan=optionalPlan([...args,"--execute"],index),start=new Date().toISOString(),detail=await readCase(generated,plan.cases[0],identity,site,0),result={id:"empty-export",run:run+"-00",startedAt:start,finishedAt:start,exitCode:0,...detail};
  await writeFile(join(summary,"plan.json"),JSON.stringify({plan,identity,inputs,startedAt:start}));await writeFile(join(summary,"case-00.json"),JSON.stringify(result));await writeFile(join(summary,"summary.json"),JSON.stringify({schema:"semio.pdf.optional-sealed-run/v1",release,site:siteName,identity,inputs,startedAt:start,finishedAt:start,status:"passed",fatal:"",results:[result],notRun:[],releaseGate:false}));
  const verify=async()=>{const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dir,"optional-sealed-runner.ts"),...args,"--verify"],{stdout:"pipe",stderr:"pipe"});return {code:await child.exited,output:await new Response(child.stdout).text(),error:await new Response(child.stderr).text()}};
  const good=await verify();expect(good.code).toBe(0);expect(good.output).toContain('"verified": true');await writeFile(artifact,"tampered");expect((await verify()).code).not.toBe(0);await writeFile(artifact,"asset");await writeFile(capture,captureText+" ");expect((await verify()).code).not.toBe(0);
 }finally{await Promise.all(cleanup.map(p=>rm(p,{recursive:true,force:true})))}
},30000);
