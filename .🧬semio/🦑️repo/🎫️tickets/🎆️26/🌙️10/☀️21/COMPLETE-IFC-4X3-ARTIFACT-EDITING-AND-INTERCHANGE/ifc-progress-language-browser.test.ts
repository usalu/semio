/** 🌐 Verifies that changing language preserves native IFC load progress. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import fixture from "./ifc-landscape-preview-cancel-cases.json";
import labels from "./ifc-progress-language-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("switching languages during official IFC geometry extraction retains the phase and counters",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(fixture.previous.product);
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const prior=await save(), bytes=await readFile(fixture.file);
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(fixture.sha256);
    await page.evaluate(english=>{
      const status=document.querySelector<HTMLElement>("#status")!;
      const language=document.querySelector<HTMLSelectElement>("#language")!;
      const cancel=document.querySelector<HTMLButtonElement>("#cancel")!;
      const write=(value:string)=>{language.value=value;language.dispatchEvent(new Event("change",{bubbles:true}));};
      const observer=new MutationObserver(()=>{
        const initial=status.textContent!;
        if(!initial.startsWith(english+" · ")||!/[0-9]+ \/ [1-9][0-9]*$/u.test(initial))return;
        observer.disconnect();
        write("de");
        const german=status.textContent!;
        write("en");
        const roundTrip=status.textContent!;
        write("de");
        status.dataset.localeEvidence=JSON.stringify({initial,german,roundTrip,language:document.documentElement.lang,canCancel:!cancel.disabled});
        cancel.click();
      });
      observer.observe(status,{childList:true});
    },labels.english);
    await page.locator("#file").setInputFiles({name:"Infra-Landscaping.ifc",mimeType:"application/x-ifc",buffer:bytes});
    const status=page.locator("#status");
    await page.waitForFunction(()=>!!document.querySelector<HTMLElement>("#status")?.dataset.localeEvidence);
    const evidence=JSON.parse((await status.getAttribute("data-locale-evidence"))!);
    expect(evidence.german).toBe(labels.german+evidence.initial.slice(labels.english.length));
    expect(evidence.roundTrip).toBe(evidence.initial);
    expect(evidence.language).toBe("de");
    expect(evidence.canCancel).toBe(true);
    await status.getByText(labels.cancelled,{exact:true}).waitFor();
    expect(await page.locator("#entity").inputValue()).toBe(fixture.previous.product);
    expect(await save()).toEqual(prior);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
