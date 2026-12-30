import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
const root = process.cwd();
const { serveStaticSite, closeStaticSite } = await import(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"));
const { server, origin } = await serveStaticSite(process.argv[2]!);
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const page = await (await browser.newContext({ locale: "en-US" })).newPage();
  page.on("pageerror", e => console.log("PAGEERROR", e.stack ?? e.message));
  page.on("console", m => { if (m.type() === "error" || m.type() === "warning") console.log("CONSOLE", m.type(), m.text().slice(0, 1500), JSON.stringify(m.location())); });
  page.on("response", r => { if (r.status() >= 400) console.log("HTTP", r.status(), r.url()); });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Debugger.enable");
  if (process.argv[3] === "pause") {
    await cdp.send("Debugger.setPauseOnExceptions", { state: "all" });
    let count = 0;
    cdp.on("Debugger.paused", async (ev: any) => {
      const d = ev.data?.description ?? "";
      if (/not iterable/.test(d) && count++ < 3) {
        console.log("PAUSED", d);
        for (const f of ev.callFrames.slice(0, 8)) {
          console.log(" frame", f.functionName, f.url, f.location.lineNumber + 1, f.location.columnNumber);
        }
        const top = ev.callFrames[0];
        for (const s of top.scopeChain.filter((s: any) => s.type === "local" || s.type === "block")) {
          const props = await cdp.send("Runtime.getProperties", { objectId: s.object.objectId, ownProperties: true });
          console.log("  locals", props.result.map((p: any) => `${p.name}=${p.value?.description ?? p.value?.value ?? p.value?.type}`.slice(0, 120)).join(" | "));
        }
      }
      await cdp.send("Debugger.resume").catch(() => {});
    });
  }
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 45_000 }).then(() => console.log("READY"), () => console.log("NOT READY"));
  console.log("BODY", (await page.locator("body").innerText()).slice(0, 600).replaceAll("\n", " / "));
} finally { await browser.close(); await closeStaticSite(server); }
