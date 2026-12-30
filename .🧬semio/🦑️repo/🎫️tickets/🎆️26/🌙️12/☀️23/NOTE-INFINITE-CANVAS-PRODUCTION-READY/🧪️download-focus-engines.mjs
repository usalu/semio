/** \u{1f30d}\uFE0F Additional source-host download focus checks in one installed browser. */
import { readFile,writeFile,mkdir,unlink } from "node:fs/promises";
import { dirname,join } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import { createHash } from "node:crypto";
const engine=process.argv[2];if(!["firefox","webkit"].includes(engine))throw Error("Expected firefox or webkit");
const ticket=dirname(fileURLToPath(import.meta.url));let source=await readFile(join(ticket,"\u{1f9ea}\uFE0Fdownload-focus-browser.mjs"),"utf8");
const changes=[
 ["ticket=path.dirname(fileURLToPath(import.meta.url))","ticket="+JSON.stringify(ticket)],
 ["await download.click();await page.evaluate(()=>globalThis.pendingDownloads[0]", "await page.keyboard.press(\u0027Enter\u0027);assert(await cancel.evaluate(e=>document.activeElement===e),\u0027keyboard retry focuses Cancel\u0027);await page.evaluate(()=>globalThis.pendingDownloads[0]"],
 ["assert.deepEqual(errors,[]);", "const other=page.getByRole(\u0027button\u0027,{name:\u0027Other action\u0027});await other.focus();await download.click();const pointerActive=await page.evaluate(()=>({tag:document.activeElement?.tagName,text:document.activeElement?.textContent}));const pointerKeptOther=await other.evaluate(e=>document.activeElement===e);await page.evaluate(()=>globalThis.pendingDownloads[4].resolve(new Response(null,{status:500})));await page.waitForFunction(()=>!document.querySelector(\u0027[aria-busy=true]\u0027));if(pointerKeptOther)assert(await other.evaluate(e=>document.activeElement===e),\u0027pointer-started request preserves another focused control\u0027);console.log(JSON.stringify({pointerKeptOther,pointerActive,afterPointer:await page.evaluate(()=>document.activeElement?.textContent)}));assert.deepEqual(errors,[]);"],
 ["if(isolatedHome)execFileSync(\u0027/bin/chmod\u0027,[\u0027-R\u0027,\u0027-P\u0027,\u0027-N\u0027,isolatedHome]);","if(isolatedHome)console.log(\u0027Firefox isolated home: \u0027+isolatedRoot);"]
];
console.log(JSON.stringify({engine,sourceSha256:createHash("sha256").update(source).digest("hex")}));
for(const [from,to] of changes){if(source.split(from).length!==2)throw Error("Probe adapter anchor changed: "+from);source=source.replace(from,to);}
process.env.NOTE_PREVIEW_ENGINE=engine;const dir=join(ticket,"\u{1f5d1}\uFE0Fgenerated");await mkdir(dir,{recursive:true});const file=join(dir,"download-focus-"+engine+"-"+process.pid+".mjs");await writeFile(file,source);
try { await import(pathToFileURL(file).href); } finally { await unlink(file).catch(()=>{}); }
