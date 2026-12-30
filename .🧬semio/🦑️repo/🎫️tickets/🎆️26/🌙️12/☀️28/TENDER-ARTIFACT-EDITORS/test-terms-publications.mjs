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
 await page.click("[data-action=import]");
 for(const path of ["🧪️tests/source-terms.x84","🧪️tests/source-terms.onlv",...["e1s","crbx"].map(ext=>join(process.env.T,"🗑️generated/commercial-source-sia/source-conditions."+ext))]){
 await page.locator("#termsInput").setInputFiles(path);
 await page.waitForSelector("#sourceBook,#sourceError:not(:empty)");
 if(await page.innerText("#sourceError"))throw Error(await page.innerText("#sourceError"));
 const ext=path.split(".").pop();
 await fit("mobile-source-"+ext);
 if(await page.isEnabled("#sourceNext")){
 await page.click("#sourceNext");
 await page.click("#sourcePrev");
 }
 const amount=["e1s","crbx"].includes(ext)?"-12.34":"170.63";
 await page.fill("#sourceFind",amount);
 if(!(await page.innerText("#sourceList")).includes(amount))throw Error(amount+" missing");
 const [download]=await Promise.all([page.waitForEvent("download"),page.click("#sourceBook")]);
 console.log(ext,(await readFile(await download.path())).length);
 for(const kind of ["Pdf","Layout"]){
 await page.click("#source"+kind);
 await page.waitForSelector("#sourceSave:visible,#sourceError:not(:empty)");
 if(await page.innerText("#sourceError"))throw Error(await page.innerText("#sourceError"));
 await page.waitForSelector(kind==="Pdf"?"#sourceProof canvas":"#sourceProof .sheet svg");
 await fit("mobile-source-"+ext+"-"+kind);
 const [report]=await Promise.all([page.waitForEvent("download"),page.click("#sourceSave")]);
 console.log(report.suggestedFilename(),(await readFile(await report.path())).length);
 await page.click("#sourceBack");
 if(await page.inputValue("#sourceFind")!==amount)throw Error("Lost filter");
 }
 await page.click("#sourceClose");
 await page.waitForSelector("#sourceTerms",{state:"detached"});
 }
 await page.locator("#termsInput").setInputFiles({name:"broken.xml",mimeType:"application/xml",buffer:Buffer.from("<invalid>")});
 await page.waitForSelector("#sourceError:not(:empty)");
 await page.click("#sourceClose");
}finally{await browser.close();server.close()}
