import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {JSDOM} from "jsdom";

const root="/Users/ueli/Documents/jack.semio-tech.com",source="🏢️semio-tech/🔣️jack/app.js";
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const [manifestBytes,appBytes,sourceBytes,indexBytes]=await Promise.all([root+"/semio-site.json",root+"/try/app.js",source,root+"/try/index.html"].map(path=>readFile(path)));
const manifest=JSON.parse(manifestBytes.toString()),app=manifest.files.find((row:any)=>row.path==="try/app.js"),index=manifest.files.find((row:any)=>row.path==="try/index.html");
assert.equal(manifest.site,"605681ad7aeaa06e");assert.equal(hash(appBytes),app.sha256);assert.equal(hash(indexBytes),index.sha256);assert(appBytes.equals(sourceBytes));
const text="A".repeat(2048)+"B".repeat(2048)+"C".repeat(40);
const result={results:[{columns:["long text"],rows:[[text]],truncated:false}],changes:[]};
const dom=new JSDOM(indexBytes.toString(),{url:"https://jack.example/try/"}),view=dom.window;
(globalThis as any).document=view.document;Object.defineProperty(globalThis,"navigator",{value:view.navigator,configurable:true});
(globalThis as any).Worker=class{
 onmessage:any;
 constructor(){queueMicrotask(()=>this.onmessage({data:{type:"ready"}}))}
 postMessage(message:any){if(message.id)queueMicrotask(()=>this.onmessage({data:{id:message.id,result:message.method==="jack/runQuery"?result:null}}))}
 terminate(){}
};
const settle=()=>new Promise(resolve=>setTimeout(resolve,10)),get=(id:string)=>view.document.getElementById(id)!;
try{
 await import(pathToFileURL(root+"/try/app.js").href);await settle();
 get("run").click();await settle();
 const before=view.document.querySelector("#results td details") as HTMLDetailsElement;assert(before);before.open=true;before.dispatchEvent(new view.Event("toggle"));
 const page=before.querySelector("pre")!,next=before.querySelector("[data-result-value-next]") as HTMLButtonElement;assert.equal(page.textContent,"A".repeat(2048));next.click();assert.equal(page.textContent,"B".repeat(2048));assert(before.open);
 const selector=get("language") as HTMLSelectElement;selector.value="de";selector.dispatchEvent(new view.Event("change"));await settle();
 const after=view.document.querySelector("#results td details") as HTMLDetailsElement;assert(after);assert.notEqual(after,before);assert.equal(after.open,false);assert.equal(after.querySelector("pre"),null);
 after.open=true;after.dispatchEvent(new view.Event("toggle"));assert.equal(after.querySelector("pre")!.textContent,"A".repeat(2048));
 console.log(JSON.stringify({site:manifest.site,appSha256:app.sha256,sourceSha256:hash(sourceBytes),before:{open:true,leading:"B",offset:2048},after:{open:false,reopenedLeading:"A",offset:0},classification:"language-switch-loses-result-disclosure-position",worker:"double"}));
}finally{view.close()}
