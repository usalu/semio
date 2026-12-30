import { strict as assert } from "node:assert";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { browserContextTouchV1, packedViewportCasesV1 } from "./wfc-browser-options.ts";
import { assertPackedExampleV1 } from "./wfc-packed-example.ts";

const engines = await loadPlaywrightV1(process.cwd());
const browser = await engines.chromium.launch({headless:true, timeout:10000});
try {
 for (const row of packedViewportCasesV1("tablet")) {
  const context = await browser.newContext({viewport:{width:row.width,height:row.height},...browserContextTouchV1("chromium",false,row.touch)});
  try {
   const page = await context.newPage();
   await page.setContent(`<button id="ui.mobilePanel.toggle" aria-pressed="false" onclick="this.setAttribute('aria-pressed',this.getAttribute('aria-pressed')==='true'?'false':'true');document.getElementById('tab').hidden=this.getAttribute('aria-pressed')!=='true'"></button><button id="tab" data-tab-id="framework.mobile.app" hidden onclick="document.getElementById('playground.navbar.fixture').hidden=false"></button><span id="playground.navbar.fixture" hidden>Example</span>`);
   assert.equal(await page.evaluate(()=>navigator.maxTouchPoints > 0),true);
   await assertPackedExampleV1(page,"Example",true,5000);
   assert.equal(await page.locator('[id="ui.mobilePanel.toggle"]').getAttribute("aria-pressed"),"false");
   assert.equal(await page.locator('[id="playground.navbar.fixture"]').textContent(),"Example");
   console.log(JSON.stringify({name:row.name,viewport:row.width+"x"+row.height,touch:true,result:"passed"}));
  } finally {await context.close()}
 }
} finally {await browser.close()}
