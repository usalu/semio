/** \u{1f30d}\uFE0F Run the existing controlled chooser probe in one additional browser engine. */
import { readFile, writeFile, mkdir, unlink, mkdtemp, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createHash } from "node:crypto";
const engine=process.argv[2];
if(!["firefox","webkit"].includes(engine)) throw Error("Choose firefox or webkit");
const ticket=dirname(fileURLToPath(import.meta.url));
const original=await readFile(join(ticket,"\u{1f9ea}\uFE0Fchooser-browser.mjs"),"utf8");
const imports="import { chromium } from \"playwright\";";
const launch="browser=await chromium.launch({headless:true,args:[\"--disable-dev-shm-usage\"]})";
const anchor="path.dirname(fileURLToPath(import.meta.url))";
for(const part of [imports,launch,anchor]) if(original.split(part).length!==2) throw Error("Controlled probe adapter anchor changed: "+part);
const adapted=original.replace(imports,"import { "+engine+" } from \"playwright\";").replace(launch,"browser=await "+engine+".launch({headless:true})").replace(anchor,JSON.stringify(ticket));
const dir=join(ticket,"\u{1f5d1}\uFE0Fgenerated"); await mkdir(dir,{recursive:true});
const file=join(dir,"chooser-"+engine+"-"+process.pid+".mjs");
console.log(JSON.stringify({engine,sourceSha256:createHash("sha256").update(original).digest("hex")}));
await writeFile(file,adapted);
const isolatedRoot = engine === "firefox" && process.platform === "darwin" ? await mkdtemp(join(dir,"chooser-firefox-")) : undefined;
const oldHome=process.env.CFFIXED_USER_HOME;
if(isolatedRoot){const home=join(isolatedRoot,"home");await mkdir(home);process.env.CFFIXED_USER_HOME=home;console.log("Firefox isolated home: "+isolatedRoot);}
try { await import(pathToFileURL(file).href); } finally {
  await unlink(file).catch(()=>{});
  if(oldHome===undefined)delete process.env.CFFIXED_USER_HOME;else process.env.CFFIXED_USER_HOME=oldHome;
  if(isolatedRoot)try{await rm(isolatedRoot,{recursive:true,force:true});}catch(error){console.error("Isolated Firefox home cleanup failed: "+isolatedRoot+" "+error);process.exitCode=1;}
}
