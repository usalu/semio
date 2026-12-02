const { chromium } = require("playwright");
const { mkdir } = require("node:fs/promises");
const { join } = require("node:path");

(async () => {
  const output = join(__dirname, "🗑️generated");
  await mkdir(output, { recursive: true });
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ locale: "en", colorScheme: "dark" });
    page.on("pageerror", error => console.error(error.message));
    for (const [width, height] of [[2560,1080], [1440,900], [720,720], [390,844], [844,390], [820,1180], [320,568]]) {
      if (process.env.STAFFAGE_WIDTH && width !== Number(process.env.STAFFAGE_WIDTH)) continue;
      await page.setViewportSize({ width, height });
      await page.goto("http://localhost:6071/#/objects/used-harmonium?vp=model&view=dark-solid&scale=50", { waitUntil: "commit", timeout: 90000 });
      const stage = page.locator('[data-page="asset:used-harmonium"] [data-viewer] [data-model-stage][data-state="ready"]:visible').last();
      await stage.waitFor({ timeout: 90000 });
      await stage.locator("canvas").waitFor({ timeout: 90000 });
      const metrics = await stage.evaluate(node => {
        const bounds = node.getBoundingClientRect();
        const canvas = node.querySelector("canvas").getBoundingClientRect();
        const choices = [...node.querySelectorAll("[data-group=scale] button,[data-group=mode] button")].filter(button => button.getClientRects().length);
        const camera = node.querySelector("select");
        return { stageTop: Math.round(bounds.top), stageWidth: Math.round(bounds.width), visibleCanvas: Math.round(Math.min(innerHeight,canvas.bottom) - Math.max(0,canvas.top)), duplicateControls: choices.length, pageOverflow: document.documentElement.scrollWidth - innerWidth, camera: camera?.selectedOptions[0]?.textContent };
      });
      console.log(width, height, metrics);
      if (width === 720) {
        const camera = stage.locator("select");
        const speed = page.getByRole("combobox", { name: "Speed", exact: true }).last();
        for (const select of [camera, speed]) {
          const alignment = await select.evaluate(field => ({
            display: getComputedStyle(field).display,
            items: getComputedStyle(field).alignItems,
            height: field.getBoundingClientRect().height,
          }));
          if (alignment.display !== "inline-flex" && alignment.display !== "flex" || alignment.items !== "center" || alignment.height < 44) throw Error(`Closed select misaligned: ${JSON.stringify(alignment)}`);
        }
      }
      await page.screenshot({ path: join(output, `staffage-${width}.png`) });
      if (metrics.duplicateControls || metrics.pageOverflow || metrics.visibleCanvas < 32) throw Error("Viewport check failed");
      if (width === 720) {
        const sample = await page.evaluateHandle(() => {
          const field = document.createElement("select");
          field.setAttribute("aria-label", "Fixture");
          field.style.cssText = "position:fixed;inset:5px auto auto 5px;width:144px;min-height:44px;z-index:9999;background:var(--base)";
          for (const text of ["Side elevation", "Vollständig ausgearbeitete Architekturzeichnung im Vergleich"]) field.add(new Option(text));
          document.body.append(field);
          return field;
        });
        const field = page.getByRole("combobox", { name: "Fixture", exact: true });
        await field.focus();
        await page.keyboard.press("Space");
        await page.waitForFunction(() => document.querySelector('select[aria-label="Fixture"]')?.matches(":open"));
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("Enter");
        await page.waitForFunction(() => document.querySelector('select[aria-label="Fixture"]')?.selectedIndex === 1);

        const selected = await sample.evaluate(node => ({ index: node.selectedIndex, full: node.scrollWidth, visible: node.clientWidth, height: node.getBoundingClientRect().height }));
        await sample.evaluate(node => node.remove());
        await sample.dispose();
        if (selected.index !== 1 || selected.full > selected.visible + 1 || selected.height < 44) throw Error(`Long native selection failed: ${JSON.stringify(selected)}`);
        console.log("720px long option wraps and keyboard selection passed", selected);
      }
      if (width === 320) {
        const controls = page.locator('[data-viewer] > details > summary:visible');
        await controls.click();
        await page.getByRole("radiogroup", { name: "Representation", exact: true }).waitFor();
        await controls.click();
        const choices = page.locator('[data-section="poses"] [data-card]');
        const pose = choices.first();
        await pose.click();
        await page.waitForFunction(() => document.querySelector('[data-section="poses"] [data-card]')?.getAttribute("aria-checked") === "true");
        const clip = choices.last();
        await clip.click();
        await page.waitForFunction(() => [...document.querySelectorAll('[data-section="poses"] [data-card]')].at(-1)?.getAttribute("aria-checked") === "true");
        await page.getByRole("button", { name: "Menu", exact: true }).click();
        const menu = page.getByRole("group", { name: "Menu", exact: true });
        for (const name of ["Collections", "Compare", "Playground"]) await menu.getByRole("link", { name, exact: true }).waitFor();
        await menu.getByRole("link", { name: "All assets", exact: true }).click();
        const search = page.locator('[data-page="all"] input[type="search"]:visible');
        await search.fill("harmonium");
        await page.getByRole("link", { name: /Used Harmonium/ }).first().waitFor();
        console.log("320px Menu destinations, search, inspector, pose and clip passed");
      }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
