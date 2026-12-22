/** 🗣️ Checks Shooting's German controls in a fresh browser context. */
import assert from "node:assert/strict";
import {loadPlaywrightV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {findWorkspaceRoot} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {browserLaunchOptionsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const [renderer, address] = process.argv.slice(2);
assert.ok(renderer === "react" || renderer === "wgpu", "Expected renderer and its actual serve URL");
const url = new URL(address);
url.searchParams.set("plugin", "shooting");
url.searchParams.set("example", "hexagonal-cut-concrete-forest-left");
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const launch = {...browserLaunchOptionsV1(), channel: "chromium"};
const angle = process.env.SEMIO_WGPU_ANGLE ?? ({ darwin: "metal", win32: "d3d11" }[process.platform] ?? "vulkan");
const gpuArgs = angle === "swiftshader" ? launch.args : ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle="+angle];
const browser = await chromium.launch(renderer === "wgpu" ? {
  ...launch, args: gpuArgs,
} : launch);
try {
  const page = await browser.newPage({ locale: "de-DE", viewport: {width:1600,height:1000} });
  await page.goto(url.href, {waitUntil:"domcontentloaded"});
  const boot = await page.waitForFunction(() => {
    const root = document.documentElement;
    const ready = root.getAttribute("data-semio-os-ready");
    const error = root.getAttribute("data-semio-os-error");
    return (ready || error) && {ready,error,locale:navigator.language};
  }, undefined, {timeout:180000});
  assert.deepEqual(await boot.jsonValue(),{ready:"shooting",error:null,locale:"de-DE"});
  const skip = page.getByRole("button",{name:"Überspringen",exact:true}).first();
  if (await skip.isVisible()) await skip.click();

  const surface = renderer === "wgpu" ? page.locator("#semio-wgpu-accessibility") : page.locator("body");
  const projection = surface.getByRole("combobox",{name:"Projektion",exact:true,includeHidden:renderer === "wgpu"}).first();
  if (!await projection.count()) {
    if (renderer === "react") {
      const inspector = page.locator('[id="framework.panel.inspection"]').first();
      await inspector.waitFor({state:"visible",timeout:60000});
      if (await inspector.getAttribute("aria-pressed") !== "true") await inspector.click({force:true});
    } else {
      const inspector = surface.locator('[data-node-key="framework.panel.inspection"]').first();
      const deadline = Date.now() + 60_000;
      while (Date.now() < deadline && !await projection.count()) {
        const fault = await page.locator("html").getAttribute("data-semio-os-error");
        assert.equal(fault, null, "German WGPU inspector opens without a renderer fault");
        if (await inspector.count()) {
          await inspector.dispatchEvent("click");
          break;
        }
        const rect = await page.evaluate(async () => {
          const bridge = window.semioWgpuIntrospection;
          if (!bridge) return null;
          return JSON.parse(await bridge.dumpChrome()).hits.find(item => item.controlId === "framework.panel.inspection")?.rect;
        });
        if (rect) {
          const [x,y,width,height] = rect;
          await page.mouse.click(x+width/2,y+height/2);
          break;
        }
        await page.waitForTimeout(300);
      }
    }
  }
  await projection.waitFor({state:renderer === "wgpu" ? "attached" : "visible",timeout:60000});
  if (renderer === "wgpu") await projection.dispatchEvent("click");
  else await projection.click();
  const orthographic = surface.getByRole("option",{name:"Orthografisch",exact:true,includeHidden:renderer === "wgpu"}).first();
  await orthographic.waitFor({state:renderer === "wgpu" ? "attached" : "visible",timeout:30000});
  console.log(JSON.stringify({renderer,origin:url.origin,locale:"de-DE",labels:["Projektion","Orthografisch"]}));
} finally {
  await browser.close();
}
