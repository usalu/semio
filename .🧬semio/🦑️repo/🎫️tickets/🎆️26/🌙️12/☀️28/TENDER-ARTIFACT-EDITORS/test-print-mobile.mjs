import {createRequire} from "node:module";
import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join} from "node:path";
const {chromium}=createRequire(process.cwd()+"/app.ts")("playwright");
const server=createServer(async(req,res)=>{
 const file=basename(req.url)||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 try{res.end(await readFile(join(process.env.ROOT,"../tender.semio-tech.com",file)))}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const browser=await chromium.launch({channel:"chrome"});
const page=await browser.newPage({locale:"en-GB",viewport:{width:390,height:844},isMobile:true,hasTouch:true});
page.on("pageerror",console.error);
page.setDefaultTimeout(7000);
async function fit(label){
 const bounds=await page.locator("dialog[open]").last().evaluate(d=>[d.clientWidth,d.scrollWidth,d.getBoundingClientRect().right]);
 console.log(label,bounds);
 if(bounds[1]>bounds[0]+1||bounds[2]>390)throw Error(label+" overflow");
 await page.screenshot({path:join(process.env.T,"🗑️generated/shots",label+".png")});
}
try{
 await page.goto("http://127.0.0.1:"+server.address().port);
 for(const target of ["layout","pdf"]){
 await page.click("[data-action=export]");
 await page.selectOption("#target",target);
 await page.click("#supporting summary");
 await page.selectOption("#graphicPosition","1");
 await page.locator("#supportAdd").setInputFiles({name:"detail.png",mimeType:"image/png",buffer:Buffer.from((await readFile("formats/tests/onorm-media.onlv","utf8")).match(/iVBOR[A-Za-z0-9+\/=]+/)[0],"base64")});
 await page.waitForSelector("#graphicLinks summary");
 await page.click("#proof summary");
 await page.locator("#proof .sheet").press("End");
 await page.locator("#proof svg image").waitFor();
 await page.locator("#proof svg").scrollIntoViewIfNeeded();
 await fit("mobile-"+target);
 await page.selectOption("#proofZoom","200");
 await fit("mobile-"+target+"-zoom");
 await page.click("[data-action=close]");
 }
} catch(e){console.log(e.message,(await page.innerText("dialog[open]")).slice(0,600));process.exitCode=1}
finally{await browser.close();server.close()}
