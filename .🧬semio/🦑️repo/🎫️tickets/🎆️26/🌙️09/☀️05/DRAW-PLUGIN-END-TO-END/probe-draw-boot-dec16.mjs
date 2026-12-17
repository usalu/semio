/** 🔎️ Observes Draw startup on the served editor and logs window refresh and guest patch boundaries. */
import { chromium } from "playwright";

const url = new URL(process.argv[2]);
url.searchParams.set("plugin", "draw");
const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const page = await browser.newPage({ locale: "en", viewport: { width: 1600, height: 1000 } });
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => {});
  const hooks = [
    ["🔁️contributions-refresh/", "const sectionRequest =", 'console.debug("draw-probe request", JSON.stringify({mounted:[...mountedIds], windows:windowInstances.map(x=>[x.id,x.windowKindId]), scope:scope.kind, requests:request?.windows})); const sectionRequest ='],
    ["🔁️contributions-refresh/", "treeWindowSchedulerRef.current.markCovered(", 'console.debug("draw-probe response", JSON.stringify({generation,latest:refreshGenerationRef.current,windows:response.windows?.map(x=>[x.key,x.hash,x.value?.key,x.value?.component?.kind,x.value?.children?.map(c=>[c.key,c.component?.kind])]),effects:response.requestedEffects?.map(x=>x.kind)})); treeWindowSchedulerRef.current.markCovered('],
    ["🪝️wire-codec/", "if (effects.length) console.warn", 'if (uiPatches.length) console.debug("draw-probe patches", JSON.stringify(uiPatches.map(p=>[p.surface?.surface,p.ops?.length]))); if (false) console.warn'],
  ];
  await page.route(address => hooks.some(([path]) => decodeURIComponent(address.pathname).includes(path)), async route => {
    const response = await route.fetch();
    const pathname = decodeURIComponent(new URL(route.request().url()).pathname);
    let body = await response.text();
    for (const [path, anchor, replacement] of hooks) {
      if (pathname.includes(path)) body = body.replace(anchor, replacement);
    }
    await route.fulfill({ response, body });
  });
  page.on("console", message => {
    if (message.text().includes("draw-probe") || message.type() === "error") console.log(message.type(), message.text());
  });
  page.on("pageerror", error => console.log("page error", String(error)));
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  for (let sample = 0; sample < 3; sample++) {
    console.log("state", await page.evaluate(() => ({
      ready: document.documentElement.dataset.semioOsReady,
      windows: Array.from(document.querySelectorAll("[data-surface-role]"), node => [{ ...node.dataset }, node.innerHTML.slice(0, 400)]),
      canvases: document.querySelectorAll("canvas").length,
      catalog: globalThis.__semioOsCatalogProbe,
      crossings: globalThis.__semioCrossingCensus,
    })));
    await new Promise(resolve => setTimeout(resolve, 3000));
  }
} finally {
  await browser.close();
}
