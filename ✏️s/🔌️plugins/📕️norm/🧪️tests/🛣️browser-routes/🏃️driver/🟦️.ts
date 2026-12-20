import {createRequire} from "node:module";
import {existsSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {NORM_ROUTE_POLICY_V1 as policy,type NormLocaleV1,type NormRemedyEvidenceV1,type NormRemedyRowV1,type NormRouteEvidenceV1,type NormRouteRowV1} from "../⚖️verdict/🟦️.ts";

type Page=import("playwright").Page;
type Browser=import("playwright").Browser;
type Locator=import("playwright").Locator;
const publishedAssetOrigins = new WeakMap<Page, readonly string[]>();
const PLAY=join("🏢️semio-tech","🎡️play","package.json");

/** 🧭️ The checkout root: the nearest folder above this file that holds the Play package. */
export function normRouteRootV1(from:string=import.meta.dir):string{
 for(let at=resolve(from);;at=dirname(at)){if(existsSync(join(at,PLAY)))return at;if(dirname(at)===at)throw Error("The checkout with the Play package was not found");}
}

/** 🌐️ The Chromium launcher of the Play package (the browsers folder of the checkout unless the environment names one). */
export function normRouteChromiumV1(root:string=normRouteRootV1(),environment:NodeJS.ProcessEnv=process.env):import("playwright").BrowserType{
 environment.PLAYWRIGHT_BROWSERS_PATH??=join(root,policy.browsersPath);
 return createRequire(join(root,PLAY))("playwright").chromium;
}

/** 🔭️ The origin of the served Play instance: `PLAYWRIGHT_BASE_URL`, the variable the Play acceptance run supplies; `undefined` when none is served. */
export const normRouteBaseUrlV1=(environment:NodeJS.ProcessEnv=process.env):string|undefined=>{const value=environment[policy.baseUrlVariable];return value===undefined||value===""?undefined:value;};

/** 🌐️ Opens a fresh page with the exact published Play asset listeners installed before navigation. */
export async function openNormRoutePageV1(browser: Browser, options: Parameters<Browser["newPage"]>[0], environment: NodeJS.ProcessEnv = process.env): Promise<Page> {
 const page = await browser.newPage(options);
 const publishedOrigins = environment.PLAY_E2E_RELEASE_ORIGINS;
 if (!publishedOrigins) return page;
 try {
  const {installPublishedPlayRoutes} = await import("../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📦️release/🟦️.ts");
  publishedAssetOrigins.set(page, await installPublishedPlayRoutes(page.context(), JSON.parse(publishedOrigins)));
  return page;
 } catch (error) {
  await page.close().catch(() => undefined);
  throw error;
 }
}

/** ✏️ Replaces the text of either hosted text-draft presentation and lets the input settle. */
export async function fillNormDraft(draft: Locator, text: string): Promise<void> {
  const editable = draft.and(draft.page().locator('textarea:not(:disabled):not([readonly]):is([id$=".editor"], [data-text-editor-ready="true"] textarea[id$=".textbox"])'));
  await editable.waitFor({ timeout: policy.actionWaitMs });
  if ((await editable.getAttribute("id"))?.endsWith(".textbox")) {
    await editable.focus();
    await editable.press("ControlOrMeta+A");
    await editable.evaluate((element, value) => {
      const clipboardData = new DataTransfer();
      clipboardData.setData("text/plain", value);
      element.dispatchEvent(new ClipboardEvent("paste", { bubbles: true, cancelable: true, clipboardData }));
    }, text);
  } else {
    await editable.fill(text, { timeout: policy.actionWaitMs });
    await editable.press("Tab");
  }
}

/** 🎯️ The routes a run covers: the comma separated ids of `NORM_ROUTE_IDS`, else every row of the table. */
export function selectNormRoutesV1<T extends Readonly<{id:string}>>(rows:readonly T[],environment:NodeJS.ProcessEnv=process.env):readonly T[]{
 const asked=environment[policy.idsVariable];
 if(asked===undefined||asked==="")return rows;
 const ids=asked.split(",").map(id=>id.trim()).filter(Boolean);
 if(!ids.length)throw Error("Norm route selection contains no route ids / Die Auswahl enthält keine Norm-Routen-IDs");
 const unknown=ids.filter(id=>!rows.some(row=>row.id===id));
 if(unknown.length)throw Error("Unknown Norm routes "+unknown.join(", "));
 return rows.filter(row=>ids.includes(row.id));
}

function routeRequestPath(url: string, origin: string, assetOrigins: readonly string[]): string | undefined {
 const request = URL.parse(url);
 if (request === null || (request.origin !== origin && !assetOrigins.includes(request.origin))) return undefined;
 let path = request.pathname;
 try { path = decodeURIComponent(path); } catch {}
 return request.origin === origin ? path : request.origin + path;
}

/** 🛑 A terminal actor failure attributed to the active route. */
export class RouteTerminalFaultV1 extends Error {}

/** 🎯 Matches only the Norm actor's stopped-surface diagnostic for this route. */
export function terminalActorFaultV1(text:string,id:string):boolean{
 const match=text.match(/^(?:\[os-shell\] (?:window topology|tree window) refresh failed Error: )?PluginRuntime: actor norm(?:-energy)?#[0-9]+ stopped without publishing requested UI surfaces \(missing=(\[[^\]\n]*\]),/u);
 if(!match)return false;
 try{return (JSON.parse(match[1]!) as unknown[]).some(surface=>typeof surface==="string"&&/^[0-9]+:/u.test(surface)&&surface.slice(surface.indexOf(":")+1).startsWith(`norm-${id}-`));}catch{return false;}
}

/** 🔭 Records all diagnostics and interrupts waits only for an attributed terminal actor. */
export function watchRouteV1(page:Page,origin:string,id?:string){
 const playOrigin = new URL(origin).origin, assetOrigins = publishedAssetOrigins.get(page) ?? [];
 const faults=new Set<string>(),failedRequests=new Set<string>(),pattern=new RegExp(policy.faultPattern,"u");
 let resolveTerminal!:(error:RouteTerminalFaultV1)=>void;
 const terminal=new Promise<RouteTerminalFaultV1>(resolve=>{resolveTerminal=resolve;});
 page.on("console",message=>{const text=message.text();if(message.type()==="error"||pattern.test(text))faults.add(text.split("\n")[0]!.slice(0,500));if(id&&terminalActorFaultV1(text,id))resolveTerminal(new RouteTerminalFaultV1(text.slice(0,500)));});
 page.on("pageerror",error=>faults.add(error.message.slice(0,500)));
 page.on("crash",()=>faults.add("renderer crashed"));
 page.on("requestfailed",request=>{const path=routeRequestPath(request.url(),playOrigin,assetOrigins);if(path!==undefined)failedRequests.add(`${path}: ${request.failure()?.errorText??"unknown"}`);});
 page.on("response",response=>{const path=routeRequestPath(response.url(),playOrigin,assetOrigins);if(path!==undefined&&response.status()>=400)failedRequests.add(`${path}: HTTP ${response.status()}`);});
 return{faults,failedRequests,wait:<T>(work:Promise<T>):Promise<T>=>Promise.race([work,terminal.then(error=>{throw error;})])};
}

async function selectViewportMode(page:Page,id:string,mode:string|undefined,timeout:number):Promise<void>{
 if(mode===undefined)return;
 const button=page.locator(`[data-layered-pane="${id}"] [id="playground.navbar.modes.${mode}"]`);
 await button.click({timeout});
 await button.and(page.locator('[aria-pressed="true"]')).waitFor({timeout});
}

async function waitForDraw(page:Page,id:string,previous:readonly string[],timeout:number){
 const witness=await page.waitForFunction(({id,previous})=>{
  const pane=document.querySelector(`[data-layered-pane="${id}"]`),observed=(globalThis as any).__normDrawSurfaces??={ids:new WeakMap(),next:0},drawn:{canvas:Element;key:string}[]=[];
  for(const canvas of pane?.querySelectorAll<HTMLCanvasElement>("canvas[data-world-geometry-drawn]")??[]){
   const surface=canvas.closest<HTMLElement>("[data-meshes-json][data-world-geometry-revision]"),vertices=Number(canvas.dataset.worldGeometryVertices);
   if(!surface||!canvas.getClientRects().length||!(vertices>0)||canvas.dataset.worldGeometryRevision!==surface.dataset.worldGeometryRevision)continue;
   if(!observed.ids.has(canvas))observed.ids.set(canvas,++observed.next);
   drawn.push({canvas,key:`${observed.ids.get(canvas)}:${surface.dataset.worldGeometryRevision}`});
  }
  const current=drawn.find(row=>!previous.includes(row.key));
  return current&&{key:current.key,keys:drawn.map(row=>row.key),vertices:Number((current.canvas as HTMLCanvasElement).dataset.worldGeometryVertices)};
 },{id,previous},{timeout});
 const value=await witness.jsonValue() as {key:string;keys:string[];vertices:number};
 await witness.dispose();
 return value;
}

/** 🧾️ Reads a new, matching example acknowledgement from the picker rendered by the shell. */
export function readExampleCommitV1({selector,id,after}:Readonly<{selector:string;id:string;after:number}>):number|false{
 const picker=document.querySelector<HTMLElement>(selector),sequence=Number(picker?.dataset.exampleCommitSequence);
 return picker?.dataset.exampleCommittedId===id&&Number.isSafeInteger(sequence)&&sequence>after&&sequence;
}

/** 🧾️ Waits for the shell to acknowledge the requested example after the last known commit. */
export async function waitForExampleCommit(page:Page,selector:string,id:string,after:number):Promise<number>{
 const witness=await page.waitForFunction(readExampleCommitV1,{selector,id,after},{timeout:policy.pickerWaitMs});
 try{return await witness.jsonValue() as number;}finally{await witness.dispose();}
}

/** 🚦️ Navigates to the requested route and reports its terminal shell state before an interaction waits for controls. */
export async function openReadyNormShellV1(page: Page, origin: string, id: string): Promise<Locator> {
  const watcher = watchRouteV1(page, origin, id);
  await page.goto(new URL("#" + id, origin).href, { waitUntil: "commit" });
  const shell = page.locator(`[data-shell-id=${JSON.stringify(id)}]`);
  const outcome = shell.and(page.locator("[data-shell-ready], [data-shell-error], [data-shell-not-found]"));
  await watcher.wait(outcome.waitFor({ timeout: policy.shellWaitMs }));
  const failure = await outcome.evaluate(element => {
    if (element.hasAttribute("data-shell-error")) return { label: "failed", message: element.textContent?.trim().slice(0, 500) };
    if (element.hasAttribute("data-shell-not-found")) return { label: "was not found", message: element.textContent?.trim().slice(0, 500) };
    return null;
  });
  if (failure) throw new RouteTerminalFaultV1(`Norm shell ${id} ${failure.label}: ${failure.message ?? ""}`);
  return shell.and(page.locator("[data-shell-ready]"));
}

/** 🛣️ Opens one standard route and collects shell state, drawn geometry, acknowledged example commits, runtime faults, failed requests and the mounted pane.
 * @see ../⚖️verdict/🟦️.ts */
export async function probeNormRouteV1(input:Readonly<{browser:Browser;origin:string;row:Pick<NormRouteRowV1,"id"|"picker"|"viewportMode">;locale:NormLocaleV1}>):Promise<NormRouteEvidenceV1>{
 const {id}=input.row,page=await openNormRoutePageV1(input.browser, {locale:input.locale}),watcher=watchRouteV1(page,input.origin,id),{faults,failedRequests}=watcher;
 const exampleReceipts:number[]=[];
 const evidence:{shell:{shellReady?:string;shellError?:string};draw:{revision:string;vertices:number}|null;picker:NormRouteEvidenceV1["picker"];pane:{errors:number;overviewButton:boolean;windows:number};lang:string;texts:string[];unnamed:number;error?:string}={shell:{},draw:null,picker:null,pane:{errors:0,overviewButton:false,windows:0},lang:"",texts:[],unnamed:0};
 try{
  await watcher.wait((async()=>{
  await page.goto(new URL("#"+id,input.origin).href,{waitUntil:"commit"});
  const shell=page.locator(`[data-shell-id="${id}"]`);
  await shell.locator("xpath=self::*[@data-shell-error or @data-shell-ready or @data-shell-not-found]").waitFor({timeout:policy.shellWaitMs});
  await page.waitForTimeout(policy.settleMs);
  const state=await shell.evaluate(element=>{
   const visibleText=element instanceof HTMLElement?element.innerText:element.textContent??"";
   return{shellReady:element.dataset.shellReady,shellError:element.hasAttribute("data-shell-error")||element.hasAttribute("data-shell-not-found")?visibleText.slice(0,500):undefined,notFound:element.hasAttribute("data-shell-not-found")};
  });
  evidence.shell={...state.shellReady===undefined?{}:{shellReady:state.shellReady},...state.shellError===undefined?{}:{shellError:state.shellError}};
  if(state.shellError!==undefined)throw new RouteTerminalFaultV1(`Norm shell ${id} ${state.notFound?"was not found":"failed"}: ${state.shellError}`);
  await selectViewportMode(page,id,input.row.viewportMode,policy.actionWaitMs);
  let paint=await waitForDraw(page,id,[],policy.shellWaitMs);
  evidence.draw={revision:paint.key,vertices:paint.vertices};
  const overviewButton=await page.locator("[data-layered-overview-button]").first().isVisible().catch(()=>false);
  const selector=`[data-layered-pane="${id}"] [id="playground.navbar.fixture"]`,picker=page.locator(selector),initial=(await picker.innerText({timeout:10000})).trim();
  if(input.row.picker.curatedLabel!==null&&initial!==input.row.picker.curatedLabel)throw Error(`The shell did not commit the curated ${input.row.picker.curatedLabel}`);
  await picker.click({timeout:10000});
  const listbox=await picker.getAttribute("aria-controls");
  if(!listbox)throw Error("The example picker does not name its listbox");
  const options=page.getByRole("listbox").and(page.locator(`[id=${JSON.stringify(listbox)}]`)).getByRole("option");
  await options.first().waitFor({timeout:10000});
  const offered=await options.evaluateAll(nodes=>nodes.map(node=>({value:(node as HTMLElement).dataset.value??"",label:node.textContent?.trim()??"",selected:node.getAttribute("aria-selected")==="true",enabled:node.getAttribute("aria-disabled")!=="true"}))),named=offered.filter(option=>option.value&&option.value!=="__none__");
  const curated=named.find(option=>option.selected&&option.label===initial),wanted=input.row.picker.geometryAlternative;
  const alternative=named.find(option=>option.enabled&&option.value!==curated?.value&&(wanted===null||option.value===wanted));
  if(!curated||!alternative)throw Error("The example picker has no selected curated example and distinct enabled named alternative");
  const bootCommit=await page.evaluate(readExampleCommitV1,{selector,id:curated.value,after:0});
  let latestCommit=bootCommit||0;
  const picked:{initial:string;selected:string;restored:string;draws:{selected:string;restored:string}}={initial,selected:"",restored:"",draws:{selected:"",restored:""}};
  for(const[stage,option]of[["selected",alternative],["restored",curated]]as const){
   await options.and(page.locator(`[data-value=${JSON.stringify(option.value)}]`)).click({timeout:10000});
   try{await page.waitForFunction(([selectorText,text])=>document.querySelector(selectorText!)?.textContent?.trim()===text,[selector,option.label],{timeout:policy.pickerWaitMs});}
   catch(cause){const actual=await picker.innerText({timeout:2000}).catch(()=>"<missing>"),pressed=input.row.viewportMode===undefined?"<none>":await page.locator(`[data-layered-pane="${id}"] [id="playground.navbar.modes.${input.row.viewportMode}"]`).getAttribute("aria-pressed",{timeout:2000}).catch(()=>"<missing>");throw Error(`Picker ${stage} expected ${JSON.stringify(option.label)}, rendered ${JSON.stringify(actual)}; viewport mode pressed=${pressed}: ${String(cause)}`);}
   latestCommit=await waitForExampleCommit(page,selector,option.value,latestCommit);
   exampleReceipts.push(latestCommit);
   picked[stage]=option.label;
   paint=await watcher.wait(waitForDraw(page,id,paint.keys,policy.pickerWaitMs)).catch(error=>{if(error instanceof RouteTerminalFaultV1)throw error;return{key:evidence.draw!.revision,keys:paint.keys,vertices:0};});
   picked.draws[stage]=paint.key;
   if(stage==="selected"){await picker.click({timeout:10000});await options.first().waitFor({timeout:10000});}
  }
  await page.keyboard.press("Escape");
  evidence.picker=picked;
  const pane=page.locator(`[data-layered-pane="${id}"]`);
  evidence.pane={errors:await pane.locator("[data-layered-pane-error]").count(),overviewButton,windows:await shell.locator('[data-slot="window-body"]').count()};
  Object.assign(evidence,await page.evaluate(({id})=>{
   const root=document.querySelector(`[data-shell-id="${id}"]`)??document.body,shown=(element:Element)=>{const style=getComputedStyle(element);return element.getClientRects().length>0&&style.visibility!=="hidden"&&style.display!=="none";},texts=new Set<string>(),clean=(value:string|null|undefined)=>(value??"").replace(/\s+/gu," ").trim();
   for(const element of [root,...root.querySelectorAll("*")]){
    if(!shown(element))continue;
    const symbolicBuffer=id==="iso16757"&&element.localName==="span"&&element.closest('[data-ui-node-key^="iso16757-symbolic."]')!==null&&element.parentElement?.closest(".semio-text-editor-host")!==null&&element.nextElementSibling?.matches('[data-slot="textarea-root"]')===true&&element.nextElementSibling.querySelector('textarea[id$=".editor"]')!==null;
    if(element.localName!=="textarea"&&!symbolicBuffer)for(const node of element.childNodes)if(node.nodeType===3&&clean(node.textContent))texts.add(clean(node.textContent));
    for(const name of ["aria-label","title","placeholder"])if(clean(element.getAttribute(name)))texts.add(clean(element.getAttribute(name)));
   }
   const named=(element:Element)=>clean((element as HTMLElement).innerText)||clean(element.getAttribute("aria-label"))||clean(element.getAttribute("title"))||clean(element.getAttribute("aria-labelledby")?.split(" ").map(part=>document.getElementById(part)?.textContent).join(" "))||clean(element.querySelector("img[alt]")?.getAttribute("alt"));
   const unnamed=[...root.querySelectorAll("button,[role=button],[role=tab],[role=menuitem],[role=option],a[href]")].filter(element=>shown(element)&&!named(element)).length;
   return{lang:document.documentElement.lang,texts:[...texts].sort(),unnamed};
  },{id}));
  })());
 }catch(error){evidence.error=String(error).slice(0,500);}
 finally{await page.close().catch(()=>undefined);}
 return{id,locale:input.locale,...evidence,exampleReceipts,faults:[...faults],failedRequests:[...failedRequests]};
}

/** 🩹 Drives the EN 1992 remedy cycle in the served Play instance: activates the failing fixture, selects the anchor check, applies the remedy, undoes it, and records the utilization and status before, after and after undo, every geometry revision, the outcome of each named action in the input ledger, faults and failed requests.
 * @see ../⚖️verdict/🟦️.ts */
export async function probeNormRemedyV1(input:Readonly<{browser:Browser;origin:string;remedy:NormRemedyRowV1}>):Promise<NormRemedyEvidenceV1>{
 const {remedy}=input,page=await openNormRoutePageV1(input.browser, {locale:"en-US",viewport:{width:1440,height:1000}}),{faults,failedRequests}=watchRouteV1(page,input.origin),timeout=policy.shellWaitMs,wait=policy.actionWaitMs;
 const revisions:string[]=[],actions:Record<string,string>={},numbers={before:{percent:0,status:""},after:{percent:0,status:""},undo:{percent:0,status:""}};
 let error:string|undefined;
 try{
  await page.goto(new URL("#"+remedy.id,input.origin).href,{waitUntil:"commit"});
  const shell=page.locator(`[data-shell-id="${remedy.id}"]`);
  await shell.locator("xpath=self::*[@data-shell-ready]").waitFor({timeout});
  const skip=shell.locator('[id="ui.introduction.skip"]');
  if(await skip.isVisible())await skip.click({timeout});
  await selectViewportMode(page,remedy.id,remedy.viewportMode,wait);
  const issued=()=>page.evaluate(()=>(globalThis as any).__semioInputLedger?.issued as number|undefined);
  const applied=async(after:number,action:string,windowId?:string,timeout:number=wait)=>{
   const handle=await page.waitForFunction(({after,action,windowId})=>(globalThis as any).__semioInputLedger?.recent?.find((entry:any)=>entry.inputSeq>after&&entry.action===action&&(windowId===undefined||entry.windowId===windowId)&&entry.outcome)?.outcome,{after,action,windowId},{timeout}).catch(async cause=>{const state=await page.evaluate(()=>({recent:(globalThis as any).__semioInputLedger?.recent?.slice(-8)??[],world:[...document.querySelectorAll(".semio-world-3d-host")].map(node=>node.getAttribute("data-status-json"))}));throw Error(`Action ${action} after ${after} missing outcome; state ${JSON.stringify(state)}: ${String(cause)}`)});
   const outcome=await handle.jsonValue() as {kind:string};
   actions[action]=outcome.kind==="applied"?"applied":"refused";
  };
  const model=shell.locator('[data-ui-node-key="norm.en1992.play.viewport"] .semio-world-3d-host').first();
  const geometry=async(previous?:string)=>{
   const handle=await page.waitForFunction(({previous})=>{
    const host=document.querySelector('[data-ui-node-key="norm.en1992.play.viewport"] .semio-world-3d-host') as HTMLElement|null,canvas=host?.querySelector<HTMLCanvasElement>("canvas[data-world-geometry-drawn]");
    return host&&canvas&&host.dataset.worldGeometryRevision&&host.dataset.worldGeometryRevision===canvas.dataset.worldGeometryRevision&&Number(canvas.dataset.worldGeometryVertices)>0&&host.dataset.worldGeometryRevision!==previous?host.dataset.worldGeometryRevision:false;
   },{previous},{timeout});
   const revision=await handle.jsonValue() as string;revisions.push(revision);return revision;
  };
  await model.waitFor({timeout});
  const opening=await geometry();
  const beforeFixture=await issued()??0;
  await shell.locator('[id="playground.navbar.fixture"]').click({timeout});
  await page.getByRole("option",{name:remedy.fixtureOption,exact:true}).click({timeout});
  await applied(beforeFixture,"setActiveExample",undefined,policy.pickerWaitMs);
  await geometry(opening);
  const anchor=shell.getByText(new RegExp(remedy.anchorPattern,"u")).first();
  await anchor.click({timeout});
  const outliner=shell.locator('[data-ui-node-key="norm-outliner-tree"]').first(),select=outliner.getByText("Select",{exact:true}).filter({visible:true});
  await select.waitFor({timeout:wait});
  const beforeSelection=await issued()??0;
  await select.click({timeout:wait});
  await applied(beforeSelection,"setSelectedCheckId","norm-en1992-outliner");
  await page.getByText("Inspection",{exact:true}).filter({visible:true}).click({timeout:wait});
  const checkId=page.getByText(remedy.checkId,{exact:true}).filter({visible:true});
  await checkId.waitFor({timeout:wait});
  const inspection=checkId.locator('xpath=ancestor::*[.//*[normalize-space(.)="Status"] and .//*[normalize-space(.)="Utilization"]][1]');
  const row=(label:string)=>inspection.getByText(label,{exact:true}).locator('xpath=ancestor::*[@role="treeitem"][1]');
  const status=row("Status"),utilization=row("Utilization");
  const read=async()=>{const text=await utilization.innerText({timeout:5000}),number=text.match(/([\d.,]+)\s*%/)?.[1];return{percent:Number((number??"NaN").replaceAll(",","")),status:(await status.innerText({timeout:5000})).replace(/\s+/gu," ")};};
  const settle=async(done:(value:{percent:number;status:string})=>boolean)=>{const until=Date.now()+timeout;for(;;){const value=await read().catch(()=>undefined);if(value&&done(value))return value;if(Date.now()>until)throw Error("The remedy state did not settle");await page.waitForTimeout(250);}};
  const initial=revisions.at(-1)!;
  numbers.before=await settle(value=>new RegExp(remedy.failPattern,"u").test(value.status)&&value.percent>0);
  const beforeRemedy=await issued()??0;
  await inspection.getByText(new RegExp(remedy.applyPattern,"u")).first().click({timeout});
  await applied(beforeRemedy,"applyRemedy");
  numbers.after=await settle(value=>value.percent<=remedy.limitPercent&&new RegExp(remedy.passPattern,"u").test(value.status));
  const afterGeometry=await geometry(initial);
  await status.click({timeout});
  await page.keyboard.press("ControlOrMeta+z");
  numbers.undo=await settle(value=>new RegExp(remedy.failPattern,"u").test(value.status)&&value.percent===numbers.before.percent);
  await geometry(afterGeometry);
 }catch(cause){error=String(cause).slice(0,500);}
 finally{await page.close().catch(()=>undefined);}
 return{...numbers,revisions,actions,faults:[...faults],failedRequests:[...failedRequests],...error===undefined?{}:{error}};
}
