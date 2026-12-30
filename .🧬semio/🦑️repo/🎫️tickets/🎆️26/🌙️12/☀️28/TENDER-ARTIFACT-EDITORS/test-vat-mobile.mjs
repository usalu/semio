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
 const click=key=>page.locator('[data-action="'+key+'"]').first().click();
 await page.locator("#file").setInputFiles({name:"rates.tendering",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(JSON.parse(await readFile("./🧪️tests/position-vat.json","utf8")).document))});
 await click("separate");
 await page.waitForSelector("dialog",{state:"hidden"});
 const gross=amount=>page.locator(".summary strong").filter({hasText:amount}).waitFor();
 await gross("28.94");
 await click("vat");
 await fit("vat-phone");
 await page.selectOption("[name=vatScope]","0");
 await page.fill("[name=vatRate]","0");
 const save=async()=>{await page.click("dialog form button[type=submit]");await page.waitForSelector("dialog",{state:"hidden"})};
 await save();
 await gross("27.13");
 await click("undo");
 await gross("28.94");
 await click("row-2");
 await fit("vat-edit");
 await page.fill("[name=positionVat]","");
 await save();
 await gross("31.94");
 await page.reload();
 await gross("31.94");
 await click("row-2");
 await page.fill("[name=positionVat]","0");
 await save();
 await gross("27.94");
 console.log("Position VAT verified");
}finally{await browser.close();server.close()}
