/** Opt-in candidate preflight. It cannot certify pixels until a frame-bound paint witness exists.
 * repo tools exec --light bun -- <ticket>/preview-pixel-candidate.ts <candidate> [chrome-channel] */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Flow, texts, watchPageErrors, watchSiteRequests } from "./flow-acceptance";
import { flowBrowserContextOptions } from "./site/browser-context";
import { serveFlowSiteV1 } from "./site/serve";
import { admitCandidateComponents } from "./candidate-components";
import newDocument from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🆕️new-document/🧫️fixtures/🔣️.json" with {type:"json"};
import { SITE_MANIFEST, readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

if (!process.argv[2] || process.argv.length > 4) throw Error("Give a published candidate folder and optional Chrome channel");
const root=resolve(import.meta.dir,"../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium }=await import(join(root,"node_modules/playwright/index.mjs"));
const candidate=await realpath(process.argv[2]),manifest=join(candidate,SITE_MANIFEST);
const receiptHash=async()=>createHash("sha256").update(await readFile(manifest)).digest("hex");
const receiptSha256=await receiptHash(),checked=await readSitePromotionCandidateV1(candidate,receiptSha256);
const files=new Map(checked.files.map(({path,sha256})=>[path,sha256]));
const output=join(import.meta.dir,"🗑️generated","acceptance");await mkdir(output,{recursive:true});
const reportRoot=await mkdtemp(join(output,`preview-pixel-${checked.release}-`));
const server=await serveFlowSiteV1(candidate,0,files);let browser:Awaited<ReturnType<typeof chromium.launch>>|undefined;
const cases:Record<string,unknown>[]=[];let descriptors:unknown;
try {
 descriptors=await admitCandidateComponents(server.origin,checked.release,files);
 browser=await chromium.launch({headless:true,args:["--enable-unsafe-webgpu","--enable-gpu",...(process.platform==="darwin"?["--use-angle=metal"]:[])],...(process.argv[3]?{channel:process.argv[3]}:{})});
 for(const language of ["en","de"] as const){
  const context=await browser.newContext({...flowBrowserContextOptions(language),deviceScaleFactor:1});
  const page=await context.newPage(),errors=watchPageErrors(page),requests=watchSiteRequests(page,server.origin,checked.release);
  const entry:Record<string,unknown>={language,status:"inconclusive",errors,requests};
  try {
   const flow=new Flow(page,texts(language)),origin=new URL(server.origin);origin.searchParams.delete("example");
   await flow.open(origin,false);await flow.command(newDocument.label[language],newDocument.commandId);
   if((await flow.snapshot()).widgets.length!==0)throw Error("Fresh empty graph was not observed");
   const ellipse=await flow.insert("draw.shape.ellipse"),stroke=await flow.insert("draw.style.stroke");
   await flow.connect(ellipse,"draw.drawing",stroke,"drawing");
   const graph=await flow.snapshot();
   if(!graph.synapses.some(row=>row.from===ellipse&&row.to===stroke))throw Error("Ellipse-to-stroke edge was not observed");
   await flow.select([ellipse]);
   const surface=await flow.preview("drawing"),canvas=surface.locator("canvas").first();
   entry.graph={ellipse,stroke,edgeObserved:true};
   entry.controlCanvas=await canvas.evaluate(element=>{const box=element.getBoundingClientRect();return {width:element.width,height:element.height,cssWidth:box.width,cssHeight:box.height,deviceScale:devicePixelRatio};});
   entry.reason="The current Canvas2d host does not expose a frame-bound live camera, evaluated layer identity and paint revision. A matched control cannot be proved; no pixel verdict was attempted.";
  }catch(error){entry.reason="Inconclusive interaction or missing public proof";entry.error=String(error instanceof Error?error.message:error).slice(0,2000);}
  if(errors.length||requests.length){entry.reason="Inconclusive due to page or request failure";}
  await context.close();cases.push(entry);
 }
 const receiptUnchanged=await receiptHash()===receiptSha256;
 const report={kind:"preview-pixel-candidate",candidate,release:checked.release,receiptSha256,receiptUnchanged,descriptors,cases,passed:false,limitation:"No current frame-bound camera and layer witness. No acceptance or promotion authority."};
 const reportPath=join(reportRoot,"preview-pixel.json");await writeFile(reportPath,JSON.stringify(report,null,2)+"\n");
 console.log(`Preview pixel diagnostic inconclusive: ${reportPath}`);process.exitCode=1;
}finally{await browser?.close();await server.close();}
