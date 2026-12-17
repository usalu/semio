import assert from "node:assert/strict";
import type {Page,Locator,WebSocket} from "playwright";
import type {Client,Edit,Session} from "./raster-two-client-plan.ts";
import type {CollabLinkRelay} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts";

const surface='[data-surface-id$=":raster-composite"]';
type DocumentSocket={readonly connected:boolean;readonly commands:number;bind(spaceId:string,documentId:string):void};
export function trackRasterDocumentSocket(page:Page):DocumentSocket{
 let target="";const sockets=new Map<WebSocket,string>();const counts=new Map<string,number>();
 page.on("websocket",ws=>{
  const url=new URL(ws.url()),parts=url.pathname.split("/"),index=parts.indexOf("scopes");
  if(index<0||!url.pathname.includes("/document/ws"))return;
  const scope=decodeURIComponent(parts[index+1]??"");sockets.set(ws,scope);
  ws.on("close",()=>{sockets.delete(ws);});
  ws.on("framereceived",frame=>{if(typeof frame.payload!=="string"&&frame.payload.length>=2&&frame.payload[1]===3)counts.set(scope,(counts.get(scope)??0)+1);});
 });
 return {bind(spaceId,documentId){target=spaceId+"/"+documentId;},get connected(){return [...sockets.values()].includes(target);},get commands(){return counts.get(target)??0;}};
}
async function press(row:Locator){
 const label=row.locator('button[data-slot="tree-label"]').first();
 if(await label.count())await label.press("Enter",{timeout:20_000});else await row.click({timeout:20_000});
}
async function action(page:Page,verb:"importPng"|"exportPng"){
 const row=page.locator(`[id="action.${verb}"]:visible`).first();
 if(!(await row.isVisible())){
  const command=page.getByRole("button",{name:"Command",exact:true});
  if(await command.getAttribute("aria-pressed")!=="true")await command.click();
  const transfer=page.getByText("Transfer",{exact:true}).filter({visible:true}).first();
  if(await transfer.isVisible()&&await transfer.evaluate(node=>node.closest("[aria-expanded]")?.getAttribute("aria-expanded"))!=="true")await transfer.click();
  if(!(await row.isVisible())){const group=page.getByText(verb==="importPng"?"Import":"Export",{exact:true}).filter({visible:true}).first();if(await group.isVisible())await group.click();}
 }
 await row.waitFor({state:"visible",timeout:30_000});
 const staged=(await row.textContent())?.trim().endsWith("…");await press(row);
 if(staged){const execute=page.locator(`[data-slot="window-action-pane"] [id$=".action.${verb}.execute"]:visible`).first();await execute.waitFor({timeout:8_000});await press(execute);}
}
async function asset(page:Page):Promise<string>{
 return page.locator(surface).first().evaluate(element=>{
  const visit=(layers:any[]):string|undefined=>{for(const layer of layers){if(layer.name==="Imported Image"&&layer.imageKey)return layer.imageKey;const child=visit(layer.children??[]);if(child)return child;}};
  return visit(JSON.parse(element.getAttribute("data-layers-json")??"[]"))??"";
 });
}
async function waitAsset(page:Page,previous:string):Promise<void>{
 await page.waitForFunction(({selector,previous})=>{
  const root=document.querySelector(selector);const visit=(layers:any[]):string|undefined=>{for(const layer of layers){if(layer.name==="Imported Image"&&layer.imageKey)return layer.imageKey;const child=visit(layer.children??[]);if(child)return child;}};
  const key=visit(JSON.parse(root?.getAttribute("data-layers-json")??"[]"));return !!key&&key!==previous&&Object.hasOwn(JSON.parse(root?.getAttribute("data-assets-json")??"{}"),key);
 },{selector:surface,previous},{timeout:120_000});
}
async function selectImported(page:Page){
 const panel=page.getByRole("button",{name:"Artifact",exact:true}).filter({visible:true}).first();
 const row=page.getByRole("treeitem").filter({has:page.getByRole("button",{name:"Imported Image",exact:true}),visible:true}).first();
 if(!(await row.isVisible()))await panel.click();
 await row.getByRole("button",{name:"Imported Image",exact:true}).click();
 await row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30_000});await panel.click();
}
async function fillRectangle(page:Page,edit:Edit){
 await selectImported(page);
 const pane=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();await pane.click();
 const color=page.locator('input[type="color"][id$=".foreground.input"]:visible').first();
 await color.fill("#"+edit.rgba.slice(0,3).map(v=>v.toString(16).padStart(2,"0")).join(""));
 await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
 const host=page.locator(surface).first(),editor=host.getByRole("application",{name:"Image editor"});
 const previous=await asset(page);await editor.focus();await page.keyboard.press("ControlOrMeta+d");await page.keyboard.press("m");
 await host.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:30_000});
 const move=async(dx:number,axis:"Left"|"Right"|"Up"|"Down")=>{for(let i=0;i<dx;i++)await page.keyboard.press("Arrow"+axis);};
 await move(Math.abs(edit.x-16),edit.x<16?"Left":"Right");await move(Math.abs(edit.y-16),edit.y<16?"Up":"Down");
 for(let i=1;i<edit.width;i++)await page.keyboard.press("Shift+ArrowRight");
 for(let i=1;i<edit.height;i++)await page.keyboard.press("Shift+ArrowDown");
 await page.keyboard.press("Enter");
 await host.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30_000});
 await page.keyboard.press("g");await host.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:30_000});
 await page.keyboard.press("Enter");await waitAsset(page,previous);
}
export function rasterPageSession(pages:[Page,Page],relays:[CollabLinkRelay,CollabLinkRelay],spaceId:string,documentId:string,trackers:[DocumentSocket,DocumentSocket]):Session{
 const page=(client:Client)=>pages[client-1]!;
 return {
  async identity(client){return {spaceId,documentId,connected:trackers[client-1]!.connected};},
  async importPng(client,bytes){const target=page(client),previous=await asset(target);const [chooser]=await Promise.all([target.waitForEvent("filechooser",{timeout:30_000}),action(target,"importPng")]);await chooser.setFiles({name:"isolated-raster.png",mimeType:"image/png",buffer:bytes});await waitAsset(target,previous);},
  async fillRectangle(client,edit){assert.equal(client,edit.client);await fillRectangle(page(client),edit);},
  async exportPng(client){const target=page(client);const [download]=await Promise.all([target.waitForEvent("download",{timeout:120_000}),action(target,"exportPng")]);const stream=await download.createReadStream();const chunks:Buffer[]=[];for await(const chunk of stream)chunks.push(Buffer.from(chunk));return Buffer.concat(chunks);},
  async cutClient(client,ms){
   relays[client-1]!.cut(ms);
   const deadline=Date.now()+Math.min(ms,5_000);
   while(Date.now()<deadline){if(!trackers[client-1]!.connected)return;await page(client).waitForTimeout(50);}
   throw Error("document socket did not close during the relay cut");
  },
  async waitConnected(client){const end=Date.now()+120_000;while(Date.now()<end){if(trackers[client-1]!.connected)return;await page(client).waitForTimeout(100);}throw Error("document socket did not reconnect");},
  async receivedDocumentCommands(client,id){assert.equal(id,documentId);return trackers[client-1]!.commands;},
  async close(){},
 };
}
