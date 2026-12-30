import {createRequire} from "node:module";
import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join} from "node:path";
const {chromium}=createRequire(process.cwd()+"/app.ts")("playwright");
const server=createServer(async(req,res)=>{
 const file=basename(req.url)||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 try{res.end(await readFile(join(process.env.SITE||join(process.env.ROOT,"../tender.semio-tech.com"),file)))}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const browser=await chromium.launch({channel:"chrome"});
const page=await browser.newPage({locale:"en-GB",viewport:{width:390,height:844},isMobile:true,hasTouch:true});
page.on("pageerror",console.error);
page.setDefaultTimeout(7000);
try{
 await page.goto("http://127.0.0.1:"+server.address().port);
 await page.waitForSelector("[data-action=import]");
 const file="formats/tests/gaeb-media.x83", original=await readFile(file);
 await page.locator("#file").setInputFiles(file);
 await page.click("#inspectTerms");
 await page.waitForSelector("#sourceBook");
 await page.fill("#sourceFind","Qty");
 await page.locator("#sourceClose").press("Escape");
 await page.waitForSelector("#sourceTerms",{state:"detached"});
 await page.check("#retain");
 await page.click("[data-action=separate]");
 await page.waitForSelector("dialog",{state:"hidden"});
 await page.click("[data-action=settings]"); await page.click("dialog [data-action=history]");
 await page.click("[data-action^=termsfile-]");
 await page.waitForSelector("#sourceBook");
 const [download]=await Promise.all([page.waitForEvent("download"),page.click("#sourceOriginal")]);
 if(!(await readFile(await download.path())).equals(original))throw Error("Changed source");
 console.log(await page.innerText("#sourceName"),original.length);
}finally{await browser.close();server.close()}
