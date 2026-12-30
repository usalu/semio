import assert from "node:assert/strict";
import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {chromium,firefox,webkit} from "playwright";

const directory=process.argv[2];
const scope="/tender.semio-tech.com/";
const types={webmanifest:"application/manifest+json",html:"text/html",js:"text/javascript",svg:"image/svg+xml",json:"application/json",css:"text/css",txt:"text/plain"};
const server=createServer(async(req,res)=>{
  try{
    const path=new URL(req.url,"http://localhost").pathname;
    const file=path.slice(scope.length)||"index.html";
    const type=types[file.split(".").at(-1)];
    if(!path.startsWith(scope)||file.includes("/")||!type)throw Error();
    const body=await readFile(join(directory,file));
    res.writeHead(200,{"Content-Type":type}).end(body);
  }catch{res.writeHead(404).end()}
});
await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
try{
  const origin="http://127.0.0.1:"+server.address().port;
  const url=origin+scope;
  const browser=await chromium.launch({channel:"chrome"});
  try {
    const root=await browser.newBrowserCDPSession();
    const {targetId}=await root.send("Target.createTarget",{url:"about:blank"});
    const {sessionId}=await root.send("Target.attachToTarget",{targetId});
    let id=0;
    const pending=new Map();
    root.on("Target.receivedMessageFromTarget",e=>{
      if(e.sessionId!==sessionId)return;
      const {id,result,error}=JSON.parse(e.message);
      if(!pending.has(id))return;
      const {resolve,reject}=pending.get(id);
      pending.delete(id);
      if(error)reject(new Error(error.message));else resolve(result);
    });
    function send(method,params={}){
      return new Promise((resolve,reject)=>{
        pending.set(++id,{resolve,reject});
        root.send("Target.sendMessageToTarget",{sessionId,message:JSON.stringify({id,method,params})}).catch(reject);
      });
    }
    await send("Page.enable");
    await send("Page.navigate",{url});
    for(let i=0;i<100;i++){
      if((await send("Runtime.evaluate",{expression:"!!navigator.serviceWorker?.controller"})).result.value)break;
      await new Promise(resolve=>setTimeout(resolve,100));
    }
    const manifest=await send("Page.getAppManifest");
    assert.deepEqual(manifest.errors,[]);
    const check=await send("Page.getInstallabilityErrors");
    console.log(check);
    assert.deepEqual(check.installabilityErrors,[]);
    assert.ok((await send("Page.getManifestIcons")).primaryIcon);
    console.log("Chrome",browser.version(),"installability passed");
  } finally {await browser.close()}
}finally{server.close()}
