import { assert, awaitBeacon, dismissIntroduction, runJourneys, session, url } from "./journey-kit.ts";
import { exerciseStockCsv } from "./pages-stock-csv.mjs";

await runJourneys("proof-stock-csv", async (browser, language) => {
  const view = await session(browser, language);
  try {
    await view.step("download the visible stock as a localized CSV", async () => {
      await view.page.goto(url, { waitUntil: "domcontentloaded" });
      assert.match((await awaitBeacon(view.page, Date.now() + 90_000)) ?? "", /^ready/u);
      await dismissIntroduction(view.page);
      return exerciseStockCsv(view.page, language === "en" ? "en-US" : "de-DE");
    });
  } finally { await view.context.close(); }
});
