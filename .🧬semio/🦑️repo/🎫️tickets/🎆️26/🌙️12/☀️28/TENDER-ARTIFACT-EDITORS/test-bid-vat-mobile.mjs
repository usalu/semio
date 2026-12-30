import {createRequire} from "node:module";
import {createServer} from "node:http";
import {readFile,writeFile} from "node:fs/promises";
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
 const load=async(doc)=>{
 await page.locator("#file").setInputFiles({name:"rates.tendering",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(doc))});
 await click("separate");
 await page.waitForSelector("dialog",{state:"hidden"});
 };
 const doc=JSON.parse(await readFile("./🧪️tests/position-vat.json","utf8")).document;
 await load(doc);
 const replies=[];
 for(const format of process.argv.slice(2)){
 await click("export");
 await click("bid");
 await page.selectOption("[name=bidFormat]",format);
 await fit("bid-"+format);
 for(const [key,value] of Object.entries({name:"Alpine "+format,street:"Gasse 1",postalCode:"1010",city:"Wien",...(format==="onlv"?{country:"AUT"}:{})}))
 await page.fill("dialog [name="+key+"]",value);
 const [download]=await Promise.all([page.waitForEvent("download"),page.click("dialog form button[type=submit]")]).catch(async e=>{console.log(await page.innerText("dialog")); throw e});
 replies.push({name:"mixed."+format,mimeType:"application/xml",buffer:await readFile(await download.path())});
 }
 for(const reply of replies)await writeFile(join(process.env.T,"🗑️generated",reply.name),reply.buffer);
 await load({...doc,tax:0,items:doc.items.map(({tax,...row})=>row)});
 await click("tab-bids");
 await page.locator("#offers").setInputFiles(replies);
 await page.locator(".ranking tbody tr").first().waitFor().catch(async e=>{console.log(await page.innerText("dialog"));throw e});
 await click("prices");
 await page.screenshot({path:join(process.env.T,"🗑️generated/shots","bid-mobile.png")});
 await click("choose-0");
 await page.waitForSelector("#bidchanges");
 await fit("review-mobile");
 if(!(await page.innerText("#bidchanges")).includes("0% → 5%"))throw Error("Missing rate change");
 await click("accept");
 await page.waitForSelector("dialog",{state:"hidden"});
 await page.locator(".summary strong").filter({hasText:"28.94"}).waitFor();
 console.log("Mixed bid verified",replies.length);
}finally{await browser.close();server.close()}
