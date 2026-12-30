import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const ticket = dirname(fileURLToPath(import.meta.url));
const repo = ticket.slice(0, ticket.indexOf("/.🧬semio/"));
const require = createRequire(join(repo, "package.json"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repo, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = require("@playwright/test");
const { NodeIO } = await import(require.resolve("@gltf-transform/core"));
const [url, outArg, mode] = process.argv.slice(2);
if (!url || !outArg) throw Error("usage: bun component-journey.mjs <url> <output folder> [--probe]");
const out = resolve(outArg);
if (!out.startsWith(join(ticket, "🗑️generated") + "/")) throw Error("output must be inside the ticket generated folder");
mkdirSync(out, { recursive: true });
const fixture = JSON.parse(readFileSync(join(repo, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🧪️tests/🧫️picker/🔣️.json")));
const labels = {
  "authored-window": ["Authored window", "Modelliertes Fenster"],
  "authored-door": ["Authored door", "Modellierte Tür"],
  "authored-timber-wall": ["Authored prefabricated timber wall", "Modellierte Holzfertigwand"],
  "authored-ribbed-plate": ["Authored ribbed plate", "Modellierte Rippenplatte"],
  "authored-two-dwellings": ["Authored two dwellings (one mesh): 2 windows, 2 doors, 3 timber walls, 6 ribbed plates", "Modellierter Zweifamilienbau (ein Netz): 2 Fenster, 2 Türen, 3 Holzwände, 6 Rippenplatten"],
};
const expect = (condition, message) => { if (!condition) throw Error(message); };
const browser = await chromium.launch({ headless: true, channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report = { url, mode, steps: [], errors: [] };
let page;
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true });
  page = await context.newPage();
  page.on("pageerror", e => report.errors.push(String(e)));
  await page.goto(url, { timeout: 120000 });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-ready") || document.querySelector('[role="combobox"]'), null, { timeout: 120000 });
  await page.waitForTimeout(3000);
  const combos = page.locator('[role="combobox"]');
  const describe = () => page.evaluate(() => ({
    ready: document.documentElement.getAttribute("data-semio-os-ready"),
    combos: [...document.querySelectorAll('[role="combobox"]')].map(e => ({ id: e.id, label: e.getAttribute("aria-label"), text: e.innerText, outer: e.outerHTML.slice(0,500) })),
    buttons: [...document.querySelectorAll("button")].filter(e => /export/i.test(e.id+" "+e.innerText)).map(e => ({ id:e.id, text:e.innerText })),
    body: document.body.innerText.slice(0, 1000),
  }));
  const state = await describe();
  report.steps.push({ step: "boot", state });
  expect(await combos.count() > 0, "example combobox absent");
  const combo = combos.first();
  await combo.click();
  const options = await page.locator('[role="option"]').allInnerTexts();
  report.steps.push({ step: "options", options });
  if (mode === "--notice") {
    await page.getByRole("option", {name: labels["authored-window"][0], exact:true}).click();
    const notice = page.getByText(/Opening example Authored window/);
    await notice.waitFor({state:"visible",timeout:30000});
    const began = Date.now();
    const cleared = await notice.waitFor({state:"hidden",timeout:30000}).then(()=>true,()=>false);
    report.steps.push({step:"example-opening-notice", cleared, seconds:(Date.now()-began)/1000});
    console.log(JSON.stringify(report.steps.at(-1)));
  } else if (mode === "--sample") {
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /Look at a finished model/ }).first().click();
    await page.waitForFunction(() => [...document.querySelectorAll("[data-instances-json]")].some(e => e.dataset.instancesJson.includes("remodeling-result")), null, {timeout: 120000});
    const attrs = await page.locator("[data-instances-json], [data-meshes-json]").evaluateAll(nodes => nodes.map(e => ({ id:e.id, instances:e.getAttribute("data-instances-json")?.slice(0,1000), meshes:e.getAttribute("data-meshes-json")?.slice(0,1000) })));
    await page.locator('[id="remodeling.export"]').first().click();
    const button = page.locator('[id="panel:remodeling.export/remodeling-export.glb"] button').last();
    await button.waitFor({state:"visible", timeout:30000});
    await page.waitForFunction(() => {const e=document.querySelector('[id="panel:remodeling.export/remodeling-export.glb"] button'); return e && !e.disabled}, null, {timeout:60000});
    const [download] = await Promise.all([page.waitForEvent("download", {timeout:90000}),button.click()]);
    const path = join(out,"sample.glb");
    await download.saveAs(path);
    const doc = await new NodeIO().read(path);
    report.steps.push({step:"sample-export",attrs,meshes:doc.getRoot().listMeshes().length});
    console.log(JSON.stringify(report,null,2));
  } else if (mode === "--probe") {
    await page.getByRole("option", { name: "Demo Session", exact: true }).click();
    await page.waitForTimeout(5000);
    await page.locator('[id="remodeling.export"]').first().click({ timeout: 15000 });
    await page.waitForTimeout(3000);
    const row = page.locator('[id="panel:remodeling.export/remodeling-export.glb"]');
    report.steps.push({ step: "export-precondition", rows: await row.count(), buttons: await row.locator("button").count(), disabled: await row.locator("button").last().isDisabled().catch(() => null), ids: await page.locator('[id*="remodeling-export"]').evaluateAll(nodes => nodes.map(e => e.id)) });
    console.log(JSON.stringify(report, null, 2));
  } else {
    for (const component of fixture.components.filter(component => mode !== "--assembly" || component.id === "authored-two-dwellings")) {
      const label = labels[component.id][0];
      if (!(await page.locator('[role="option"]').count())) await combo.click();
      const option = page.getByRole("option", { name: label, exact: true });
      const previous = await page.locator("[data-meshes-json]").evaluateAll(nodes => nodes.map(e => e.getAttribute("data-meshes-json")).join("\n"));
      await option.click({ timeout: 15000 });
      await page.waitForFunction(previous => { const current = [...document.querySelectorAll("[data-meshes-json]")].map(e => e.getAttribute("data-meshes-json")).join("\n"); return current !== previous && current.includes("remodeling-result"); }, previous, { timeout: 90000 });
      await page.locator('[id="framework.window.remodelingMain"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
      await page.waitForTimeout(1500);
      await page.locator('[id="remodeling.export"]').first().click({ timeout: 15000 });
      const exportButton = page.locator('[id="panel:remodeling.export/remodeling-export.glb"] button').last();
      await exportButton.waitFor({ state: "visible", timeout: 15000 });
      await page.waitForFunction(() => { const e=document.querySelector('[id="panel:remodeling.export/remodeling-export.glb"] button'); return e && !e.disabled; }, null, { timeout: 60000 });
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), exportButton.click()]);
      const path = join(out, component.id + ".glb");
      await download.saveAs(path);
      const document = await new NodeIO().read(path);
      const meshes = document.getRoot().listMeshes();
      const positions = meshes.flatMap(mesh => mesh.listPrimitives()).flatMap(primitive => {
        const a = primitive.getAttribute("POSITION"), points = [];
        if (a) for (let i=0; i<a.getCount(); i++) points.push(a.getElement(i, []));
        return points;
      });
      const triangles = meshes.flatMap(mesh => mesh.listPrimitives()).reduce((n,p) => n + (p.getIndices()?.getCount() ?? p.getAttribute("POSITION").getCount())/3, 0);
      expect(positions.length > 8 && triangles >= 36, label + ": no component mesh");
      if (component.triangles) expect(triangles === component.triangles, label + ": unexpected triangle count " + triangles);
      const bounds = [0,1,2].map(axis => {
        const v=positions.map(p=>p[axis]); return Math.max(...v)-Math.min(...v);
      });
      const b=component.bounds, expected=[b[3]-b[0], b[5]-b[2], b[4]-b[1]];
      expect(bounds.every((x,i)=>Math.abs(x-expected[i])<0.003), label + ": wrong geometry extent " + JSON.stringify({bounds,expected}));
      await page.screenshot({path:join(out,component.id+".png")});
      report.steps.push({step:component.id,label,bounds,expected,triangles});
      console.log("PASS",component.id,JSON.stringify({bounds,triangles}));
      await page.locator('[id="remodeling.export"]').first().click();
      if (component.id === "authored-two-dwellings") {
        await page.goto(url, { timeout: 120000 });
        const offer = page.locator("[data-semio-sample-offer]");
        await offer.getByRole("button", { name: "Close", exact: true }).click({ timeout: 30000 });
        const importButton = page.locator('[id$="remodeling-model.import-model"]').first();
        const [chooser] = await Promise.all([page.waitForEvent("filechooser"), importButton.click()]);
        await chooser.setFiles(path);
        await page.waitForFunction(() => [...document.querySelectorAll("[data-meshes-json]")].some(e => e.getAttribute("data-meshes-json").includes("remodeling-result")), null, {timeout:120000});
        await page.locator('[data-semio-browser-documents="saved"]').waitFor({state:"visible",timeout:120000});
        await page.reload({timeout:120000});
        await page.locator('[data-semio-browser-document-opening]').waitFor({state:"hidden",timeout:120000});
        await page.locator('[data-semio-browser-documents="saved"]').waitFor({state:"visible",timeout:120000});
        await page.waitForFunction(() => [...document.querySelectorAll("[data-meshes-json]")].some(e => e.getAttribute("data-meshes-json").includes("remodeling-result")), null, {timeout:120000});
        await page.locator('[id="remodeling.export"]').first().click();
        const restoredButton = page.locator('[id="panel:remodeling.export/remodeling-export.glb"] button').last();
        await restoredButton.waitFor({state:"visible",timeout:30000});
        await page.waitForFunction(() => {const e=document.querySelector('[id="panel:remodeling.export/remodeling-export.glb"] button'); return e && !e.disabled}, null, {timeout:60000});
        const [restored] = await Promise.all([page.waitForEvent("download", {timeout:90000}), restoredButton.click()]);
        const restoredPath = join(out,"authored-two-dwellings-reloaded.glb");
        await restored.saveAs(restoredPath);
        const again = await new NodeIO().read(restoredPath);
        const primitives = again.getRoot().listMeshes().flatMap(mesh=>mesh.listPrimitives());
        const points = primitives.flatMap(p=>{const a=p.getAttribute("POSITION"), values=[];for(let i=0;i<a.getCount();i++)values.push(a.getElement(i,[]));return values});
        const size = [0,1,2].map(axis=>{const values=points.map(p=>p[axis]);return Math.max(...values)-Math.min(...values)});
        const faces = primitives.reduce((n,p)=>n+(p.getIndices()?.getCount()??p.getAttribute("POSITION").getCount())/3,0);
        expect(size.every((x,i)=>Math.abs(x-expected[i])<0.003) && faces === component.triangles, "reimported assembly geometry differs after reload");
        report.steps.push({step:"assembly-reimported-and-reloaded",bounds:size,triangles:faces});
        console.log("PASS assembly-reimported-and-reloaded",JSON.stringify({bounds:size,triangles:faces}));
      }
    }
    const german = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "de-DE" });
    const de = await german.newPage();
    await de.goto(url, { timeout: 120000 });
    const deCombo = de.locator('[id="playground.navbar.fixture"]');
    await deCombo.waitFor({ state: "visible", timeout: 120000 });
    await deCombo.click();
    const deOptions = await de.locator('[role="option"]').allInnerTexts();
    for (const [id, names] of Object.entries(labels)) expect(deOptions.includes(names[1]), id + ": missing German label");
    report.steps.push({step:"german-labels", options:deOptions});
    console.log("PASS german-labels");
    await german.close();
  }
} catch (error) {
  report.failure = String(error.stack ?? error);
  console.error(report.failure);
  process.exitCode = 1;
} finally {
  if (page) await page.screenshot({path:join(out,"last.png")}).catch(()=>{});
  writeFileSync(join(out,"report.json"), JSON.stringify(report,null,2));
  await browser.close();
}
