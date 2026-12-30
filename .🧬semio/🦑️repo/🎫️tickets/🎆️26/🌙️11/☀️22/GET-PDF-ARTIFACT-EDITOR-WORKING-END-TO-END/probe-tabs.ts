import { session, chromium, reload, out } from "./journey-kit.ts";

/** 🔬️ Which tab-to-tab path breaks an idle tab: `relay` mutes the per-document channel, `notice` the folder channel. Usage: PDF_PANE_URL=<site> PDF_JOURNEY_OUT=<name> bun <this> <none|relay|notice|both> */
const mute = process.argv[2] ?? "none";
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  const prefixes = mute === "relay" ? ["semio-doc-"] : mute === "notice" ? ["semio.backbone"] : mute === "both" ? ["semio-doc-", "semio.backbone"] : [];
  const prefix = prefixes.length > 0;
  if (prefix) await context.route("**/*.js", async route => {
    const response = await route.fetch(), body = await response.text();
    if (!body.includes("BroadcastChannel")) return route.fulfill({ response });
    await route.fulfill({ response, body: `{ const set = Object.getOwnPropertyDescriptor(BroadcastChannel.prototype, "onmessage").set; Object.defineProperty(BroadcastChannel.prototype, "onmessage", { configurable: true, set(value) { if (!${JSON.stringify(prefixes)}.some(p => this.name.startsWith(p))) set.call(this, value); else console.log("muted " + this.name); } }); }\n${body}` });
  });
  if (process.env.SAME_ACTOR) await context.addInitScript(() => { Math.random = () => 0.123456789; });
  const first = await session(browser, "en-US", `probe-first-${mute}`, undefined, { context });
  await first.page.waitForTimeout(4000);
  await first.insertText("From the first", "1");
  await first.page.waitForTimeout(5000);
  const second = await session(browser, "en-US", `probe-second-${mute}`, undefined, { context });
  await second.shows("From the first", 60_000);
  console.log("first faults before second edit", JSON.stringify(first.faults.slice(0, 3)));
  await second.insertText("From the second", "1");
  await second.page.waitForTimeout(8000);
  console.log("first faults after idle", JSON.stringify(first.faults.filter(f => !/DEBUGREFUSE/.test(f)).slice(0, 4)));
  console.log("first shows second:", await first.shows("From the second", 15_000).catch(e => String(e).slice(0, 100)));
  console.log("first conflict band:", await first.page.locator("[data-semio-tab-conflict]").count());
  console.log("first band text:", await first.page.locator("[data-semio-tab-conflict]").textContent({ timeout: 1000 }).catch(() => null));
  console.log("insert in first:", await first.insertText("First again", "1").then(() => "sent", e => String(e).slice(0, 150)));
  await first.page.waitForTimeout(5000);
  console.log("first shows own:", await first.shows("First again", 10_000).catch(e => String(e).slice(0, 100)));
  console.log("first band after own edit:", await first.page.locator("[data-semio-tab-conflict]").textContent({ timeout: 20_000 }).catch(() => null));
  console.log("first accepts a second input:", await first.insertText("Still typing", "1").then(async () => first.shows("Still typing", 10_000), e => String(e).slice(0, 150)));
  console.log("first faults end", JSON.stringify(first.faults.filter(f => !/DEBUGREFUSE/.test(f)).slice(0, 5)));
  await reload(second.page);
  console.log("after reload of the second tab, shows both:", (await second.pageText()).includes("From the second"), (await second.pageText()).includes("First again"));
  console.log("second faults", JSON.stringify(second.faults.filter(f => !/DEBUGREFUSE/.test(f)).slice(0, 3)), "out", out);
} finally { await browser.close(); }
