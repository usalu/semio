/** 🧊️ Cold-loads a shared model address and checks that its 3D canvas and camera controls respond. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium", mode = "local"] = process.argv.slice(2);
  const slow = mode === "slow";
  const software = mode === "software";
  assert(origin && (engine === "chromium" || engine === "webkit"));
  assert(!(slow || software) || engine === "chromium", "Network, CPU and WebGL controls require Chromium");
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome", ...(software && { args: ["--disable-webgl"] }) });
  try {
    for (const width of slow ? [390] : [390, 1440]) {
      const context = await browser.newContext({ viewport: { width, height: 844 }, locale: "en-US", hasTouch: width < 600 });
      try {
        const page = await context.newPage();
        if (slow) {
          const network = await context.newCDPSession(page);
          await network.send("Network.enable");
          await network.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
          await network.send("Emulation.setCPUThrottlingRate", { rate: 4 });
        }
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.addInitScript(() => {
          const observed = new Set();
          new MutationObserver(() => {
            for (const [name, selector] of [
              ["assetControls", '[aria-controls="asset-export"]'],
              ["modelStage", '[data-model-stage][data-asset="walking-commuter"]'],
              ["firstModelFrame", '[data-model-stage][data-asset="walking-commuter"][data-state="ready"]'],
            ]) {
              if (observed.has(name) || !document.querySelector(selector)) continue;
              observed.add(name);
              performance.mark(name);
            }
          }).observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-state"] });
        });
        await page.goto(new URL("#/humans/walking-commuter?vp=model", origin).href, { waitUntil: "commit" });
        const stage = page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first();
        await stage.waitFor({ timeout: 90000 });
        const timing = await page.evaluate(() => {
          const modules = performance.getEntriesByType("resource").filter(resource => new URL(resource.name).pathname.endsWith(".js"));
          const milestones = Object.fromEntries(performance.getEntriesByType("mark").filter(mark => ["assetControls", "modelStage", "firstModelFrame"].includes(mark.name)).map(mark => [mark.name, Math.round(mark.startTime)]));
          return { readyMs: Math.round(performance.now()), milestones, encodedJsBytes: modules.reduce((bytes, resource) => bytes + resource.encodedBodySize, 0) };
        });
        const canvas = stage.locator("canvas");
        const box = await canvas.boundingBox();
        assert(box && box.width > 100 && box.height > 100, "The 3D canvas must have a usable size");
        const backend = await stage.getAttribute("data-backend");
        assert(["webgl2", "software"].includes(backend));
        if (software) assert.equal(backend, "software");
        await canvas.press("3");
        await page.locator('[data-model-stage][data-asset="walking-commuter"][data-preset="plan"]:visible').first().waitFor();
        if (mode === "scale" || mode === "view") {
          const variations = mode === "scale" ? ["50", "100"] : ["thermal", "dark-line"];
          const field = mode === "scale" ? "scale" : "view";
          const stages = await page.evaluate(async ({ field, variations }) => {
            const stage = document.querySelector('[data-model-stage][data-asset="walking-commuter"]');
            const transitions = [];
            const observer = new MutationObserver(() => {
              const { state, preset } = stage.dataset;
              const current = [stage.dataset[field], state, preset];
              if (String(current) !== String(transitions.at(-1))) transitions.push(current);
            });
            observer.observe(stage, { attributes: true, attributeFilter: [`data-${field}`, "data-state", "data-preset"] });
            try {
              for (const value of variations) {
                location.hash = `#/humans/walking-commuter?vp=model&cam=plan&${field}=${value}`;
                const deadline = Date.now() + 45000;
                while (!transitions.some(state => state[0] === value && state[1] === "ready" && state[2] === "plan")) {
                  if (Date.now() > deadline) throw new Error(JSON.stringify(transitions));
                  await new Promise(resolve => setTimeout(resolve, 50));
                }
              }
              return transitions;
            } finally { observer.disconnect(); }
          }, { field, variations });
          assert(stages.some(state => state[0] === variations[0] && state[1] === "preparing"));
        }
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, width, slow, backend, ...timing }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
