/** 🎭️ Verifies direct model startup and actual emoji rendering in both browser engines. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { chromium, webkit } = require("playwright");

const [baseline, candidate] = process.argv.slice(2);
assert(baseline && candidate, "Pass reference and candidate base URLs");
const selector = '[data-model-stage][data-asset="walking-commuter"][data-state="ready"]';
const isCompleteFace = (url) => {
  const path = decodeURIComponent(new URL(url).pathname);
  return path.includes("/😀️noto-emoji/🌐️complete/📖️regular/") && path.endsWith(".woff2");
};

async function render(browser, origin, width, locale, variant) {
  const page = await browser.newPage({ viewport: { width, height: 844 }, locale, hasTouch: width < 600 });
  if (process.env.TEST_PALETTE_SOURCE === "1") {
    const source = readFileSync("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎨️palette/🎨️.css", "utf8");
    const range = source.match(/@font-face\s*\{\s*font-family:\s*"Noto Emoji";[^}]*unicode-range:\s*([^;]+);/u)?.[1];
    if (variant === "candidate") assert(range);
    await page.route(/\/assets\/[^/]+\.css$/u, async (route) => {
      const response = await route.fetch();
      const body = await response.text();
      const headers = response.headers();
      delete headers["content-encoding"];
      delete headers["content-length"];
      const css = variant === "candidate"
        ? body.replace(/@font-face\{[^}]*font-family:Noto Emoji;[^}]*\}/u, (font) => font.slice(0, -1) + ";unicode-range:" + range + "}")
        : body;
      await route.fulfill({ status: response.status(), headers, body: css });
    });
  }
  const requests = [];
  page.on("request", (request) => { if (isCompleteFace(request.url())) requests.push(request.url()); });
  try {
    await page.goto(new URL("/#/humans/walking-commuter?vp=model", origin).href, { waitUntil: "commit" });
    await page.locator(selector).filter({ visible: true }).first().waitFor({ timeout: 90000 });
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
    const startupRequests = requests.length;
    await page.evaluate(() => {
      const probe = document.createElement("span");
      probe.id = "emoji-coverage-probe";
      probe.textContent = "😀 🧑‍🚀 1️⃣ 🇨🇭";
      probe.style.cssText = "position:fixed;inset:90px auto auto 15px;z-index:2147483647;font:32px 'Noto Emoji',sans-serif;color:#000;background:#fff";
      document.body.append(probe);
    });
    const text = await page.locator("#emoji-coverage-probe").screenshot();
    const emojiLoaded = await page.evaluate(() => [...document.fonts].some((font) => font.family === "Noto Emoji" && font.status === "loaded"));
    assert(emojiLoaded, "The complete face still loads when an emoji needs it");
    assert.equal(requests.length, 1, "Complete face requested exactly once after rendering emoji");
    return { startupRequests, text };
  } finally { await page.context().close(); }
}

(async () => {
  const rows = [];
  for (const [engine, options] of [[chromium, { channel: "chrome" }], [webkit, {}]]) {
    const browser = await engine.launch(options);
    try {
      for (const [width, locale] of [[390, "en-US"], [1440, "de-CH"]]) {
        const before = await render(browser, baseline, width, locale, "reference");
        const after = await render(browser, candidate, width, locale, "candidate");
        assert.equal(after.startupRequests, 0, "Text-only model startup skips the complete face");
        assert(before.text.equals(after.text), "Emoji pixels match the full face without CSS range limits");
        rows.push({ engine: engine.name(), width, locale, before: before.startupRequests, after: after.startupRequests, identicalEmojiPixels: true });
      }
    } finally { await browser.close(); }
  }
  console.log(JSON.stringify(rows, null, 2));
})().catch((error) => { console.error(error); process.exitCode = 1; });
