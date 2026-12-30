/** 🧭️ Imports and exports a synthetic vector through the pinned Draw UI and checks the resulting SVG. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import { preflightPagesPinV1,verifyPagesBootPinV1 } from "./pages-smoke-pin-dec30.mjs";
import { svgVectorOracleV1 } from "./svg-vector-export-dec30.mjs";
const args=process.argv.slice(2),flag=name=>{const index=args.indexOf(name);assert(index>=0&&args[index+1]&&!args[index+1].startsWith("--"),name+" needs a value");return args[index+1];};
const origin=flag("--serve"),locale=flag("--locale"),version=flag("--release-version"),outputArg=flag("--output");
assert(["en","de"].includes(locale)&&/^[a-f0-9]{64}$/u.test(version),"Expected locale en|de and exact release SHA-256");
const ticket=dirname(fileURLToPath(import.meta.url)),generated=resolve(ticket,"🗑️generated"),output=resolve(outputArg),local=relative(generated,output);
assert(local&&!isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep),"Output must be a fresh directory within the ticket's generated folder");await mkdir(output,{recursive:false});
const report={origin,locale,version,phase:"preflight",steps:[],errors:[],resources:[],status:"running"};
const save=()=>writeFile(join(output,"svg-vector.json"),JSON.stringify(report,null,2)+"\n");
const note=name=>{report.phase=name;report.steps.push(name);console.log("[draw-svg-vector] "+name);};
let browser,page;
try {
 note("preflight");await save();const pin=await preflightPagesPinV1(origin,version);report.release=pin;
 const tests=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser"),require=createRequire(join(tests,"🟦️.mjs"));
 const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
 process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
 const {chromium}=require("playwright"),{openCommandRow,openCommandForm}=await import(pathToFileURL(join(tests,"🎛️commands.mjs")).href);
 const fixture=JSON.parse(await readFile(join(tests,"🧭️journeys.json"),"utf8")),shared=JSON.parse(await readFile(join(tests,"🔣️.json"),"utf8")),spec=JSON.parse(await readFile(join(ticket,"svg-vector-export-dec30.json"),"utf8"));
 report.fixture=await svgVectorOracleV1(Buffer.from(fixture.svg),spec);
 browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});report.browserVersion=browser.version();
 const context=await browser.newContext({locale,viewport:{width:1600,height:1000},acceptDownloads:true});page=await context.newPage();
 const target=new URL(origin);target.searchParams.set("plugin","draw");const manifestUrl=new URL("semio-release.json",target).href;
 page.on("pageerror",error=>report.errors.push({phase:report.phase,error:String(error)}));
 page.on("console",message=>{if(message.type()==="error"||message.text().includes("refused: dispatch-failed"))report.errors.push({phase:report.phase,error:message.text(),url:message.location().url||null});});
 page.on("requestfailed",request=>{if(report.resources.length<500)report.resources.push({phase:report.phase,url:request.url(),error:request.failure()?.errorText??""});});
 await page.routeWebSocket(address=>address.host===target.host&&address.searchParams.has("token"),()=>undefined);
 note("cold");await save();const [boot,navigation]=await Promise.all([page.waitForResponse(response=>response.url()===manifestUrl,{timeout:180000}),page.goto(target.href,{waitUntil:"domcontentloaded",timeout:180000})]);
 assert.equal(navigation?.status(),200);await verifyPagesBootPinV1(boot,target,pin,"cold");
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:180000});assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),shared.ready);
 await page.locator('[data-surface-role="editor"]:visible [data-ui-node-key="drawing.play.composite"] canvas:visible').first().waitFor({state:"visible",timeout:90000});
 note("import");const row=await openCommandRow(page,{...shared.exportCommand,command:"importDocument"});
 const [chooser]=await Promise.all([page.waitForEvent("filechooser",{timeout:30000}),row.click({timeout:15000})]);await chooser.setFiles({name:"synthetic.svg",mimeType:"image/svg+xml",buffer:Buffer.from(fixture.svg)});
 const panel=page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();if(!await panel.isVisible())await page.locator('button[id="framework.panel.artifact"]').first().click({timeout:15000});
 await panel.locator('[role="treeitem"][data-tree-row-kind="leaf"][data-drag-mime="application/x-semio-tree-row-reorder"]').first().waitFor({state:"visible",timeout:90000});
 note("export");const form=await openCommandForm(page,shared.exportCommand);await form.arg("format").click({timeout:15000});await page.getByRole("option",{name:"SVG",exact:true}).click({timeout:15000});
 const [download]=await Promise.all([page.waitForEvent("download",{timeout:120000}),form.execute.click({timeout:15000})]);assert.equal(await download.failure(),null);assert(download.suggestedFilename().toLowerCase().endsWith(".svg"));
 const bytes=await readFile(await download.path());note("verify");report.vector=await svgVectorOracleV1(bytes,spec);report.export={bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")};
 const [after,ok]=await Promise.all([page.waitForResponse(response=>response.url()===manifestUrl,{timeout:30000}),page.evaluate(async()=>{const response=await fetch("semio-release.json",{cache:"no-cache"});return response.ok;})]);
 assert(ok,"The browser cannot recheck the release manifest");await verifyPagesBootPinV1(after,target,pin,"post-export");
 await writeFile(join(output,"export.svg"),bytes);assert.equal(report.errors.length,0,JSON.stringify(report.errors));note("verified");report.status="passed";
} catch(error){report.status="failed";report.failure={phase:report.phase,message:String(error)};console.error("[draw-svg-vector] "+JSON.stringify(report.failure));if(page)await page.screenshot({path:join(output,"failure.png"),timeout:5000}).catch(()=>undefined);process.exitCode=1;}
finally {await save();await browser?.close().catch(()=>undefined);}
