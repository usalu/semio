import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const output = join(import.meta.dirname, "🗑️generated");
const observe = process.env.BIM_PROBE_MODE === "observe";
const uiCapacity = process.env.BIM_PROBE_ERROR === "ui-capacity";
const decodeCustody = process.env.BIM_PROBE_ERROR === "decode-custody";
const scope = uiCapacity ? "-ui-capacity" : decodeCustody ? "-decode-custody" : process.env.BIM_PROBE_ERROR === "branches" ? "-branches" : "";
const variant = `${scope}${observe ? "-observed" : ""}`;
const literal = uiCapacity ? "ui-node-list.admission" : decodeCustody ? "native decode continuation has unresolved Work outside its resident receiving frame and Source" : "original effect producer or receipt changed";
const modifiedWasm = Bun.file(join(output, `bim-wasm-authority-probe${variant}.wasm`));
assert.ok(await modifiedWasm.exists());
const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch: () => new Response(modifiedWasm, { headers: { "Content-Type": "application/wasm", "Access-Control-Allow-Origin": "*" } }),
});

const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 } });
  const messages: string[] = [];
  page.on("console", message => {
    const text = message.text();
    if (text.startsWith("[BIM authority") || message.type() === "error") messages.push(text);
  });
  page.on("pageerror", error => messages.push(String(error.stack ?? error)));
  page.on("requestfailed", request => messages.push(`${request.failure()?.errorText} ${request.url()}`));
  await page.route(href => href.pathname.endsWith("/semio_hub_bim_component.core.wasm"), route => route.fulfill({ status: 307, headers: { Location: new URL("probe.wasm", server.url).href } }));
  if (observe) {
    await page.route(href => href.pathname.endsWith("/semio_hub_bim_component.js"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const site = "'report-fault': exports0['31'],";
      assert.equal(body.split(site).length, 2);
      const procedure = `'report-fault': (marker, offset) => {
  const observations = globalThis.__bimAuthority ??= { seen: new Set(), latest: 0, count: 0 };
  if (marker === -4001) {
    observations.sourceMask = offset;
    return;
  }
  if (marker === -4000) {
    observations.latest = offset;
    observations.count++;
    if (!observations.seen.has(offset)) {
      observations.seen.add(offset);
      console.debug("[BIM authority-ref]", offset, observations.count, JSON.stringify(globalThis.__bimAuthorityInput), "source mask", observations.sourceMask, new Error("authority refusal site").stack);
    }
    return;
  }
  if (observations.latest && marker >= 0 && offset > 0 && offset <= 1024 && marker + offset <= memory0.buffer.byteLength) {
    const report = new TextDecoder().decode(new Uint8Array(memory0.buffer, marker, offset));
    if (report.includes(${JSON.stringify(literal)})) {
      console.debug("[BIM authority-fault]", observations.latest, observations.count, new Error(report).stack);
    }
  }
  return exports0['31'](marker, offset);
},`;
      await route.fulfill({ response, body: body.replace(site, procedure) });
    });
  }
  await page.route(href => decodeURIComponent(href.pathname).endsWith("/🏬️bim/🌉️bridge.js"), async route => {
    const response = await route.fetch();
    const body = await response.text();
    const entry = "export async function createActorApi(";
    const start = body.indexOf(entry);
    assert.ok(start >= 0);
    const capture = 'catch (failure) { console.debug("[BIM authority]", failure?.stack ?? String(failure));';
    let instrumented = "Error.stackTraceLimit = 80;\n" + body.slice(0, start) + body.slice(start).replaceAll("catch (failure) {", capture);
    if (decodeCustody) {
      const poll = "poll: (events, commandPage, coldPairPage, budget) => exclusive(async () => {";
      assert.equal(instrumented.split(poll).length, 2);
      instrumented = instrumented.replace(poll, poll + `
      globalThis.__bimAuthorityInput = { actorId, events: events.map(({ kind, payload }) => ({ kind, surface: payload?.surface?.surface, schema: payload?.schema, action: payload?.action })), commandPage: Boolean(commandPage), coldPairPage: Boolean(coldPairPage) };
      `);
    }
    await route.fulfill({ response, body: instrumented });
  });
  const url = process.env.BIM_SMOKE_URL ?? `http://127.0.0.1:6302/?example=${uiCapacity ? "house" : "demo"}`;
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert.ok(response?.ok());
  if (!uiCapacity) {
    try {
      await page.locator("canvas").first().waitFor({ timeout: Number(process.env.BIM_PROBE_CANVAS_WAIT ?? "22000") });
      await page.locator('button[id="framework.window.bimEditWorld.measures.unfold"]').click({ timeout: 5000 });
      await page.getByRole("button", { name: "Export", exact: true }).first().click({ timeout: 5000 });
    } catch (error) {
      messages.push(String(error));
    }
  }
  await page.waitForTimeout(Number(process.env.BIM_PROBE_WAIT ?? "42000"));
  const state = await page.evaluate(() => ({ canvases: document.querySelectorAll("canvas").length, text: document.body.innerText.slice(0, 1000) }));
  await writeFile(join(output, `bim-wasm-authority-capture${variant}.json`), JSON.stringify({ state, messages }, null, 2));
  for (const message of messages.slice(-6)) console.log(message);
  console.log(state);
  if (decodeCustody) assert.ok(messages.some(message => message.startsWith("[BIM authority-ref]")), "Decoder refusal branch was not reached");
} finally {
  await browser.close();
  server.stop(true);
}
