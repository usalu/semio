import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const trace = process.env.WFC_BROWSER_RUN ?? "wfc-browser-solve";
assert.match(trace, /^[a-z0-9-]+$/u);
const bootTimeout = Number(process.env.WFC_BROWSER_BOOT_MS ?? 120000);
assert.ok(Number.isInteger(bootTimeout) && bootTimeout > 0 && bootTimeout <= 240000);
const output = new URL("./🗑️generated/" + trace + "/", import.meta.url);
await mkdir(output, { recursive: true });
const browser = await chromium.launch();
const pages = [
  { locale: "en-US", preview: "Preview", actions: /^Actions/u, solve: "Solve", collapsed: "Collapsed" },
  
];
let failures = 0;
try {
  for (const { locale, preview, actions, solve, collapsed } of pages) {
    const context = await browser.newContext({ locale });
    await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    const page = await context.newPage();
    await page.route("**/*", async route => {
      if (decodeURI(route.request().url()).includes("/🧵️shard/🟨️shard-worker.js")) {
        const response=await route.fetch(), text=await response.text();
        const first="let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);";
        const next="result = await actor.api.poll([], undefined, undefined, msg.budget);";
        const log='if(result.uiPatches?.length)console.info("WATCH-GUEST "+JSON.stringify({id:requestId,events:admitted.map(e=>e.kind),patches:result.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        if(!text.includes(first)||!text.includes(next))console.error("worker instrumentation did not match");else console.log("worker instrumentation installed");
        const frame="polls.push(await actor.api.poll(batch, undefined, undefined, result.budget));"; const frameAfter='const frameResult=await actor.api.poll(batch, undefined, undefined, result.budget);if(frameResult.uiPatches?.length)console.info("WATCH-FRAME "+JSON.stringify(frameResult.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))));polls.push(frameResult);'; return route.fulfill({response,body:text.replace(first,first+log).replace(next,next+log).replace(frame,frameAfter)});
      }      if (decodeURI(route.request().url()).includes("/📬️request-transport/🟦️.ts")) {
        const response=await route.fetch(), text=await response.text();
        const before="if (message.ok) entry.resolve(message.value);";
        const inject='if(message.ok && Array.isArray(message.value?.uiPatches) && message.value.uiPatches.length)console.info("WATCH-TRANSPORT "+JSON.stringify({id:message.requestId,kind:entry.kind,patches:message.value.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        if(!text.includes(before))console.error("transport instrumentation did not match");else console.log("transport instrumentation installed");
        return route.fulfill({response,body:text.replace(before,inject+before)});
      }      if (decodeURI(route.request().url()).includes("/🧵️turn-dispatch/🟦️.ts")) {
        const response=await route.fetch(), text=await response.text();
        const before="noteCrossingCensusV1(payload.commandPage ?";
        const inject='console.info("WATCH-RAW "+JSON.stringify({events:payload.events.map(e=>e.kind),patches:result.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        const second="for (const turn of settled.turns) noteCrossingCensusV1";
        const secondAfter='for (const turn of settled.turns) {console.info("WATCH-LIFECYCLE "+JSON.stringify({kind,patches:turn.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));noteCrossingCensusV1';
        let body=text.replace(before,inject+before);
        body=body.replace(second,secondAfter).replace('}], turn);\n          payload.resolve(settled);','}], turn);}\n          payload.resolve(settled);');
        if(body===text)console.error("dispatch instrumentation did not match");else console.log("dispatch instrumentation installed");
        return route.fulfill({response,body});
      }      if (decodeURI(route.request().url()).includes("/🧺️handle-ui-intake/🟦️.ts")) {
        const response = await route.fetch(), text = await response.text();
        const before = "for (const round of uiPatchAdmissionRoundsV1(surfaceIds))";
        if (!text.includes(before)) console.error("turn instrumentation did not match");
        else console.log("turn instrumentation installed");
        return route.fulfill({response,body:text.replace(before,'console.info("WATCH-TURN "+JSON.stringify(turn.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))));'+before)});
      }
      if (!decodeURI(route.request().url()).includes("/🧵️retained/🖼️surface/")) return route.continue();
      const response = await route.fetch(), text = await response.text();
      const before = 'if (this.#closing || this.#patch || base !== source.view.revision || next <= base)';
      const after = 'console.info("WATCH-BEGIN "+JSON.stringify({identity:this.identity,closing:this.#closing,patch:!!this.#patch,base,current:source.view.revision,next}));if (this.#closing || this.#patch || base !== source.view.revision || next <= base)';
      if (!text.includes(before)) { console.error("surface instrumentation did not match"); return route.fulfill({response}); }
      console.log("surface instrumentation installed");
      return route.fulfill({response,body:text.replace(before,after)});
    });
    const errors = [];
    const messages = [];
    const resources = [];
    const streamFrames = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
      if (messages.length < 10000 && /WATCH-|reactor more-work|surface-reconcile|toolRunStart/u.test(message.text())) messages.push([message.type(), message.text().slice(0, 10000)]);
    });
    page.on("response", response => {
      if (decodeURI(response.url()).includes("🔌️plugin-modules/") || response.status() >= 400) {
        resources.push({ url: response.url(), status: response.status() });
      }
    });
    page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
    page.on("worker", worker => messages.push(["worker", worker.url()]));
    page.on("websocket", socket => {
      if (new URL(socket.url()).pathname !== "/semio-stream-mux") return;
      socket.on("framereceived", ({ payload }) => {
        if (streamFrames.length < 20) streamFrames.push(String(payload));
      });
      socket.on("socketerror", error => errors.push(String(error)));
    });
    try {
      await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 20000 });
      const panel = page.getByRole("tabpanel", { name: preview, exact: true }).filter({ visible: true }).first();
      const introduction = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
      await panel.or(introduction).first().waitFor({ state: "visible", timeout: bootTimeout });
      if (await introduction.isVisible()) await introduction.click();
      await panel.getByRole("button", { name: actions }).first().click({ timeout: 15000 });
      await panel.getByRole("button", { name: solve, exact: true }).first().click({ timeout: 15000 });
      await page.getByText(collapsed, { exact: true }).filter({ visible: true }).first().waitFor({ timeout: 20000 });
      assert.ok(resources.some(response => response.status === 200 && decodeURI(response.url).includes("🀄️wfc/") && /[.]wasm(?:[?]|$)/u.test(response.url)), "the browser loaded WFC WebAssembly");
      console.log(locale + " WFC 3D solve reached " + collapsed);
    } catch (error) {
      failures++;
      console.error(locale, String(error));
    } finally {
      const text = await page.locator("body").innerText({ timeout: 3000 }).catch(() => "");
      await writeFile(new URL(locale + ".json", output), JSON.stringify({ text, errors, messages, resources, streamFrames }, null, 2));
      await page.screenshot({ path: fileURLToPath(new URL(locale + ".png", output)), timeout: 8000 }).catch(() => {});
      await context.close();
    }
  }
} finally {
  await browser.close();
}
process.exitCode = failures > 0 ? 1 : 0;
