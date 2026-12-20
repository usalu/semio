import {createHash} from "node:crypto";
import {lstat,readFile,readdir,realpath} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";

const workspace=resolve(process.cwd()), keys=new Set(["--record","--cut","--overlay","--holder-pid","--origin"]), args=process.argv.slice(2), values={};
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const server="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/";
const files=[server+"📜️script.ts",server+"🟦️.ts",server+"🎚️config/🟦️.ts",server+"🌐️.html",server+"../🚀️browser-boot/🤖️generated/🟨️.js"];
try {
 for(let i=0;i<args.length;i+=2){const [key,value]=args.slice(i,i+2);if(!keys.has(key)||!value||Object.hasOwn(values,key))throw Error("Expected unique --record, --cut, --overlay, --holder-pid and --origin");values[key]=value;}
 if([...keys].some(key=>!values[key])||!/^[1-9][0-9]*$/u.test(values["--holder-pid"]))throw Error("All five explicit provenance inputs are required");
 const text=await readFile(values["--record"],"utf8"),lines=text.split(/\r?\n/u).filter(line=>line.includes("WGPU prepared source: "));
 const record=lines.length===1?JSON.parse(lines[0].slice(lines[0].indexOf("WGPU prepared source: ")+22)):JSON.parse(text);
 const schema=JSON.parse(await readFile(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧬️schema/wgpu-ready.json"),"utf8"));
 if(!new Ajv({strict:false}).validate(schema,record))throw Error("Invalid WGPU prepared source record");
 const cut=resolve(values["--cut"]),overlay=resolve(values["--overlay"]),pid=values["--holder-pid"],origin=new URL(values["--origin"]);
 if(!isAbsolute(record.sourceRoot)||resolve(record.sourceRoot)!==cut||!isAbsolute(record.renderer)||origin.origin!==origin.href.replace(/\/$/u,"")||!(["http:","https:"].includes(origin.protocol)))throw Error("Exact source root, renderer and service origin required");
 const owner=await import(pathToFileURL(join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href),base=resolve(owner.checkoutSnapshotBaseV1(workspace));
 if(dirname(cut)!==base||await realpath(cut)!==cut||overlay===cut||(await lstat(overlay)).isSymbolicLink()||!(await lstat(overlay)).isDirectory()||await realpath(overlay)!==overlay)throw Error("Exact distinct source cut and overlay directories required");
 const proof=await owner.requireCheckoutSnapshotRootV1(cut,workspace),rows=await owner.readCheckoutSnapshotRowsV1(cut);
 if(proof.digest!==record.sourceDigest)throw Error("Ready digest differs from the held cut");
 const holders=await readdir(join(base,".holders",basename(cut))).catch(()=>[]);if(!holders.some(name=>name===pid||name.startsWith(pid+"-")))throw Error("Matching cut holder required");process.kill(Number(pid),0);
 for(const name of [".snapshot.json",".snapshot.rows"])if(hash(await readFile(join(cut,name)))!==hash(await readFile(join(overlay,name))))throw Error("Overlay receipt differs: "+name);
 const checked=[];for(const raw of files){const path=relative(workspace,resolve(workspace,raw)).split(sep).join("/"),expected=rows.get(path);if(!expected)throw Error("Cut receipt lacks WGPU input: "+path);const source=hash(await readFile(join(cut,path))),copy=hash(await readFile(join(overlay,path)));if(source!==expected||copy!==expected)throw Error("Cut or overlay input differs: "+path);checked.push({path,sha256:expected});}
 const renderer=await realpath(record.renderer),names=Object.keys(record.files).sort();if(renderer!==resolve(record.renderer))throw Error("Canonical renderer directory required");
 const fetched=[];for(const name of names){const path=resolve(renderer,...name.split("/")),tail=relative(renderer,path);if(!tail||tail===".."||tail.startsWith(".."+sep)||isAbsolute(tail)||await realpath(path)!==path)throw Error("Renderer roster path escapes its publication");const local=hash(await readFile(path));if(local!==record.files[name])throw Error("Renderer bytes differ from ready record: "+name);const url=new URL("/renderer-modules/wgpu/"+name.split("/").map(encodeURIComponent).join("/"),origin),response=await fetch(url,{redirect:"error",signal:AbortSignal.timeout(30000)});if(!response.ok||hash(Buffer.from(await response.arrayBuffer()))!==local)throw Error("Served renderer differs from ready record: "+name);fetched.push({url:url.href,sha256:local});}
 const page=await fetch(origin,{redirect:"error",signal:AbortSignal.timeout(30000)});if(!page.ok||!(await page.text()).includes("/🚀️boot.js/🟨️.js"))throw Error("WGPU document and boot route required");
 const bootUrl=new URL("/🚀️boot.js/🟨️.js",origin),boot=await fetch(bootUrl,{redirect:"error",signal:AbortSignal.timeout(30000)}),bootHash=hash(await readFile(resolve(overlay,files.at(-1))));if(!boot.ok||hash(Buffer.from(await boot.arrayBuffer()))!==bootHash)throw Error("Served WGPU boot differs from overlay");
 process.kill(Number(pid),0);
 console.log(JSON.stringify({match:true,sourceRoot:cut,sourceDigest:proof.digest,holderPid:Number(pid),overlay,origin:origin.origin,renderer,checked,rendererResponses:fetched,boot:{url:bootUrl.href,sha256:bootHash}},null,2));
} catch(error){console.error(JSON.stringify({match:false,reason:String(error?.message??error)}));process.exitCode=1;}
