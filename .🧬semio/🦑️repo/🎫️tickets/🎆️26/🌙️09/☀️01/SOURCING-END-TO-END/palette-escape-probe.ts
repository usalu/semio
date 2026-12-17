import { awaitBeacon, chromium, dismissIntroduction, out, session, url, writeFile } from "./journey-kit.ts";

const browser = await chromium.launch();
const { context, page, eventually } = await session(browser, "en");
try {
  await page.addInitScript(() => {
    const observations: unknown[] = [];
    const trace = (layer: string, event: Event, stack?: string) => {
      if (!(event instanceof KeyboardEvent) || event.key !== "Escape") return;
      const element = event.target instanceof Element ? event.target : null;
      const current = document.activeElement;
      observations.push({
        layer,
        target: element?.id,
        role: element?.getAttribute("role"),
        current: current?.id,
        prevented: event.defaultPrevented,
        stack: stack?.split("\n").slice(1, 5),
        portals: [...document.querySelectorAll("[data-dialog-token]")].map(portal => ({
          token: portal.getAttribute("data-dialog-token"), boundary: portal.getAttribute("data-dialog-boundary"), inert: portal.closest("[inert]") !== null,
        })),
      });
    };
    (window as unknown as { __paletteEscape: unknown[] }).__paletteEscape = observations;
    window.addEventListener("keydown", event => trace("window capture", event), true);
    document.addEventListener("keydown", event => trace("document capture", event), true);
    document.addEventListener("keydown", event => trace("document bubble", event));
    for (const method of ["preventDefault", "stopPropagation", "stopImmediatePropagation"] as const) {
      const original = Event.prototype[method];
      Event.prototype[method] = function (this: Event) {
        trace(method, this, new Error().stack);
        return original.call(this);
      };
    }
  });
  const result = await page.goto(url);
  if (!result?.ok() || !(await awaitBeacon(page, Date.now() + 180_000))?.startsWith("ready")) throw new Error("Sourcing did not reach ready state");
  await dismissIntroduction(page);
  const input = page.getByRole("dialog").locator('[id$="ui.search.input"]');
  const results: Array<{ query: string; closed: boolean }> = [];
  for (const query of ["stock", "", "stock"]) {
    await page.locator("body").click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("ControlOrMeta+p");
    await eventually(async () => {
      if (!(await input.isVisible()) || !(await input.evaluate(element => element === document.activeElement))) throw new Error("Palette is not ready");
    });
    if (query) {
      await input.fill(query);
      await page.getByRole("option", { name: "Stock From Catalogue", exact: true }).waitFor();
    }
    await page.keyboard.press("Escape");
    const closed = await input.waitFor({ state: "hidden", timeout: 5000 }).then(() => true, () => false);
    results.push({ query, closed });
    if (!closed) await page.getByRole("dialog").locator('[data-slot="dialog-close"]').click().catch(() => undefined);
  }
  const events = await page.evaluate(() => (window as unknown as { __paletteEscape: unknown[] }).__paletteEscape);
  await writeFile(`${out}/palette-escape-probe.json`, JSON.stringify({ results, events }, null, 2));
} finally {
  await context.close();
  await browser.close();
}
