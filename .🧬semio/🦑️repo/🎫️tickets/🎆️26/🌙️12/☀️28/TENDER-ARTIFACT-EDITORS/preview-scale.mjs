import {createRequire} from "node:module";
import { chromium, firefox, webkit } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { join, basename } from "node:path";
import assert from "node:assert/strict";
const dir = process.argv[2];
const server = createServer(async (req, res) => {
  try {
    const path = new URL(req.url, "http://localhost").pathname;
    if (path === "/unrelated.txt") return res.writeHead(200, {"Content-Type":"text/plain"}).end("Other site");
    const name = path.endsWith("/") ? "index.html" : basename(path);
    const type = {
      webmanifest: "application/manifest+json",
      json: "application/json",
      html: "text/html",
      css: "text/css",
      txt: "text/plain",
      js: "application/javascript",
      svg: "image/svg+xml",
    }[name.split(".").at(-1)];
    if (!type) throw Error();
    res.setHeader("content-type", type);
    res.end(await readFile(join(dir, name)));
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const url = "http://127.0.0.1:" + server.address().port;
const engine = process.env.TENDER_BROWSER || "chromium";
const browser = await { chromium, firefox, webkit }[engine].launch({
  ...(engine === "chromium" && process.env.CHROME_CHANNEL !== "bundled" ? { channel: process.env.CHROME_CHANNEL || "chrome" } : {}),
  headless: true,
});
try {
  const fixture = JSON.parse(await readFile("🧪️tests/print-range.json"));
  const items = Array.from({length:10000}, (_, index) => {
    const code = String(index + 1).padStart(5, "0");
    return {...fixture.position,code,id:"row-"+code,title:fixture.position.title + " " + code};
  });
  const doc = Buffer.from(JSON.stringify({...fixture.project,items}));
  for(const [width,height,locale] of [[1440,900,"en-GB"],[375,810,"de-CH"],[320,690,"en-GB"]]){
    const page=await browser.newPage({viewport:{width,height},locale,isMobile:width<600,hasTouch:width<600});
    page.setDefaultTimeout(7500);
    await page.goto(url);
    await page.locator("#file").setInputFiles({name:"City.tendering",mimeType:"application/json",buffer:doc});
    await page.click("[data-action=separate]");
    await page.getByText(items[0].title,{exact:true}).waitFor();
    const metrics=await page.evaluate(()=>{
      const now=performance.now();
      document.querySelector("[data-action=tab-page]").click();
      const bounds=document.querySelector(".previewRange").getBoundingClientRect();
      return [performance.now()-now,bounds.width,document.body.scrollWidth,document.querySelectorAll(".paper .line").length];
    });
    console.log(width,metrics);
    assert.equal(metrics[3],100);
    assert.ok(metrics[2]<=width+1);
    await page.screenshot({path:join(process.env.T,"🗑️generated",width+".png")});
    await page.fill("#previewRow","9999");
    await page.click("[data-action=previewGo]");
    assert.match(await page.locator(".line:focus").textContent(),/Element 09999/);
    await page.evaluate(await readFile(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8"));
    const issues = await page.evaluate(async () =>
      (await window.axe.run(document,{runOnly:{type:"tag",values:["wcag2a","wcag2aa","wcag21a","wcag21aa"]}})).violations.map(v=>[v.id,v.nodes[0].target,v.nodes[0].failureSummary]));
    assert.deepEqual(issues,[]);
    console.log("Accessibility scan passed", width);
    await page.close();
  }
}finally{await browser.close();server.close()}
