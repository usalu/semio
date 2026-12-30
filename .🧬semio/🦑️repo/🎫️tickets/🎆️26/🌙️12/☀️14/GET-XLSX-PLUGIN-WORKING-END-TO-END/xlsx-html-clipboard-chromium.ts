/** 🖱️ Checks a real HTML-only browser clipboard event against the production table adapter. */
import "./xlsx-window-model-harness.ts";
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join} from "node:path";
const owner = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation", "📊️table-paste");
const base = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const playwright = createRequire(join(base, "📦️packages/🟦️typescript/package.json"))("playwright") as typeof import("playwright");
const compiled = await Bun.build({entrypoints:[join(owner,"🟦️.ts")],target:"browser"});
assert(compiled.success, String(compiled.logs));
const script = await compiled.outputs[0]!.text();
const markup = '<!doctype html><meta charset="utf-8"><input aria-label="Paste here"><script type="module">import {htmlClipboardTableTextV1} from "/adapter.js";document.addEventListener("paste",e=>{ e.preventDefault(); const data=e.clipboardData; document.documentElement.dataset.result=JSON.stringify({types:[...data.types],text:htmlClipboardTableTextV1(data.getData("text/html"),document)}); }); document.documentElement.dataset.ready="true";</script>';
const local = Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){return new URL(req.url).pathname==="/adapter.js"?new Response(script,{headers:{"content-type":"text/javascript"}}):new Response(markup,{headers:{"content-type":"text/html"}});}});
let browser: Awaited<ReturnType<typeof playwright.chromium.launch>>|undefined;
try {
  browser = await playwright.chromium.launch();
  const context = await browser.newContext();
  await context.grantPermissions(["clipboard-read","clipboard-write"],{origin:local.url.origin});
  const page = await context.newPage();
  await page.goto(local.url.href);
  await page.waitForFunction(() => document.documentElement.dataset.ready);
  await page.getByRole("textbox").focus();
  await page.evaluate(async () => {
    const html = '<table><tr><td>Ä</td><td>West</td></tr></table>';
    await navigator.clipboard.write([new ClipboardItem({"text/html":new Blob([html],{type:"text/html"})})]);
  });
  const menu = await page.evaluate(async () => {
    const adapter = "/adapter.js";
    const { htmlClipboardItemTextV1 } = await import(adapter);
    return htmlClipboardItemTextV1(navigator.clipboard, document);
  });
  assert.equal(menu, '"Ä"\t"West"');
  await page.keyboard.press(process.platform==="darwin"?"Meta+v":"Control+v");
  const receipt = await (await page.waitForFunction(() => document.documentElement.dataset.result)).jsonValue();
  const actual = JSON.parse(receipt!);
  assert.deepEqual(actual,{types:["text/html"],text:'"Ä"\t"West"'});
  console.log(actual);
} finally {
  await browser?.close();
  local.stop();
}
