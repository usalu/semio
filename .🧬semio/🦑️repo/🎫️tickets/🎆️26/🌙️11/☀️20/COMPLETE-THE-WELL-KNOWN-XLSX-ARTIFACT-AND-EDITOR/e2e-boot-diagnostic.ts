import { basename, join } from "node:path";
import { root, session } from "./e2e-harness.ts";

const serve = process.argv[2];
if (!serve) throw Error("A retained XLSX playground URL is required");
const open = process.argv.includes("--open");
const mobile = process.argv.includes("--mobile");
const fileOption = process.argv.indexOf("--file");
const file = fileOption === -1 ? undefined : process.argv[fileOption + 1];
if (fileOption !== -1 && (!open || !file)) throw Error("--file requires --open and a workbook path");
const device = mobile ? {viewport:{width:412,height:915},isMobile:true,hasTouch:true} : undefined;
const browser = await session("en", serve, join(import.meta.dir, "🗑️generated", "e2e", "boot-diagnostic"), {channel:"chromium",args:["--disable-gpu"]}, device);
browser.page.on("console", message => {
  if (["error","warning","info"].includes(message.type())) console.log(`console ${message.type()}: ${message.text().slice(0,600)}`);
});
try {
  const readState = () => browser.page.evaluate(() => ({
      readyState:document.readyState,
      data:{...document.documentElement.dataset},
      appText:(document.getElementById("root")?.textContent??"").slice(0,350),
      resources:performance.getEntriesByType("resource").length,
      last:performance.getEntriesByType("resource").slice(-3).map(entry=>new URL(entry.name).pathname.split("/").at(-1)),
      actions:[...document.querySelectorAll('[data-slot="window-action-pane"] [id^="action."]')].map(node=>node.id),
      controls:[...document.querySelectorAll('button[id],[role="tab"]')].filter(node=>(node as HTMLElement).offsetParent!==null)
        .map(node=>({id:node.id,label:node.getAttribute("aria-label")??node.textContent?.trim()})).slice(0,60),
  }));
  const mobilePanel = browser.page.locator('[id="ui.mobilePanel.toggle"]');
  if (mobile && !open) {
    await browser.boot();
    console.log("Default mobile shell:",JSON.stringify(await readState()));
    await mobilePanel.tap();
    await browser.page.waitForTimeout(600);
    console.log("Mobile panel:",JSON.stringify(await readState()));
    await browser.shot("mobile-panel");
    const worksheet = browser.page.getByRole("tab",{name:"Worksheet",exact:true});
    if (await worksheet.count()) {
      await worksheet.first().tap();
      await browser.page.waitForTimeout(600);
      console.log("Mobile worksheet:",JSON.stringify(await readState()));
      await browser.shot("mobile-worksheet");
    }
  } else if (open) {
    await browser.boot();
    const observation = setInterval(async () => {
      try {
        console.log(JSON.stringify({state: await readState(), windows: await browser.windowIds(), notices: await browser.notices()}));
      } catch (error) {
        console.log("Open observation failed", String(error));
      }
    }, 5000);
    try {
      const fixture=file??join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-cache/📊️workbook.xlsx");
      const opened=await browser.openViaPicker(await Bun.file(fixture).bytes(),file?basename(file):"Imported formulas.xlsx");
      console.log("Open result:",JSON.stringify(opened));
    } finally { clearInterval(observation); }
  } else {
    await browser.page.goto(serve, {waitUntil:"commit",timeout:30_000});
    for (let attempt=0;attempt<12;attempt++) {
      const state=await readState();
      console.log(JSON.stringify(state));
      if (state.data.semioOsReady || state.data.semioOsError || state.data.semioOsNotFound || browser.faults.length) break;
      await browser.page.waitForTimeout(5000);
    }
  }
  console.log("Faults:",JSON.stringify(browser.faults));
} finally { await browser.browser.close(); }
