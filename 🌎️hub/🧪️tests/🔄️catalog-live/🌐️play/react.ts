import assert from "node:assert/strict";
import { expect } from "@playwright/test";
import { chromiumProvisioned, launchChromium } from "../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import groups from "./🔣️.json" with { type: "json" };
import type { CatalogGroup } from "./groups.ts";

type GroupOutcomeV1 = Readonly<{ outcome: "Completed" | "Partially completed"; completed: number; total: number; blocked: readonly string[] }>;

/** 🧮️ Reads the exact accessible terminal result for one group. */
export function parseMountedGroupOutcomeV1(message: string, tag: string): GroupOutcomeV1 {
 const parts=message.split(" · ");
 if(parts.length<3||parts.length>4||parts[0]!==tag||!(parts[1]==="Completed"||parts[1]==="Partially completed"))throw Error("Unexpected plugin group outcome: "+message);
 const count=/^(\d+) \/ (\d+)$/u.exec(parts[2]!);if(!count)throw Error("Invalid plugin group counts: "+message);
 const completed=Number(count[1]),total=Number(count[2]);if(!Number.isSafeInteger(completed)||!Number.isSafeInteger(total)||completed>total)throw Error("Invalid plugin group counts: "+message);
 const blocked=parts[3]===undefined?[]:parts[3].split(", ");
 if(blocked.some(id=>!id)||new Set(blocked).size!==blocked.length||(parts[1]==="Completed"&&blocked.length)||(parts[1]==="Partially completed"&&!blocked.length))throw Error("Invalid plugin group retention: "+message);
 return {outcome:parts[1],completed,total,blocked};
}

/** 🌐️ Exercises each verified group member in one mounted local React Play document. */
export async function proveMountedReactPluginGroupsV1(url: URL, options: { executablePath?: string; signal?: AbortSignal; catalogGroups: readonly CatalogGroup[] }): Promise<void> {
 options.signal?.throwIfAborted();
 const memberships = new Map(options.catalogGroups.map(({ tag, members }) => [tag, members]));
 assert.equal(memberships.size, groups.length, "Mounted React needs each verified group roster");
 for (const { tag, anchor } of groups) assert(memberships.get(tag)?.includes(anchor), "Missing verified React group " + tag);
 assert(["localhost","127.0.0.1","[::1]"].includes(url.hostname),"The smoke needs a local playground");
 assert(options.executablePath||await chromiumProvisioned(),"Provision full Chromium with repo tools exec playwright -- install chromium, or specify an executable");
 options.signal?.throwIfAborted();
 const browser=await launchChromium({executablePath:options.executablePath});
 const abort=()=>{void browser.close().catch(()=>{});};
 options.signal?.addEventListener("abort",abort,{once:true});
 try {
  options.signal?.throwIfAborted();
  const context=await browser.newContext({locale:"en-US"}),page=await context.newPage();page.setDefaultTimeout(90000);await page.goto(url.href);
  const button=(tag:string,verb:string)=>page.getByRole("button",{name:verb+" · "+tag,exact:true});
  const groupsTab=page.getByRole("tab",{name:"Plugin groups",exact:false}).or(page.getByRole("button",{name:"Plugin groups",exact:false})).first();
  if(!await button("video","Load").isVisible()){
   const settings=page.getByRole("tab",{name:"Settings",exact:true}).or(page.getByRole("button",{name:"Settings",exact:true})).first();
   await groupsTab.or(settings).first().waitFor();if(!await groupsTab.isVisible())await settings.click();await groupsTab.click();
  }
  for(const {tag} of groups)for(const verb of ["Load","Reload","Unload"])await button(tag,verb).waitFor();
  const refresh = page.getByRole("button", { name: "Refresh groups", exact: true });
  if (await refresh.isVisible()) await refresh.click();
  const fixture=crypto.randomUUID();let navigations=0;page.on("framenavigated",frame=>{if(frame===page.mainFrame())navigations++;});
  await page.evaluate(({id,tags})=>{
   const read=(tag:string)=>Array.from(document.querySelectorAll('[role="status"][aria-atomic="true"]')).map(row=>row.textContent?.trim()??"").find(value=>value.startsWith(tag+" · ")||value.startsWith("Updating "+tag+" · "))??"";
   const rows=Object.fromEntries(tags.map(tag=>[tag,{message:read(tag),changes:0,updates:0}]));const state={id,document,rows};Object.defineProperty(window,"semioPluginGroupSmokeFrame",{value:state});
   new MutationObserver(()=>{for(const tag of tags){const row=rows[tag],message=read(tag);if(message!==row.message){row.message=message;row.changes++;if(message.startsWith("Updating "+tag+" · "))row.updates++;}}}).observe(document.body,{subtree:true,childList:true,characterData:true});
  },{id:fixture,tags:groups.map(group=>group.tag)});
  for(const group of groups){
   const section=page.getByRole("region",{name:group.tag,exact:true});
   const members = memberships.get(group.tag)!;
   const member = (pluginId: string, status: string) => section.getByText(pluginId + " · " + status, { exact: true }).first();
   const run=async(verb:string,status:string)=>{
    const previous=await page.evaluate(tag=>{const row=Reflect.get(window,"semioPluginGroupSmokeFrame").rows[tag];return {changes:Number(row.changes),updates:Number(row.updates)}},group.tag);
    await button(group.tag,verb).click();
    const handle=await page.waitForFunction(({id,tag,previous})=>{const state=Reflect.get(window,"semioPluginGroupSmokeFrame"),row=state?.rows[tag];return state?.id===id&&state.document===document&&row?.changes>previous.changes&&row.message.startsWith(tag+" · ")?row.message:null;},{id:fixture,tag:group.tag,previous},{timeout:90000});
    const text=await handle.jsonValue();await handle.dispose();assert.equal(typeof text,"string");const outcome=parseMountedGroupOutcomeV1(text as string,group.tag);if(verb==="Reload")assert(await page.evaluate(({tag,updates})=>Reflect.get(window,"semioPluginGroupSmokeFrame").rows[tag].updates>updates,{tag:group.tag,updates:previous.updates}),group.tag+" reload exposed no progress");assert(outcome.total>0&&outcome.completed>0,group.tag+" "+verb+" made no progress");assert.deepEqual([...outcome.blocked].sort(),[...group.retained].sort(),group.tag+" "+verb+" retained unexpected owners");
    await Promise.all(members.map(async pluginId => {
     const expectedStatus = status === "Available" && outcome.blocked.includes(pluginId) ? "Loaded" : status;
     await expect(member(pluginId, expectedStatus), group.tag + " " + verb + " must leave " + pluginId + " " + expectedStatus).toBeVisible({ timeout: 10_000 });
    }));
    await expect(button(group.tag,"Load")).toBeEnabled({timeout:90000});assert.equal(navigations,0,"Play navigated during group operation");
   };
   const present = await Promise.all(members.map(async pluginId => {
    const loaded = member(pluginId, "Loaded");
    await loaded.or(member(pluginId, "Available")).first().waitFor();
    return loaded.isVisible();
   }));
   if (present.some(Boolean)) await run("Unload","Available");
   await run("Load","Loaded");await run("Reload","Loaded");await run("Unload","Available");
  }
  assert.equal(navigations,0);console.log("Five authored plugin groups loaded, reloaded and unloaded in one React Play document");
 } finally { options.signal?.removeEventListener("abort",abort); await browser.close(); }
}
