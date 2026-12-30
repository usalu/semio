import { mkdirSync, mkdtempSync, writeFileSync, readdirSync, readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { build } from "vite";
const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"vite-empty-"));
writeFileSync(join(root,"index.html"),'<script type="module" src="./entry.js"></script>');
writeFileSync(join(root,"entry.js"),'globalThis.load=__EMPTY__ ? () => Promise.reject(new Error("unavailable")) : () => import("./missing-editor.js");');
let requests=0;
try { await build({root,configFile:false,logLevel:"silent",define:{__EMPTY__:"true"},plugins:[{name:"detect-editor",resolveId(id){if(id.includes("missing-editor")){requests++;throw Error("editor resolved")}return null;}}],build:{minify:false,outDir:join(root,"out")}});const js=readdirSync(join(root,"out/assets")).map(x=>readFileSync(join(root,"out/assets",x),"utf8")).join("\n");console.log(JSON.stringify({ok:true,requests,containsEditor:js.includes("missing-editor")}));} catch(error){console.log(JSON.stringify({ok:false,requests,error:String(error)}));}
