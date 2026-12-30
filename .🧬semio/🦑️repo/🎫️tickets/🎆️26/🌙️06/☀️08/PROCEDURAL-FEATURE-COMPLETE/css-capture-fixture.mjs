import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {build} from "vite";
import {writeSiteInput,readSiteInput} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📥️input/🟦️.ts";
import {prepareCapturedCssV1,verifyCapturedCssV1} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📥️input/🎨️css/🟦️.ts";

const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated/css-proof");
const put=(base,p,text)=>{const file=join(base,p);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const hash=s=>createHash("sha256").update(s).digest("hex");
const files=p=>readdirSync(p,{withFileTypes:true}).flatMap(e=>e.isDirectory()?files(join(p,e.name)):[join(p,e.name)]);
try{
 const fixture=JSON.parse(readFileSync("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📥️input/🧪️tests/🔣️css-roots.json","utf8"));
 const live=join(root,"live"),capture=join(root,"capture"),folder=join(root,"input"),product="🏢️semio-tech/app",entry=product+"/index.html",script=product+"/main.js",style=product+"/style.css",theme=product+"/theme.css",icon=product+"/icon.svg",second=product+"/second.css",assets=product+"/public",asset=assets+"/x.txt";
 const renderer="framework/renderer/style.css",part="framework/renderer/elements/unimported.tsx";
 const contents={[entry]:'<html><body><script type="module" src="./main.js"></script></body></html>',[script]:'import "./style.css";', [style]:'@import "tailwindcss" source(none);\n@import url("./theme.css");\n@import "./second.css";\n@import "../../framework/renderer/style.css";\n@source "pages";\n@source inline("underline");\n',[theme]:`:root{--css-fixture:${fixture.importMarker};background:url("./icon.svg")}`,[icon]:'<svg xmlns="http://www.w3.org/2000/svg"><title>capture-icon</title></svg>',[second]:'body{--second-import:direct-capture}',[renderer]:'@source "./elements";\n',[part]:'<div class="text-violet-600"/>',[asset]:"asset"};
 for(const [p,text] of Object.entries(contents)){put(capture,p,text);put(live,p,text);}
 put(capture,product+"/pages/not-imported.tsx",`<div className="${fixture.capturedClass}"/>`);
 put(capture,product+"/pages/.hidden.tsx",'<div className="text-rose-700"/>');
 put(capture,product+"/pages/example.txt",'text-cyan-700');put(capture,product+"/pages/example.bin",'text-amber-700');put(capture,product+"/pages/example.xyz",'text-sky-700');
 put(live,product+"/pages/not-imported.tsx",`<div className="${fixture.liveClass}"/>`);
 const links=[];try{symlinkSync(join(live,product,"pages"),join(capture,product,"pages/node_modules"),"junction");links.push("node_modules");}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;}
 try{symlinkSync(join(live,product,"pages/not-imported.tsx"),join(capture,product,"pages/link.tsx"),"file");links.push("link.tsx");}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;}
 try{symlinkSync(join(live,product,"pages/not-imported.tsx"),join(capture,product,"pages/link with space.tsx"),"file");links.push("link with space.tsx");}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;}
 try{symlinkSync("not-imported.tsx",join(capture,product,"pages/internal.tsx"),"file");}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;}
 const linkRows=new Map();for(const name of [...links,"internal.tsx"]){const path=join(capture,product,"pages",name);try{linkRows.set(product+"/pages/"+name,readlinkSync(path));}catch{}}
 const rows=new Map(Object.entries(contents).map(([p,text])=>[p,hash(text)]));for(const p of ["not-imported.tsx",".hidden.tsx","example.txt","example.bin","example.xyz"]){const name=product+"/pages/"+p;rows.set(name,hash(readFileSync(join(capture,name))));}
 if(links.includes("node_modules")){const ancestorStyle=product+"/ancestor.css",text='@source "./pages/node_modules/nested";';put(capture,ancestorStyle,text);rows.set(ancestorStyle,hash(text));let refused=false;try{await prepareCapturedCssV1({capture,folder:join(root,"ancestor"),entries:[ancestorStyle],rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});}catch(error){refused=String(error).includes("CSS scan crosses a link");}if(!refused)throw Error("Scan through an ancestor link was accepted");rmSync(join(capture,ancestorStyle));rows.delete(ancestorStyle);}
 for(let i=0;i<70;i++){const name=product+"/pages/extra-"+i+".txt",text="fixture "+i;put(capture,name,text);rows.set(name,hash(text));}
 const input=writeSiteInput({live,capture,folder,entry,assets,sourceRows:rows});readSiteInput(folder,capture,rows);
 if(input.files.some(row=>row.path.endsWith("not-imported.tsx")))throw Error("Fixture must scan beyond its frozen closure");
 const progress=[];const prepared=await prepareCapturedCssV1({capture,folder:join(root,"css"),entries:input.files.filter(row=>row.path.endsWith(".css")).map(row=>row.path),rows,links:linkRows,signal:new AbortController().signal,onProgress:row=>progress.push(row)});if(progress.length<3)throw Error("Chunk progress missing");
 const cancelled=new AbortController();let cancelledResult=false;try{await prepareCapturedCssV1({capture,folder:join(root,"cancelled"),entries:[style],rows,links:linkRows,signal:cancelled.signal,onProgress:()=>cancelled.abort()});}catch{cancelledResult=true;}if(!cancelledResult)throw Error("Cancellation was ignored");
 const config=join(capture,product,"vite.config.mjs"),cssPlugin=pathToFileURL(resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📥️input/🎨️css/🟦️.ts")).href,patchPlugin=pathToFileURL(resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts")).href,ownedPlugin=pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧷️owned-source-vite-plugin/🟦️.ts")).href;
 writeFileSync(config,`import tailwind from "@tailwindcss/vite";import {capturedCssVitePluginV1} from ${JSON.stringify(cssPlugin)};import {patchedSourceVitePlugin} from ${JSON.stringify(patchPlugin)};import {ownedSourceVitePlugins} from ${JSON.stringify(ownedPlugin)};export default {root:${JSON.stringify(join(capture,product))},plugins:[capturedCssVitePluginV1(${JSON.stringify(prepared.mapping)},${JSON.stringify(prepared.capture)}),patchedSourceVitePlugin(${JSON.stringify(capture)},${JSON.stringify(folder)}),...ownedSourceVitePlugins(${JSON.stringify(live)},${JSON.stringify(capture)}),tailwind()]};`);
 const out=join(root,"out");await build({configFile:config,configLoader:"native",logLevel:"silent",build:{minify:false,outDir:out,emptyOutDir:true}});
 const css=files(out).filter(p=>p.endsWith(".css")).map(p=>readFileSync(p,"utf8")).join("\n");
 console.log("Tailwind explicit directory includes hidden file:",css.includes("text-rose-700"));
 console.log("Tailwind directory includes txt/bin/xyz:",["text-cyan-700","text-amber-700","text-sky-700"].map(x=>css.includes(x)));
 for(const text of [fixture.capturedClass,fixture.inlineClass,fixture.importMarker,"direct-capture","text-violet-600","capture-icon"])if(!css.includes(text))throw Error(`Missing ${text}`);
 if(css.includes(fixture.liveClass))throw Error("Live source entered the Tailwind scan");
 await verifyCapturedCssV1(prepared,{rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});
 const unprepared=product+"/unprepared.css";put(capture,unprepared,"body{color:red}");put(folder,script,contents[script]+'\nimport "./unprepared.css";');let refusedUnprepared=false;try{await build({configFile:config,configLoader:"native",logLevel:"silent",build:{minify:false,outDir:out,emptyOutDir:true}});}catch(error){refusedUnprepared=String(error).includes("Captured stylesheet was not prepared");}if(!refusedUnprepared)throw Error("Unprepared stylesheet was accepted");put(folder,script,contents[script]);rmSync(join(capture,unprepared));
 try{const ambiguous=join(capture,product,"pages/escape[1].tsx");symlinkSync(join(live,product,"pages/not-imported.tsx"),ambiguous,"file");let refused=false;try{await verifyCapturedCssV1(prepared,{rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});}catch{refused=true;}rmSync(ambiguous);if(!refused)throw Error("Ambiguous link was accepted");}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;}
 const generated=Object.values(prepared.mapping)[0],original=readFileSync(generated,"utf8");writeFileSync(generated,original+"\n/* forged */");let corrupted=false;try{await verifyCapturedCssV1(prepared,{rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});}catch{corrupted=true;}if(!corrupted)throw Error("Changed prepared CSS was accepted");writeFileSync(generated,original);
 put(capture,product+"/pages/unlisted.tsx",'text-emerald-500');let refused=false;try{await verifyCapturedCssV1(prepared,{rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});}catch{refused=true;}if(!refused)throw Error("Unlisted scan file was accepted");
 rmSync(join(capture,product,"pages/unlisted.tsx"));put(capture,product+"/pages/not-imported.tsx",'text-emerald-500');refused=false;try{await verifyCapturedCssV1(prepared,{rows,links:linkRows,signal:new AbortController().signal,onProgress:()=>{}});}catch{refused=true;}if(!refused)throw Error("Changed scan file was accepted");
 console.log("Tailwind emitted held-only class and imported held CSS outside the frozen closure");
}finally{rmSync(root,{recursive:true,force:true});}
