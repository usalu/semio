import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {join,resolve} from "node:path";
import {strict as assert} from "node:assert";
const fixture=JSON.parse(readFileSync(new URL("./graph-navigation.json",import.meta.url),"utf8"));
const root="/Users/ueli/Documents/jack.semio-tech.com",manifest=JSON.parse(readFileSync(join(root,"semio-site.json"),"utf8"));
const hosted = process.argv.includes("--hosted") ? "https://jack.semio-tech.com" : null;
assert.equal(manifest.site,hosted ? "605681ad7aeaa06e" : fixture.site);
const source=process.argv.includes("--source")?resolve("🏢️semio-tech/🔣️jack"):null;
const overrides=new Set(["index.html","app.js","query-examples.js","style.css"]);
const server=hosted ? null : Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){
 const path=decodeURIComponent(new URL(request.url).pathname),name=path==="/try/"?"index.html":path.startsWith("/try/")?path.slice(5):"";
 if(!name||name.includes("..")||name.includes("/")||name.includes("\\\\"))return new Response("",{status:404});
 const file=source&&overrides.has(name)?join(source,name):join(root,"try",name);
 const mime=name.endsWith(".js")?"text/javascript":name.endsWith(".css")?"text/css":name.endsWith(".wasm")?"application/wasm":"text/html";
 return new Response(Bun.file(file),{headers:{"Content-Type":mime,"Cache-Control":"no-store"}});
}});
const require=createRequire(process.cwd()+"/package.json"),{chromium}=require("playwright"),browser=await chromium.launch({headless:true});
try{
 const page=await browser.newPage({locale:"en-US"}),errors:string[]=[];page.on("pageerror",error=>errors.push(error.message));
 await page.addInitScript(()=>localStorage.setItem("jack.try.language","en"));
 if (hosted) {
  const response = await page.context().request.get(hosted + "/semio-site.json", { timeout:15000 });
  assert.equal(response.status(),200);
  assert.deepEqual(await response.json(),manifest);
 }
 await page.goto((hosted ?? "http://127.0.0.1:"+server!.port)+"/try/",{waitUntil:"domcontentloaded",timeout:30000});
 await page.locator("#run:enabled").waitFor({timeout:30000});
 await page.locator("#query").fill(fixture.query);
 await page.locator("#run").click();
 const action=page.getByRole("button",{name:fixture.action,exact:true});
 await action.waitFor({timeout:30000});await action.focus();await action.press("Enter");
 const target=page.locator('[data-graph-id="'+fixture.graphId+'"]');
 assert.equal(await target.getAttribute("aria-current"),"true");
 assert.equal(await target.evaluate((el:Element)=>document.activeElement===el),true,"keyboard graph navigation must move focus to the selected node");
 await page.locator("#query").fill(fixture.edgeQuery);await page.locator("#run").click();
 const edgeAction=page.getByRole("button",{name:fixture.edgeAction,exact:true});
 await edgeAction.waitFor({timeout:30000});await edgeAction.focus();await edgeAction.press("Space");
 const edge=page.locator('[data-graph-id="'+fixture.edgeId+'"]');
 assert.equal(await edge.getAttribute("aria-current"),"true");
 assert.equal(await edge.evaluate((el:Element)=>document.activeElement===el),true,"keyboard graph navigation must move focus to the selected edge");
 assert.deepEqual(errors,[]);
 console.log("keyboard node and edge change-to-graph navigation passed");
}finally{await browser.close();server?.stop()}
