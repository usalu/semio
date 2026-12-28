import assert from "node:assert/strict";
import { launchChromium } from "../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";

type Group = Readonly<{ tag: string; members: readonly string[] }>;

/** 🪞️ Checks the authoritative Hub row and any materialized local row for a member. */
export function memberStatusMatches(hubAction: string | null, localLabel: string | null, expectedAction: string, expectedStatus: string): boolean {
  return hubAction === expectedAction && (localLabel === null || localLabel.endsWith(` · ${expectedStatus}`));
}

/** 🎛️ Drives the actual Marketplace group actions without replacing the mounted document. */
export async function proveMountedWgpuPluginGroupsV1(
  url: URL, groups: readonly Group[], options: { executablePath?: string; locale?: "en" | "de"; signal?: AbortSignal } = {},
): Promise<void> {
  const locale = options.locale ?? "en";
  const names = locale === "en"
    ? { market: "Marketplace", refresh: "Refresh Hub list", skip: "Skip", load: "Load group", reload: "Reload group", unload: "Unload group", loaded: "loaded", available: "Available", install: "Install", replace: "Reload", cancel: "Cancel" }
    : { market: "Marktplatz", refresh: "Hub-Liste aktualisieren", skip: "Überspringen", load: "Gruppe laden", reload: "Gruppe neu laden", unload: "Gruppe entladen", loaded: "geladen", available: "Verfügbar", install: "Installieren", replace: "Neu laden", cancel: "Abbrechen" };
  options.signal?.throwIfAborted();
  const browser = await launchChromium({ executablePath: options.executablePath, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", `--use-angle=${process.platform === "darwin" ? "metal" : process.platform === "win32" ? "d3d11" : "vulkan"}`] });
  const cancel = () => { void browser.close().catch(() => undefined); };
  options.signal?.addEventListener("abort", cancel, { once: true });
  try {
    options.signal?.throwIfAborted();
    const page = await browser.newPage({ locale: locale === "en" ? "en-US" : "de-DE", viewport: { width: 1440, height: 1100 } });
    const errors: string[] = [];
    let navigations = 0;
    page.on("pageerror", error => errors.push(error.message));
    page.on("framenavigated", frame => { if (frame === page.mainFrame()) navigations++; });
    const mirror = page.locator("[data-semio-wgpu-accessibility]");
    const key = (value: string) => mirror.locator(`[data-node-key=${JSON.stringify(value)}]`);
    const reveal = async (control: ReturnType<typeof page.locator>) => {
      if (await control.count()) return;
      const rect = await page.evaluate(async () => {
        const api = Reflect.get(window, "semioWgpuIntrospection");
        if (!api) throw Error("WGPU chrome introspection is unavailable for Marketplace paging");
        const dump = JSON.parse(await api.dumpChrome());
        const hit = dump.hits?.find((row: {controlId?: string}) => row.controlId === "framework.marketplace.scroll");
        if (!Array.isArray(hit?.rect) || hit.rect.length !== 4 || hit.rect[2] <= 0 || hit.rect[3] <= 0) throw Error("Marketplace scroll region is unavailable");
        return hit.rect as [number, number, number, number];
      });
      await page.mouse.move(rect[0] + rect[2] / 2, rect[1] + rect[3] / 2);
      const scroll = async (amount: number) => {
        const before = await mirror.evaluate(element => [...element.querySelectorAll("[data-node-key]")].map(node => node.getAttribute("data-node-key")).join("\n"));
        await page.mouse.wheel(0, amount);
        return page.waitForFunction(previous => [...document.querySelectorAll("[data-semio-wgpu-accessibility] [data-node-key]")].map(node => node.getAttribute("data-node-key")).join("\n") !== previous, before, {timeout: 500}).then(() => true, () => false);
      };
      for (let step = 0; step < 24 && !await control.count(); step++) if (!await scroll(-100_000)) break;
      for (let step = 0; step < 24 && !await control.count(); step++) await scroll(Math.max(100, rect[3] / 2));
      if (!await control.count()) throw Error(`Marketplace control was not found while paging: ${control}; visible ${await mirror.evaluate(element => [...element.querySelectorAll("[data-node-key]")].map(node => node.getAttribute("data-node-key")).join(","))}`);
    };
    const activate = async (control: ReturnType<typeof page.locator>, label: string) => {
      await reveal(control);
      await control.waitFor({ state: "attached", timeout: 90_000 });
      assert.equal(await control.getAttribute("aria-label"), label);
      assert.notEqual(await control.getAttribute("aria-disabled"), "true");
      await control.focus();
      await page.keyboard.press("Enter");
    };
    const continuity = async () => {
      assert.equal(navigations, 1);
      assert.equal(await page.evaluate(() => Reflect.get(window, "__semioSmokeDocument") === document), true);
      assert.deepEqual(errors, []);
    };
    const controlKey = "shell.plugin-install.cancel";
    const stagedAction = async (title: string, trigger: () => Promise<void>) => {
      await page.evaluate(({ controlKey, cancel }) => {
        const selector = `[data-node-key=${JSON.stringify(controlKey)}]`;
        const state = { seen: false, outcome: "", observer: new MutationObserver(update) };
        function update() {
          const label = document.querySelector(selector)?.getAttribute("aria-label");
          if (label === cancel) state.seen = true;
          else if (label) state.outcome = label;
        }
        if (document.querySelector(selector)) throw Error("Previous plugin operation has not cleared");
        Reflect.set(window, "__semioSmokeProgress", state);
        state.observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true });
      }, { controlKey, cancel: names.cancel });
      try {
        await trigger();
        await page.waitForFunction(() => Reflect.get(window, "__semioSmokeProgress")?.seen === true || Boolean(Reflect.get(window, "__semioSmokeProgress")?.outcome), null, { timeout: 90_000 });
        await page.waitForFunction(({ controlKey, cancel }) => document.querySelector(`[data-node-key=${JSON.stringify(controlKey)}]`)?.getAttribute("aria-label") !== cancel, { controlKey, cancel: names.cancel }, { timeout: 90_000 });
        const observed = await page.evaluate(() => {
          const { seen, outcome } = Reflect.get(window, "__semioSmokeProgress");
          return { seen, outcome };
        });
        assert.deepEqual(observed, { seen: true, outcome: "" }, `${title} must report progress and settle successfully`);
      } finally {
        if (!page.isClosed()) await page.evaluate(() => Reflect.get(window, "__semioSmokeProgress")?.observer.disconnect());
      }
    };
    await page.goto(url.href, { waitUntil: "domcontentloaded" });
    await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: 90_000 });
    assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
    await page.evaluate(() => Reflect.set(window, "__semioSmokeDocument", document));
    const skip = page.getByRole("button", { name: names.skip, exact: true });
    if (await skip.count()) await activate(skip, names.skip);
    await activate(page.getByRole("tab", { name: names.market, exact: true }), names.market);
    await stagedAction(names.refresh, () => activate(page.getByRole("treeitem", { name: names.refresh, exact: true }), names.refresh));
    await continuity();

    for (const { tag, members } of groups) {
      const base = `framework.marketplace/framework.marketplace.hub.groups.${tag}`;
      const action = (index: number) => key(`${base}::row-action::${index}`);
      const statuses = async (loaded: boolean) => {
        const deadline = Date.now() + 90_000;
        for (const id of members) {
          const hub = key(`framework.marketplace/framework.marketplace.hub.plugin.${id}::row-action::0`);
          const local = key(`framework.marketplace/framework.marketplace.plugin.${id}`);
          await reveal(hub);
          for (;;) {
            const hubLabel = await hub.count() ? await hub.getAttribute("aria-label", { timeout: 1_000 }) : null;
            const localLabel = await local.count() ? await local.getAttribute("aria-label", { timeout: 1_000 }) : null;
            if (memberStatusMatches(hubLabel, localLabel, loaded ? names.replace : names.install, loaded ? names.loaded : names.available)) break;
            if (Date.now() >= deadline) throw Error(`${tag}: ${id} did not reach ${loaded ? names.loaded : names.available}`);
            await new Promise(resolve => setTimeout(resolve, 100));
          }
        }
      };
      const staged = async (index: number, title: string, loaded: boolean) => {
        await stagedAction(tag + " " + title, () => activate(action(index), title));
        await statuses(loaded);
        await continuity();
      };
      await reveal(action(0));
      await action(0).waitFor({ state: "attached", timeout: 90_000 });
      if (await action(2).getAttribute("aria-disabled") !== "true") await staged(2, names.unload, false);
      await staged(0, names.load, true);
      await staged(1, names.reload, true);
      await staged(2, names.unload, false);
      console.log("Mounted WGPU completed " + tag + " for " + members.join(", "));
    }
  } finally {
    options.signal?.removeEventListener("abort", cancel);
    await browser.close();
  }
}
