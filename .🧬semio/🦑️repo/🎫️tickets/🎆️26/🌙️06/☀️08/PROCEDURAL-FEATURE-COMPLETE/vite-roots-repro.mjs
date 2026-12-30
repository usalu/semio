import { mkdirSync, mkdtempSync, symlinkSync, writeFileSync, realpathSync } from "node:fs";
import { resolve, dirname, join } from "node:path";
import { build } from "vite";
const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated");
mkdirSync(generated,{recursive:true});
const dir=mkdtempSync(join(generated,"vite-path-")),real=join(dir,"real"),alias=join(dir,"alias");mkdirSync(real);symlinkSync(real,alias,"dir");
const write=(file,text)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text)};
for(const mode of ["alias","canonical"]){
 const base=mode==="alias"?alias:realpathSync(alias),site=join(base,"capture","site"),config=join(base,"capture",`vite-${mode}.config.mjs`),out=join(base,"out-"+mode);
 write(join(site,"index.html"),'<html><body><script type="module" src="./entry.js"></script></body></html>');
 write(join(site,"entry.js"),'document.body.textContent="captured";new Worker(new URL("./worker.js",import.meta.url),{type:"module"})');
 write(join(site,"worker.js"),'postMessage("worker")');
 write(config,`export default {root:${JSON.stringify(site)},build:{minify:false}};`);
 try { await build({configFile:config,configLoader:"native",logLevel:"silent",build:{outDir:out,emptyOutDir:true}});console.log(mode+": passed"); } catch(error) {console.log(mode+": "+String(error));}
}
