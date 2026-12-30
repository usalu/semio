import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({channel:"chromium",headless:true,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
try {
 const page=await browser.newPage({viewport:{width:1600,height:1200}});
 page.on("console",m=>{if(m.type()!=="debug"&&m.type()!=="info")console.log("console",m.type(),m.text().slice(0,1200));});
 page.on("pageerror",error=>console.log("page error",error.message));
 await page.goto("http://127.0.0.1:60317/?plugin=layout&example=demo");
 const artifact=page.locator('[data-tab-id="framework.panel.artifact"]:visible');
 await artifact.waitFor();
 const panels=page.locator('[data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
 if(!await panels.count()) await artifact.click();
 const row=panels.locator('[data-ui-node-key="layout-document.page.page-2"]:visible');
 await row.waitFor();
 const preview=page.locator('[data-slot="mode-dock-tab"][data-window-id*="preview"]:visible');
 const traces=await row.evaluate(async row=>{
 const originalPrevent=Event.prototype.preventDefault;const prevented=[];Event.prototype.preventDefault=function(){if(this.type==="contextmenu")prevented.push((new Error()).stack);return originalPrevent.call(this);};
 const logs=[];
 window.menuTrace=[];
 const fiber=row[Object.keys(row).find(k=>k.startsWith("__reactFiber"))];
 const seen=new Set();for(let j of [fiber,fiber?.alternate])for(let node=j;node;node=node.return)for (const n of [node,node.alternate]){const c=n?.memoizedProps?.context;if(!c?.requestContextMenu||seen.has(c)||Object.isFrozen(c))continue;seen.add(c);const original=c.requestContextMenu;c.requestContextMenu=async request=>{window.menuTrace.push({request,windowId:String(request.windowInstanceId)});try{const result=await original(request);window.menuTrace.push({result});return result;}catch(e){window.menuTrace.push({error:String(e),stack:e.stack});throw e;}};}

 for (let e=row;e;e=e.parentElement){
 const props=e[Object.keys(e).find(k=>k.startsWith("__reactProps"))];
 if(props?.onContextMenu)logs.push(["handler",e.dataset.uiNodeKey,e.dataset.slot,props.onContextMenu.toString()]);
 }
 const box=row.getBoundingClientRect();const e=new MouseEvent("contextmenu",{bubbles:true,cancelable:true,button:2,clientX:box.left+20,clientY:box.top+10});row.dispatchEvent(e);logs.push(["defaultPrevented",e.defaultPrevented,prevented]);Event.prototype.preventDefault=originalPrevent;return logs;
 });
 console.log(JSON.stringify({phase:"blueprint", traces}));
 await page.waitForTimeout(1000);
 await page.waitForTimeout(1000);console.log("real handler witness",JSON.stringify(await page.evaluate(()=>window.menuTrace)));
 const direct=await row.evaluate(async row=>{
 const fiber=row[Object.keys(row).find(k=>k.startsWith("__reactFiber"))];const found=[];
 for(let node=fiber;node;node=node.return){const props=node.memoizedProps;const context=props?.context;if(!context?.requestContextMenu)continue;const values=[];for(let dep=node.dependencies?.firstContext;dep;dep=dep.next){const v=dep.memoizedValue;if(v===null||typeof v==="string")values.push(v);}const rowRecords=context.store.getState().nodes;const rowNode=[...rowRecords.values()].find(record=>record.key===row.dataset.uiNodeKey);const rootNode=[...rowRecords.values()].find(record=>record.key==="layout-document");
 const request={menu:{id:"tree",args:null},surface:{surfaceId:context.store.getState().surface,kind:"tree",hits:[{domain:"row",id:row.dataset.uiNodeKey}],selection:[]},point:{x:row.getBoundingClientRect().left+20,y:row.getBoundingClientRect().top+10}};try{const bad=await context.requestContextMenu({...request,windowInstanceId:undefined}).then(x=>x.length,e=>String(e));const items=await Promise.race([context.requestContextMenu(request),new Promise(resolve=>setTimeout(()=>resolve("timed out"),3500))]);const menuState=[]; for (let hook=node.memoizedState;hook;hook=hook.next){const v=hook.memoizedState;if(v?.items)menuState.push(v.items.map(x=>x.id));if(Array.isArray(v)&&typeof v[0]==="function"&&v[0].toString().includes("t=>")&&v[1]?.length===3){try{const mapped=v[0](items);if(Array.isArray(mapped))menuState.push(mapped.map(x=>x?.id));}catch(e){menuState.push(String(e));}}}return {bad,items,values,menuState,surface:context.store.getState().surface};}
 catch(error){return {error:String(error),stack:error.stack,surface:context.store.getState().surface};}
 }return {found};
 });console.log("direct",JSON.stringify(direct));
 console.log("witness",JSON.stringify(await page.evaluate(()=>window.menuTrace)));
 console.log("blueprint menu",await page.locator('[role="menuitem"]:visible').allTextContents());
} finally { await browser.close(); }
