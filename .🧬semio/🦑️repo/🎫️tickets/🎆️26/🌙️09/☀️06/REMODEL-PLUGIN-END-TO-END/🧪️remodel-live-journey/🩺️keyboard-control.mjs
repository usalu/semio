import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
const { chromium } = createRequire(process.env.HOME + "/.rb/pg/package.json")("@playwright/test");
const browser = await chromium.launch({channel:"chrome",args:["--use-angle=metal","--enable-unsafe-swiftshader"]});
const inspect = page => page.evaluate(() => {
 const e=document.activeElement, menu=document.querySelector('[id="ui.menuBar.file"]');
 return {id:e?.id,role:e?.getAttribute("role"),name:e?.getAttribute("aria-label")||e?.textContent?.trim().slice(0,60),pressed:e?.getAttribute("aria-pressed"),fileOpen:menu?.getAttribute("aria-expanded")};
});
const setup = async () => {
 const context=await browser.newContext({viewport:{width:1440,height:900},locale:"en-US"});
 const page=await context.newPage();
 await page.goto("http://127.0.0.1:60443/?example=demo",{timeout:120000});
 await page.locator('[id="remodeling.media"]').first().waitFor({timeout:120000});
 await page.waitForTimeout(2000);
 return {context,page};
};
const seek = async (page, id, tree=false) => {
 const trace=[];
 const here=()=>page.evaluate(id=>{for(let n=document.activeElement;n&&n!==document.body;n=n.parentElement)if(n.id===id||n.id.endsWith('/'+id)||n.id.endsWith('.'+id))return true;return false},id);
 for(let i=0;i<200;i++){
  await page.keyboard.press("Tab");
  trace.push(await inspect(page));
  if(await here())return {found:true,trace};
  if(tree && await page.evaluate(()=>document.activeElement?.getAttribute("role")==="treeitem")){
   for(let j=0;j<30;j++){await page.keyboard.press("ArrowDown");trace.push(await inspect(page));if(await here())return {found:true,trace};}
  }
 }
 return {found:false,trace};
};
const results={};
try{
 let {context,page}=await setup();
 const media=await seek(page,"remodeling.media");
 const before=await inspect(page);
 await page.keyboard.press("Enter");
 await page.waitForTimeout(1500);
 const after=await inspect(page);
 const count=await page.locator('[id$="remodeling-media.import-photos"]').count();
 const photo=await seek(page,"remodeling-media.import-photos",true);
 const active=await inspect(page);
 const chooser=page.waitForEvent("filechooser",{timeout:5000}).then(()=>true,()=>false);
 if(photo.found)await page.keyboard.press("Enter");
 results.direct={media,before,after,count,photo,active,chooser:photo.found?await chooser:false};
 await context.close();
 ({context,page}=await setup());
 const file=await seek(page,"ui.menuBar.file");
 await page.keyboard.press("ArrowDown");
 const opened=await inspect(page);
 await page.keyboard.press("Tab");
 await page.waitForTimeout(200);
 const tabAway=await inspect(page);
 results.menuTab={file,opened,tabAway};
 await context.close();
 ({context,page}=await setup());
 await seek(page,"ui.menuBar.file");
 await page.keyboard.press("ArrowDown");
 const openBeforeEscape=await inspect(page);
 await page.keyboard.press("Escape");
 await page.waitForTimeout(200);
 results.menuEscape={openBeforeEscape,afterEscape:await inspect(page)};
 await context.close();
 writeFileSync(new URL("../🗑️generated/keyboard-control.json",import.meta.url),JSON.stringify(results,null,2));
 console.log(JSON.stringify({direct:{media:media.found,before,after,count,photo:photo.found,active,chooser:results.direct.chooser},menuTab:{opened,tabAway},menuEscape:results.menuEscape}));
}finally{await browser.close();}
