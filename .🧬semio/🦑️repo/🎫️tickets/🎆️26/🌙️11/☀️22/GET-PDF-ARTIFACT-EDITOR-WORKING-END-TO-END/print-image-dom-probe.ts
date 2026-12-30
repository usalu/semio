import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {existsSync} from "node:fs";
import {readFile,mkdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
const root=process.cwd();
const ticket=import.meta.dir;
const source=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖨️print/🟦️.ts");
const text=await readFile(source,"utf8");
if(!text.includes("naturalWidth")||!text.includes("naturalHeight")||!text.includes("browserHostPrinterV1"))throw Error("mounted image-readiness source missing");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(text);
const authority=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
authority.ensureRepositoryBrowserPathV1(root,process.env);
const require=createRequire(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json"));
const {chromium}=require("playwright");
const executable=chromium.executablePath();
if(!existsSync(executable))throw Error("declared Chromium is not installed");
const run=process.argv[2];if(!run||!/^[a-z][a-z0-9-]{0,20}$/u.test(run))throw Error("usage: print-image-dom-probe.ts <fresh-run>");
const output=join(ticket,"🗑️generated",run);await mkdir(output,{recursive:false});
let browser;
try{
 browser=await chromium.launch({headless:true});const context=await browser.newContext();const page=await context.newPage();await page.goto("about:blank");
 const moduleUrl="data:text/javascript;base64,"+Buffer.from(js).toString("base64");
 const cases=await page.evaluate(async (moduleUrl:string)=>{
  const mod=await import(moduleUrl);
  const items=[
   {name:"valid",svg:'<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24"><rect width="32" height="24" fill="red"/></svg>'},
   {name:"corrupt",svg:'<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24"><path d="M'}
  ];
  const results=[];
  for(const item of items){
   let frame:HTMLIFrameElement|null=null,printed=0,loaded:any=null;
   const host={body:document.body,createElement:(tag:string)=>{
    if(tag!=="iframe")throw Error("unexpected element");frame=document.createElement("iframe");const actual=frame.addEventListener.bind(frame);
    frame.addEventListener=((type:string,handler:EventListenerOrEventListenerObject,options?:boolean|AddEventListenerOptions)=>{
     if(type==="load"){const wrapper=(event:Event)=>{const view=frame!.contentWindow;if(!view)throw Error("missing frame window");view.print=()=>{printed++};const images=[...(frame!.contentDocument?.querySelectorAll("img")??[])];loaded=images.map(image=>({complete:image.complete,width:image.naturalWidth,height:image.naturalHeight}));if(typeof handler==="function")handler.call(frame,event);else handler.handleEvent(event)};actual(type,wrapper,options)}else actual(type,handler,options)
    }) as typeof frame.addEventListener;
    return frame;
   }};
   const result=await mod.browserHostPrinterV1(host).print([item.svg],()=>true);
   const still=!!frame?.isConnected;if(result)frame?.contentWindow?.dispatchEvent(new Event("afterprint"));
   results.push({name:item.name,result,printed,loaded,frameBeforeAfterprint:still,frameAfterCleanup:!!frame?.isConnected});
  }
  return results;
 },moduleUrl);
 const result={browser:"chromium",version:browser.version(),executable,sourceSha256:createHash("sha256").update(text).digest("hex"),cases};
 await writeFile(join(output,"evidence.json"),JSON.stringify(result,null,2)+"\n",{flag:"wx"});
 const [good,bad]=cases;
 if(!good?.result||good.printed!==1||good.loaded?.length!==1||!good.loaded[0].complete||good.loaded[0].width<=0||good.loaded[0].height<=0||good.frameAfterCleanup)throw Error("valid SVG did not pass readiness");
 if(bad?.result!==false||bad.printed!==0||bad.loaded?.length!==1||!bad.loaded[0].complete||bad.loaded[0].width!==0||bad.loaded[0].height!==0||bad.frameAfterCleanup)throw Error("corrupt SVG did not refuse readiness");
 console.log(JSON.stringify(result));await context.close();
}finally{await browser?.close()}
