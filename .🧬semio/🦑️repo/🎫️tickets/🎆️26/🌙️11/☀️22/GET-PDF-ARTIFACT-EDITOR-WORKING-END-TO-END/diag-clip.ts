import { chromium, session, fixtures } from "./journey-kit.ts";
import { join } from "node:path";

/** 🔬️ Diagnostic driver: dumps where Paste and Set Page Label are offered after opening and selecting content.pdf. */
const browser = await chromium.launch({ args: ["--in-process-gpu"] });
try {
  const pane = await session(browser, "en-US", "diag-clip", { width: 2400, height: 1000 });
  const opened = await pane.open(join(fixtures, "content.pdf"));
  console.log(JSON.stringify(opened));
  await pane.page.waitForTimeout(3000);
  const dump = (label: string) => pane.page.evaluate(label => {
    const hit = [...document.querySelectorAll("[id]")].filter(e => /paste|set-page-label|setPageLabel|\.copy|action\.copy/iu.test(e.id)).map(e => `${e.tagName} ${e.id} | in=${e.closest("[data-slot]")?.getAttribute("data-slot") ?? ""} win=${e.closest("[data-window-id]")?.getAttribute("data-window-id") ?? ""}`);
    return `${label}: ${hit.length}\n${hit.slice(0, 40).join("\n")}`;
  }, label);
  console.log(await dump("before-select"));
  const rows = pane.page.locator('[id^="window:pdf.text-layer/pdf-text-layer-p"]').filter({ hasText: "Rich Fixture Helvetica" });
  await rows.first().click();
  await pane.page.waitForTimeout(1500);
  console.log("copy:", await pane.press("copy"));
  await pane.page.waitForTimeout(1500);
  console.log(await dump("after-copy"));
  console.log("paste:", await pane.press("paste"));
  await pane.page.waitForTimeout(1500);
  console.log(await dump("after-paste-press"));
  console.log("isCommand paste", await pane.isCommand("paste"), "label", await pane.isCommand("set-page-label"));
  console.log("label:", await pane.press("set-page-label"));
  await pane.page.waitForTimeout(1500);
  console.log(await pane.page.evaluate(() => [...document.querySelectorAll("[id*='set-page-label']")].map(e => `${e.tagName} ${e.id}`).join("\n")));
  await pane.shot("diag-clip");
  await pane.context.close();
} finally { await browser.close(); }
