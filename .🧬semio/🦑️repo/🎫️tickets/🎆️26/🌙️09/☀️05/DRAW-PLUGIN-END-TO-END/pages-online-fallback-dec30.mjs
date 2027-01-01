/** 🌐️ Exercises the pinned first-start Open online control while the startup core is stalled. */
import assert from "node:assert/strict";
import { drawCacheKeysV1 } from "./pages-cache-recovery-dec30.mjs";
import { createRequire } from "node:module";
import { mkdir,writeFile } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { fileURLToPath } from "node:url";
import { readOnlineCandidateV1,stalledFirstRequestV1,verifyObservedOnlineCandidateV1 } from "./online-fallback-dec30.mjs";
const args=process.argv.slice(2),flag=(name,fallback)=>{const index=args.indexOf(name);if(index<0)return fallback;assert(args[index+1]&&!args[index+1].startsWith("--"),name+" needs a value");return args[index+1];};
const origin=flag("--serve"),locale=flag("--locale"),version=flag("--release-version"),outputArg=flag("--output");
assert(origin&&["en","de"].includes(locale)&&/^[a-f0-9]{64}$/u.test(version??"")&&outputArg,"Expected --serve, --locale en|de, --release-version SHA-256 and --output");
const ticket=dirname(fileURLToPath(import.meta.url)),generated=resolve(ticket,"🗑️generated"),output=resolve(outputArg),local=relative(generated,output);
assert(local&&!isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep),"Output must be a fresh directory within the ticket's generated folder");await mkdir(output,{recursive:false});
const report={origin,locale,version,phase:"preflight",steps:[],errors:[],resources:[],status:"running"};
const save=()=>writeFile(join(output,"online-fallback.json"),JSON.stringify(report,null,2)+"\n");
const note=name=>{report.phase=name;report.steps.push(name);console.log("[draw-online] "+name);};
let browser,page,gate,clicked=false;
const deadline=async(promise,ms)=>{let timer;try{return await Promise.race([promise,new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("Startup core request was not intercepted")),ms);})]);}finally{clearTimeout(timer);}};
try {
 note("preflight");await save();const selected=await readOnlineCandidateV1(origin,version);report.release=selected.pin;report.startupCore={path:selected.file.path,bytes:selected.file.bytes,sha256:selected.file.sha256,url:selected.url};
 const tests=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser"),require=createRequire(join(tests,"🟦️.mjs"));
 const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
 process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
 const {chromium}=require("playwright");browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});report.browserVersion=browser.version();
 const context=await browser.newContext({locale,viewport:{width:1440,height:900}});page=await context.newPage();
 const target=new URL(origin);target.searchParams.set("plugin","draw");const manifestUrl=new URL("semio-release.json",target).href,expected=new URL(selected.url);
 const sameCore=url=>{const actual=new URL(url);return actual.origin===expected.origin&&actual.pathname===expected.pathname;};
 page.on("pageerror",error=>report.errors.push({phase:report.phase,error:String(error)}));
 page.on("console",message=>{const text=message.text(),location=message.location().url;if(clicked&&location&&sameCore(location)&&text.includes("ERR_ABORTED"))return;if(message.type()==="error"||text.includes("refused: dispatch-failed"))report.errors.push({phase:report.phase,error:text,url:location||null});});
 page.on("requestfailed",request=>{if(clicked&&sameCore(request.url())&&request.failure()?.errorText?.includes("ABORTED"))return;if(report.resources.length<500)report.resources.push({phase:report.phase,url:request.url(),error:request.failure()?.errorText??""});});
 page.on("response",response=>{if(response.status()>=400&&report.resources.length<500)report.resources.push({phase:report.phase,url:response.url(),status:response.status()});});
 gate=stalledFirstRequestV1(selected.url);await context.route(url=>url.origin===expected.origin&&url.pathname===expected.pathname,route=>gate.handle(route));
 note("cold");await save();const [boot,navigation]=await Promise.all([page.waitForResponse(response=>response.url()===manifestUrl,{timeout:180000}),page.goto(target.href,{waitUntil:"domcontentloaded",timeout:180000})]);
 assert.equal(navigation?.status(),200);assert(boot.ok()&&boot.request().redirectedFrom()===null,"Boot manifest request failed or redirected");verifyObservedOnlineCandidateV1(await boot.json(),target,selected);
 assert.equal(await page.evaluate(()=>navigator.serviceWorker.controller===null),true,"A fresh context must start uncontrolled");
 const online=page.getByRole("button",{name:locale==="de"?"Online öffnen":"Open online",exact:true});await online.waitFor({state:"visible",timeout:60000});
 await deadline(gate.entered,60000);note("stalled");
 const keys=drawCacheKeysV1(selected.file,target);
 const cached=()=>page.evaluate(async keys=>{
  const cache=await caches.open("semio-content-v2");
  return (await Promise.all(keys.map(key=>cache.match(key)))).some(Boolean);
 },keys);
 assert.equal(await cached(),false,"Partial startup core must not be cached");await save();
 note("open-online");clicked=true;const [core]=await Promise.all([page.waitForResponse(response=>sameCore(response.url())&&response.ok(),{timeout:180000}),(async()=>{await online.click();gate.release();})()]);
 report.onlineCoreUrl=core.url();assert(gate.count()>=2,"The direct online load must request the core again");
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:180000});
 assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),"draw");
 await page.locator('[data-surface-role="editor"]:visible [data-ui-node-key="drawing.play.composite"] canvas:visible').first().waitFor({state:"visible",timeout:90000});
 assert.equal(await cached(),false,"The aborted speculative core must not be cached");
 assert.equal(await page.evaluate(()=>navigator.serviceWorker.controller===null),true,"The online fallback must not claim control");
 assert.notEqual(await page.evaluate(()=>document.documentElement.dataset.semioOffline),"ready","The direct online fallback must not claim offline readiness");
 assert.equal(report.errors.length,0,JSON.stringify(report.errors));note("editor-visible");report.status="passed";
} catch(error){report.status="failed";report.failure={phase:report.phase,message:String(error)};console.error("[draw-online] "+JSON.stringify(report.failure));if(page)await page.screenshot({path:join(output,"failure.png"),timeout:5000}).catch(()=>undefined);process.exitCode=1;}
finally {gate?.release();await save();await browser?.close().catch(()=>undefined);}
