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
async function fit(label){
 const bounds=await page.locator("dialog[open]").last().evaluate(d=>[d.clientWidth,d.scrollWidth,d.getBoundingClientRect().right]);
 console.log(label,bounds);
 if(bounds[1]>bounds[0]+1||bounds[2]>390)throw Error(label+" overflow");
 await page.screenshot({path:join(process.env.T,"🗑️generated/shots",label+".png")});
}
try{
 await page.goto("http://127.0.0.1:"+server.address().port);
 await page.click("[data-action=export]");
 await page.selectOption("#target","layout");
 await page.click("#supporting summary");
 const name="onorm-media.onlv";
 await page.locator("#supportSource").setInputFiles({name,buffer:await readFile("formats/tests/"+name),mimeType:"application/xml"});
 await page.click("#graphicMatches summary");
 await fit("mobile-matching");
 await page.locator("#matchRows [data-destination]").first().click();
 await fit("mobile-assignment");
 await page.selectOption("#matchPosition","1");
 await page.click("#matchConfirm");
 await page.click("#matchApply");
 await page.waitForSelector("#graphicLinks summary");
 await fit("mobile-applied");
} catch(e){console.log(e.message,(await page.innerText("body")).slice(-700));process.exitCode=1}
finally{await browser.close();server.close()}
