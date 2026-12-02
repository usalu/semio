import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { chromium, firefox, webkit } from "playwright";
const ticket = path.dirname(fileURLToPath(import.meta.url));
const ui = path.resolve("🧰️framework/🔨️modules/🖱️ui");
const cssFile = path.join(ui,"🎨️styling/🖌️ui/🎨️.css");
const compiler = await compile(await readFile(cssFile,"utf8"), {base:path.dirname(cssFile),onDependency(){}});
const samples = await Promise.all(["🔝️Navbar","💬️Dialog","🗨️Popover","🪢️SharedBorderRow"].map(name=>readFile(path.join(ui,"🧱️elements",name,"🟦️.tsx"),"utf8")));
const css = compiler.build(new Scanner({sources:[]}).scanFiles(samples.map(content=>({content,extension:"tsx"}))));
const script = await build({entryPoints:[path.join(ticket,"shared-preview.tsx")],bundle:true,format:"iife",write:false,jsx:"automatic",alias:{"shared-elements": path.join(ui,"🧱️elements")},define:{"process.env.NODE_ENV":'"production"'}});
const cases = JSON.parse(await readFile(path.join(ticket,"shared-viewports.json"),"utf8"));
const engine = process.argv[2] ?? "chromium";
const launcher = {chromium, firefox, webkit}[engine];
if (!launcher) throw new Error("Unknown browser engine "+engine);
let browser;
const firefoxData = path.join(ticket,"🗑️generated","firefox-data");
const firefoxCache = path.join(ticket,"🗑️generated","firefox-cache");
if (engine === "firefox") await Promise.all([firefoxData,firefoxCache].map(dir=>mkdir(dir,{recursive:true})));
const launchOptions = engine === "firefox" ? {env:{...process.env,MOZ_APP_DATA:firefoxData,MOZ_LOCAL_APP_DATA:firefoxCache}} : {};
try { browser = await launcher.launch(launchOptions); } catch (error) {
  if (engine !== "chromium") throw error;
  browser = await chromium.launch({channel:"chrome"});
}
try {
  for (const {width,height,locale,rail} of cases) {
    const compactWebKit = engine === "webkit" && Math.min(width, height) <= 568;
    const page = await browser.newPage({
      viewport:{width,height}, locale,
      ...(compactWebKit && {isMobile:true,hasTouch:true,deviceScaleFactor:2})
    });
    page.on("pageerror",error=>console.error(error));
    await page.route("http://shared.test/**", async route => {
      const pathname = decodeURIComponent(new URL(route.request().url()).pathname);
      if (pathname === "/") {
        await route.fulfill({contentType:"text/html", body:'<html lang="'+locale+'" dir="'+(locale==="ar"?"rtl":"ltr")+'"><meta name="viewport" content="width=device-width, initial-scale=1"><div id="app"></div></html>'});
      } else if (pathname.startsWith("/🖼️assets/") && !pathname.includes("..")) {
        const file = path.join(path.dirname(ui), pathname.slice(1));
        await route.fulfill({path:file});
      } else {
        await route.abort();
      }
    });
    await page.goto("http://shared.test/");
    await page.addStyleTag({content:css});
    assert.ok(await page.evaluate(async ()=>(await document.fonts.load("14px Anta")).length>0));
    const approvalLabelWidth = await page.evaluate(() => {
      const canvas = document.createElement("canvas").getContext("2d");
      canvas.font = "12px Anta";
      return Math.max(...["Deny", "Approve Once", "Approve for Session", "Ablehnen", "Einmal genehmigen", "Für Sitzung genehmigen"].map(label=>canvas.measureText(label).width));
    });
    assert.ok(approvalLabelWidth <= 12 * 12, `approval labels need ${approvalLabelWidth}px`);
    await page.addScriptTag({content:script.outputFiles[0].text});
    assert.equal((await page.getByRole("button",{name:"Save",exact:true}).textContent())?.trim(), "Save");
    const fieldLabel = page.locator('label[for="representation"]');
    assert.ok(await fieldLabel.evaluate(el=>el.scrollWidth <= el.clientWidth));
    const band = page.locator('[data-slot="navbar-band"]');
    await band.waitFor();
    assert.equal(await band.evaluate(el=>el.scrollWidth>el.clientWidth),rail);
    for (const name of ["Kit","Settings","Representation","Viewpoint"]) {
      const control = page.getByRole("button",{name,exact:true});
      if (compactWebKit) await control.tap();
      else await control.click();
    }
    const documentWidth = await page.evaluate(()=>document.documentElement.scrollWidth);
    assert.ok(documentWidth <= width, `navigation overflowed ${width}px by ${documentWidth - width}px`);
    await page.getByRole("button",{name:"Dialog",exact:true}).click();
    const modal = page.getByRole("dialog");
    const rect = await modal.boundingBox();
    assert.ok(rect && rect.y>=0 && rect.y+rect.height<=height,JSON.stringify(rect));
    await modal.getByRole("button",{name:"Accept"}).click();
    await page.getByRole("button",{name:"Popover",exact:true}).click();
    const pop = page.getByRole("dialog");
    const box = await pop.boundingBox();
    assert.ok(box && box.x>=7 && box.y>=7 && box.x+box.width<=width-7 && box.y+box.height<=height-7);
    await pop.getByText("Option 45",{exact:true}).click();
    const themes = await page.evaluate(() => ["light", "dark"].map(theme => {
      const host = document.createElement("section");
      host.className = theme;
      host.setAttribute("data-ui-theme",theme);
      host.style.setProperty(`--theme-${theme}-chrome-accent`, "rgb(24, 127, 105)");
      host.style.setProperty(`--theme-${theme}-chrome-accent-foreground`, "rgb(248, 246, 235)");
      const input = document.createElement("input");
      input.type = "checkbox";
      host.append(input);
      document.body.append(host);
      const style = getComputedStyle(input);
      const result = [style.colorScheme, style.accentColor, getComputedStyle(input, "::selection").color];
      host.remove();
      return result;
    }));
    for (const [index,theme] of ["light", "dark"].entries()) {
      assert.deepEqual(themes[index],[theme,"rgb(24, 127, 105)","rgb(248, 246, 235)"]);
    }
    await page.close();
    console.log("Passed", engine, width, height, locale);
  }
} finally { await browser.close(); }
