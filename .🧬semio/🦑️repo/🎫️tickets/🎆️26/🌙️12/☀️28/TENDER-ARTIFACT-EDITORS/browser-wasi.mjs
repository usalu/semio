import { createServer } from "node:http";
import { createReadStream, existsSync, readdirSync } from "node:fs";
import { join, basename } from "node:path";
import { chromium } from "playwright";
import assert from "node:assert/strict";

export async function browserProbe(root,folder,probe,expected) {
  const script=probe.replace(/^import .* from "node:.*";$/gm,"")
    .replace("pathToFileURL(process.argv[1])",'new URL("./tender.js",location.href)')
    .replace(/const compileCore = [\s\S]*?\n};/,'const compileCore = name => WebAssembly.compileStreaming(fetch(new URL(name,moduleUrl)));')
    .replace("process.hrtime.bigint()/1000n","BigInt(Math.floor(performance.now()*1000))")
    .replace('process.stdout.write(Buffer.from(bytes).toString("base64"));','export { bytes };');
  const shim=join(root,"node_modules/@bytecodealliance/preview2-shim/dist");
  const imports=Object.fromEntries(readdirSync(join(shim,"browser"))
    .filter(file=>file.endsWith(".js"))
    .map(file=>["@bytecodealliance/preview2-shim/"+file.slice(0,-3),"/vendor/browser/"+file]));
  const server=createServer((req,res)=>{
    const path=decodeURIComponent(new URL(req.url,"http://localhost").pathname);
    if(path==="/")return res.writeHead(200,{"Content-Type":"text/html"}).end(
      '<!doctype html><link rel="icon" href="data:,"><script type="importmap">'+JSON.stringify({imports})+'</script>');
    if(path==="/probe.js")return res.writeHead(200,{"Content-Type":"text/javascript"}).end(script);
    const vendor=/^\/vendor\/(browser|common)\/[a-z\-/.]+$/.test(path)&&!path.includes("..");
    const file=vendor?join(shim,path.slice(8)):join(folder,basename(path));
    if(!/\.(wasm|js)$/.test(file)||!existsSync(file))return res.writeHead(404).end();
    res.setHeader("Content-Type",file.endsWith(".wasm")?"application/wasm":"text/javascript");
    createReadStream(file).on("error",()=>res.destroy()).pipe(res);
  });
  const browser=await chromium.launch({channel:process.env.CHROME_CHANNEL||"chrome"});
  try {
    await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
    const page=await browser.newPage();
    page.on("console",msg=>console.log("Chrome",msg.text()));
    page.on("response",response=>{if(response.status()>=400)console.error(response.url())});
    await page.goto("http://127.0.0.1:"+server.address().port);
    const bytes=await page.evaluate(async()=>{
      const {bytes}=await import("/probe.js");
      return bytes.toBase64();
    });
    assert.equal(bytes,expected);
    console.log("Browser and Node guest descriptors agree",browser.version());
  } finally {await browser.close();server.close()}
}
