/** 🛑️ Exercises real renderer and IndexedDB cancellation with a controlled pending plugin port. */
import {join} from "node:path";
import {type Scenario} from "./lib.ts";
import {cancelSourceUnchanged} from "./startup-cancel-evidence.ts";

export const scenario:Scenario={id:"startup-cancel-browser",title:"Cancel a stored-document startup without a false recovery notice",async run(outer){
 const entry=join(import.meta.dirname,"startup-cancel-harness.tsx");
 const pdf={name:"unused-pdf-worker-url",setup(build:any){build.onResolve({filter:/pdf\.worker\.min\.mjs\?url$/},()=>({path:"unused",namespace:"startup-cancel-pdf"}));build.onLoad({filter:/.*/,namespace:"startup-cancel-pdf"},()=>({contents:"export default \"\"",loader:"js"}))}};
 const bundle=await Bun.build({entrypoints:[entry],target:"browser",define:{"import.meta.vitest":"undefined"},plugins:[pdf]});
 if(!outer.check("renderer harness bundles",bundle.success,bundle.logs.map(String).join("; ").slice(0,500)))return;
 const script=bundle.outputs.find(file=>file.path.endsWith(".js")),css=bundle.outputs.find(file=>file.path.endsWith(".css"));if(!outer.check("renderer harness emits its browser module",script))return;
 const html="<!doctype html><html lang=\"en\"><head><link rel=\"stylesheet\" href=\"/harness.css\"></head><body><main id=\"app\"></main><output id=\"result\"></output><script type=\"module\" src=\"/harness.js\"></script></body></html>";
 const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){const path=new URL(request.url).pathname;if(path==="/")return new Response(html,{headers:{"content-type":"text/html; charset=utf-8"}});if(path==="/harness.js")return new Response(script!,{headers:{"content-type":"text/javascript"}});if(path==="/harness.css")return new Response(css??"",{headers:{"content-type":"text/css"}});return new Response(null,{status:404})}});
 let profile:any;
 try{
 const errors:string[]=[];profile=await outer.page.context().browser().newContext({locale:"en-GB",viewport:{width:1600,height:1000}});const page=await profile.newPage();
 page.on("console",(message:any)=>{if(message.type()==="error")errors.push(message.text())});page.on("pageerror",(error:Error)=>errors.push(String(error)));
  await page.goto(server.url.href,{waitUntil:"domcontentloaded"});
  if(!outer.check("real store seeds an earlier proven version and load is pending",await page.locator("html[data-cancel-harness=loading]").waitFor({state:"attached",timeout:30000}).then(()=>true,()=>false),await page.locator("#result").textContent()))return;
  const cancel=page.locator("[data-semio-starting-cancel]");if(!outer.check("startup cover offers Cancel",await cancel.waitFor({state:"visible",timeout:10000}).then(()=>true,()=>false)))return;
  await cancel.click();
  if(!outer.check("canceled startup settles",await page.locator("html[data-cancel-harness=settled]").waitFor({state:"attached",timeout:30000}).then(()=>true,()=>false),await page.locator("#result").textContent()))return;
  const r=JSON.parse(await page.locator("#result").textContent()||"{}");
  const shell=page.locator("[data-semio-document-library]");
  outer.check("library returns without stalled recovery notice",await shell.waitFor({state:"visible",timeout:10000}).then(()=>true,()=>false)&&await page.getByRole("button",{name:"Open the previous copy",exact:true}).count()===0&&r.stalled===null);
  outer.check("pending load is canceled and app retired",r.opened===false&&r.aborted===true&&r.destroyed===1);
  outer.check("source and proven checkpoint stay exact",cancelSourceUnchanged(r.source));
  outer.check("renderer harness has no unexpected browser errors",errors.length===0,errors.join("; ").slice(0,500));
  await page.screenshot({path:join(outer.out,"startup-cancel-browser.png")}).catch(()=>{});
 }finally{try{if(profile)await profile.close()}finally{await server.stop(true)}}
}};
