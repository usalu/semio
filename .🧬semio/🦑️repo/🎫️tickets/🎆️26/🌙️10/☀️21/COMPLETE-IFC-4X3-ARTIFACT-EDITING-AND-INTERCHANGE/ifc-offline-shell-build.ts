/** 🛠️ Builds a guarded offline-shell prototype in the ticket scratch area. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const build=join(directory,"build.ts"),loader=join(directory,"loader.ts"),app=join(directory,"app.ts"),html=join(directory,"index.html");
const worker=join(directory,"offline-shell-worker.ts"),policy=join(directory,"offline-shell-policy.ts");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
function replace(source:string,before:string,after:string){
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,after);
}

const owner=readFileSync(build,"utf8"),currentLoader=readFileSync(loader,"utf8");
assert.equal(digest(owner),"fbcffe34285ffc66bf542228d7c9271cfbd3230b01975bb707c8d3e49e015bcd");
assert.equal(digest(currentLoader),"8a8689b4611a3bd34af94e9d0b5b0705ebfaf047264db41d8921ed5ff1cddb37");
assert.ok(!existsSync(worker)&&!existsSync(policy));

const before="    editor.activateIfcEditor();";
const loaderSource=replace(currentLoader,before,before+`
    if(isSecureContext&&"serviceWorker" in navigator){
      const worker=new URL("./offline.js",import.meta.url);
      void navigator.serviceWorker.register(worker,{updateViaCache:"none"}).catch(()=>{});
    }`);
const appBody=readFileSync(app,"utf8");
assert.equal(digest(appBody),"354025876cf5c3c754c7c04d5fdea12689ec5ea50060ac12cd38074cfe6b3b0e");
const appSource=replace(appBody,'  const response = await fetch("./wall.ifc", { signal: control.signal });',`  const sample=new URL("./wall.ifc",import.meta.url);
  const version=document.documentElement.dataset.ifcSampleVersion;
  if(version)sample.searchParams.set("v",version);
  const response = await fetch(sample, { signal: control.signal });`);
const emit="for(const name of assets.keys())";
const buildWithSample=replace(owner,`+workerVersion+'">'`,`+workerVersion+'" data-ifc-sample-version="'+version(example)+'">'`);
const buildSource=replace(buildWithSample,emit,`const shellVersions=new Map([
  ["loader.js",version(loader)],
  ["app.js",version(script)],
  ["edition-worker.js",workerVersion],
  ["wall.ifc",version(example)],
]);
const shell=[...assets].filter(([path])=>path==="index.html"||path==="wall.ifc"||path.endsWith(".js"))
  .map(([path,data])=>({path,sha256:createHash("sha256").update(data).digest("hex"),bytes:data.length,version:shellVersions.get(path)}))
  .sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
const offlineVersion=createHash("sha256").update(JSON.stringify(shell)).digest("hex");
const offline=await bundle("offline-shell-worker.ts","offline.js");
const offlineHeader=["const IFC_OFFLINE_ASSETS="+JSON.stringify(shell)+";","const IFC_OFFLINE_VERSION="+JSON.stringify(offlineVersion)+";",""].join(String.fromCharCode(10));
assets.set("offline.js",Buffer.concat([Buffer.from(offlineHeader),offline]));
`+emit);

const files=[
  [build,owner,buildSource],
  [loader,currentLoader,loaderSource],
  [app,appBody,appSource],
  [worker,null,readFileSync(new URL("./ifc-offline-shell-worker.ts",import.meta.url),"utf8")],
  [policy,null,readFileSync(new URL("./ifc-offline-shell-policy.ts",import.meta.url),"utf8")],
] as const;
assert.equal(digest(files[3][2]),"158ae0481289e08b69e6515e8f5d8aae50cdb01aca45404ee5ea60c65799dabe");
assert.equal(digest(files[4][2]),"539bb8cc535bf4bd9baaba4feef7fb08ce1581cd8eb45d8b97159d5a35e5a6f1");
export const updates=new Map(files.map(([file,,body])=>[file,body]));
export const plan=files.map(([file,before,after])=>({file:relative(process.cwd(),file).replaceAll("\\","/"),before:before===null?null:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}));
export const offlineBuild={app,html,build,updates,plan};
if(import.meta.main)await standaloneReleaseCommand({...offlineBuild,scope:"ifc-standalone-offline-shell-proof",planFile:"ifc-standalone-r9996-plan.json"});
