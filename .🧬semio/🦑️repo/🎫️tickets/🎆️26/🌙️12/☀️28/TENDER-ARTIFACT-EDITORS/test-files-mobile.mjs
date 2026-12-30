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
 await page.click("[data-action=projectfiles]");
 await page.selectOption("#graphicPosition","1");
 const png=Buffer.from((await readFile("formats/tests/onorm-media.onlv","utf8")).match(/iVBOR[A-Za-z0-9+\/=]+/)[0],"base64");
 await page.locator("#supportAdd").setInputFiles([{name:"window.png",mimeType:"image/png",buffer:png},{name:"private.txt",mimeType:"text/plain",buffer:Buffer.from("Text")}]);
 await page.click("#saveSet");
 await page.waitForSelector("#reviewSet");
 await fit("mobile-set-saved");
 await page.check("#confirmProjectPackage");
 const [download]=await Promise.all([page.waitForEvent("download"),page.click("#projectPackage")]);
 const buffer=await readFile(await download.path());
 await page.locator("#file").setInputFiles({name:"copy.tender.zip",mimeType:"application/zip",buffer});
 await page.check("#retainFiles");
 await page.click("#portableContents >> xpath=../summary");
 await fit("mobile-package");
 await page.click("[data-action=separate]");
 await page.click("[data-action=export]");
 await page.selectOption("#target","layout");
 await page.click("#supporting summary");
 await page.click("#reviewSet");
 await page.waitForSelector("#setReview input:enabled");
 await page.click("#allFiles");
 await fit("mobile-files-review");
 await page.click("#applySet");
 await page.waitForSelector("#graphicLinks summary");
 await fit("mobile-files-export");
} catch(e){console.log(e.message,(await page.innerText("body")).slice(-700));process.exitCode=1}
finally{await browser.close();server.close()}
