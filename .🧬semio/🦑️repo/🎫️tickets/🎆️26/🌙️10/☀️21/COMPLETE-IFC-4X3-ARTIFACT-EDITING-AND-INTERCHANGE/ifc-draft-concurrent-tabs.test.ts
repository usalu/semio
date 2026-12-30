/** 🗂️ Exercises simultaneous local draft writes from two real editor tabs. */
import {expect,test} from "bun:test";
import {chromium,type Page} from "playwright";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import witness from "./ifc-draft-concurrent-tabs.json";

const dir=resolve(process.env.IFC_POC_TEST_DIR!);
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function choose(page:Page,documentId?:string):Promise<{id:string;revisions:number[]}> {
  await page.locator("#draft-resume").click();
  const documents=page.locator("#draft-documents option");
  await documents.first().waitFor({state:"attached"});
  const id=documentId??await documents.first().getAttribute("value");
  if(!id)throw Error("Missing draft document");
  await page.locator("#draft-documents").selectOption(id);
  const revisions=page.locator("#draft-revisions option");
  await revisions.first().waitFor({state:"attached"});
  const values=await revisions.evaluateAll(entries=>entries.map(option=>Number((option as HTMLOptionElement).value)));
  await page.locator("#draft-revisions").selectOption(String(values[0]));
  await page.locator("#draft-open").click();
  await page.locator("#draft-status").filter({hasText:/Restored revision|Wiederhergestellte Revision/}).waitFor();
  await page.locator("#entity").selectOption(witness.entity);
  return {id,revisions:values};
}

async function nativeBytes(page:Page):Promise<Buffer> {
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  return readFile((await file.path())!);
}

test("two editor tabs preserve both native branches after an atomic local draft conflict",async()=>{
  const {origin,server}=await serveStaticSite(dir);
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext({acceptDownloads:true});
    const open=async(locale:"en"|"de")=>{
      const page=await context.newPage();
      page.setDefaultTimeout(10000);
      await page.goto(origin);
      await page.locator("#language").selectOption(locale);
      await page.locator("#draft-resume:enabled").waitFor();
      return page;
    };
    const seed=await open("en"),save=(page:Page)=>page.locator("#draft-save").click();
    await seed.locator("#sample").click();
    await seed.locator("#entity").selectOption(witness.entity);
    const original=await nativeBytes(seed);
    expect(await seed.locator("#name").inputValue()).toBe(witness.initialName);
    await save(seed);
    await seed.locator("#draft-status").filter({hasText:"Local draft saved"}).waitFor();
    const [en,de]=await Promise.all([open("en"),open("de")]);
    const [enBaseline,deBaseline]=await Promise.all([choose(en),choose(de)]);
    expect(enBaseline).toEqual(deBaseline);
    const edit=async(page:Page,name:string)=>{
      await page.locator("#name").fill(name);
      await page.locator("#apply").click();
      await page.locator("#undo:enabled").waitFor();
      const actual=await nativeBytes(page);
      expect(actual).toEqual(Buffer.from(original.toString().replace("'"+witness.initialName+"'","'"+name+"'")));
      return {page,name,actual};
    };
    const branches=await Promise.all([edit(en,witness.English),edit(de,witness.German)]);
    await Promise.all(branches.map(async({page})=>{
      await save(page);
      await page.locator("#draft-status").filter({hasText:/Local draft saved|Lokaler Entwurf gespeichert|Draft changed in another tab|in einem anderen Tab geändert/}).waitFor();
    }));
    const outcomes=await Promise.all(branches.map(async(branch)=>({...branch,conflict:await branch.page.locator("#draft-copy").isVisible()})));
    expect(outcomes.filter(item=>item.conflict)).toHaveLength(1);
    const winner=outcomes.find(item=>!item.conflict)!,loser=outcomes.find(item=>item.conflict)!;
    expect(await nativeBytes(loser.page)).toEqual(loser.actual);
    await loser.page.evaluate(()=>{
      const previous=IDBDatabase.prototype.transaction;
      IDBDatabase.prototype.transaction=function(...args:Parameters<IDBDatabase["transaction"]>){
        if(this.name==="semio-ifc-prototype-draft-history"&&args[1]==="readwrite"){
          IDBDatabase.prototype.transaction=previous;
          throw new DOMException("Test draft storage quota","QuotaExceededError");
        }
        return previous.apply(this,args);
      };
    });
    await loser.page.locator("#draft-copy").click();
    await loser.page.locator("#status").filter({hasText:"Test draft storage quota"}).waitFor();
    expect(await loser.page.locator("#draft-copy").isVisible()).toBe(true);
    expect(await nativeBytes(loser.page)).toEqual(loser.actual);
    await loser.page.locator("#draft-copy").click();
    await loser.page.locator("#draft-status").filter({hasText:/Local draft saved|Lokaler Entwurf gespeichert/}).waitFor();
    const independent=await open("en");
    await independent.locator("#draft-resume").click();
    const documents=independent.locator("#draft-documents option");
    await documents.first().waitFor({state:"attached"});
    expect(await documents.count()).toBe(witness.branches);
    const clone=await documents.evaluateAll((entries,id)=>entries.map(entry=>(entry as HTMLOptionElement).value).find(value=>value!==id),enBaseline.id);
    expect(clone).toBeTruthy();
    await independent.locator("#draft-close").click();
    const saved=await choose(independent,enBaseline.id);
    expect(saved.revisions).toEqual(witness.originalRevisions);
    expect(await independent.locator("#name").inputValue()).toBe(winner.name);
    expect(await nativeBytes(independent)).toEqual(winner.actual);
    const fork=await open("en");
    expect((await choose(fork,clone)).revisions).toEqual(witness.copyRevisions);
    expect(await fork.locator("#name").inputValue()).toBe(loser.name);
    expect(await nativeBytes(fork)).toEqual(loser.actual);
    if(process.env.IFC_DRAFT_TAB_ORACLE_OUT==="1"){
      const scratch=resolve(import.meta.dirname,"🗑️generated");
      await Promise.all([["original",original],["en",branches[0].actual],["de",branches[1].actual]].map(([name,bytes])=>Bun.write(resolve(scratch,"draft-tabs-"+name+".ifc"),bytes)));
    }
    await context.close();
  }finally{await browser.close();await closeStaticSite(server)}
},45000);
