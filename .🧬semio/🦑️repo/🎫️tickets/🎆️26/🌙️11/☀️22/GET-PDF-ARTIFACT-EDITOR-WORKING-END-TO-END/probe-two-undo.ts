import { session, chromium } from "./journey-kit.ts";

/** 🔬️ Two tabs of one document: whose edit does undo in one tab revert? */
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  const open = (name: string) => session(browser, "en-US", name, undefined, { context });
  const state = async (label: string, pane: Awaited<ReturnType<typeof open>>) => {
    const text = await pane.pageText();
    const history = JSON.parse((await pane.page.locator("[data-history-json]").first().getAttribute("data-history-json").catch(() => null)) ?? "null");
    console.log(label, JSON.stringify({ alpha: text.includes("Alpha words"), beta: text.includes("Beta words"), canUndo: history?.canUndo }));
  };
  const first = await open("two-undo-first");
  await first.page.waitForTimeout(4000);
  await first.insertText("Alpha words", "1");
  await first.page.waitForTimeout(5000);
  const second = await open("two-undo-second");
  await second.page.waitForTimeout(8000);
  await second.insertText("Beta words", "1");
  await second.page.waitForTimeout(8000);
  await state("first before undo", first);
  await state("second before undo", second);
  await first.page.bringToFront();
  await first.press("undo").catch((error) => console.log("press:", String(error).slice(0, 150)));
  await first.page.waitForTimeout(8000);
  await state("first after its undo", first);
  await state("second after the first's undo", second);
  console.log("notices", JSON.stringify([(await first.notices()).slice(-2), (await second.notices()).slice(-2)]));
} finally { await browser.close(); }
