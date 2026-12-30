import { assert, awaitBeacon, dismissIntroduction, runJourneys, session, url } from "./journey-kit.ts";
import { exercisePortableArchive } from "./pages-archive.mjs";

await runJourneys("proof-portable-archive", async (browser, language) => {
  const view = await session(browser, language);
  const title = language === "en" ? "Glulam GL24h 100 × 400" : "BSH GL24h 100 × 400";
  try {
    await view.step("portable archive restores the curated stock and refuses malformed data", async () => {
      await view.page.goto(url);
      assert.match((await awaitBeacon(view.page, Date.now() + 90_000)) ?? "", /^ready/u);
      await dismissIntroduction(view.page);
      await view.increaseStock(title).click({ timeout: 12000 });
      return exercisePortableArchive(view.page, view.curated(), title, language);
    });
  } finally { await view.context.close(); }
});
