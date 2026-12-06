/** 🔍 Probe the installed authorizer's dependency and Source roster from the authentic sealed checkout. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {existsSync} from "node:fs";

const [root,source] = process.argv.slice(2);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const build=library+"/🏗️build";
const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1}=await import(pathToFileURL(join(source,library,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts")).href);
const launcher=JSON.parse(await Bun.file(join(source,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")).text());
for(const entry of [launcher.implementation.entries.build.script,build+"/⌨️command/⚙️runtime/🟦️.ts",build+"/📜️script.ts",build+"/⌨️command/📦️dependencies/🟦️.ts",build+"/⌨️command/🏃️task/🟦️.ts"]){
 try{
   const capture=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(20000),{installed:true});
   const bytes=nxAuthorizerCapturedBytesV1(capture);
   const packages=new Set();
   for(const imports of nxAuthorizerCapturedImportsV1(root,capture).values())for(const name of Object.keys(imports)){
    if(!name.startsWith(".")&&!name.startsWith("/")&&!name.includes(":")&&!name.startsWith("@semio-tech/")) packages.add(name.split("/").slice(0,name.startsWith("@")?2:1).join("/"));
   }
   console.log(JSON.stringify({entry,packages:[...packages].sort()}));
   console.log(JSON.stringify({entry, files:bytes.size, absent:[...bytes.keys()].filter(name=>!name.startsWith("node_modules/")&&!existsSync(join(source,name))).slice(0,20)}));
 }catch(e){console.error(entry,e);process.exitCode=1;break}
}
