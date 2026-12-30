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
  for(const name of process.argv.slice(3)){
    const browser=await ({chromium,firefox,webkit})[name].launch(name==="chromium"?{channel:"chrome"}:{});
    try{
      const ctx=await browser.newContext({locale:"de-CH"});
      const page=await ctx.newPage();
      const errors=[];
      page.on("pageerror",error=>errors.push(error.message));
      page.setDefaultTimeout(15000);
      await page.goto(url);
      await page.waitForFunction(()=>navigator.serviceWorker.controller);
      const installed=await page.evaluate(async()=>{
        const registration=await navigator.serviceWorker.ready;
        const files=await (await caches.open((await caches.keys())[0])).keys();
        return {scope:registration.scope,files:files.map(r=>r.url)};
      });
      assert.equal(installed.scope,url);
      assert.equal(installed.files.length,14);
      assert.ok(installed.files.every(file=>file.startsWith(url)));
      await ctx.setOffline(true);
      for(const editor of ["tendering","gaeb","onorm","sia"]){
        await page.goto(url+"?editor="+editor);
        assert.equal(await page.locator("#format").inputValue(),editor);
      }
      assert.deepEqual(errors,[]);
      console.log(name,browser.version(),"offline subpath and four editors passed");
    }finally{await browser.close()}
  }
}finally{server.close()}

