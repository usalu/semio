import { assert, awaitBeacon, dismissIntroduction, join, out, runJourneys, session, url, writeFile, type Browser } from "./journey-kit.ts";

/** 🚪️ Checks repeated Viewer/Editor transitions and rejects original-turn close faults on the selected native host. */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, t, eventually, settle, step } = s;
  try {
    await page.goto(url, { waitUntil: "commit", timeout: 60_000 });
    assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(page);
    await eventually(async () => {
      for (const label of [t.pool, t.curated, t.preview, t.grid]) assert.equal(await page.getByRole("tabpanel", { name: label, exact: true }).count(), 1);
    }, 60_000);
    await step("four Viewer and Editor role round trips close without original owner faults", async () => {
      for (let trip = 0; trip < 4; trip++) {
        await page.locator("[id=\"playground.navbar.roles.viewer\"]").click();
        await eventually(async () => {
          assert.equal(await page.locator("[id=\"playground.navbar.roles.viewer\"]").getAttribute("aria-pressed"), "true");
          assert.equal(await page.getByRole("tabpanel", { name: language === "en" ? "Table" : "Tabelle", exact: true }).count(), 1);
        }, 120_000);
        await page.locator("[id=\"playground.navbar.roles.editor\"]").click();
        await eventually(async () => {
          assert.equal(await page.locator("[id=\"playground.navbar.roles.editor\"]").getAttribute("aria-pressed"), "true");
          for (const label of [t.pool, t.curated, t.preview, t.grid]) assert.equal(await page.getByRole("tabpanel", { name: label, exact: true }).count(), 1);
        }, 120_000);
      }
      await settle(2000);
      const closeFaults = s.faults.filter(line => /original-turn\.semantic.*UnsupportedOwner|plugin close retains an original frontier|original lifecycle receipt differs/iu.test(line));
      assert.deepEqual(closeFaults, [], "role retirement logged an original-owner close fault");
      return { trips: 4, closeFaults };
    });
  } finally {
    await writeFile(join(out, `role-close-console-${language}.txt`), `${s.faults.join("\n")}\n`);
    await s.context.close();
  }
}

await runJourneys("role-close-focused", journey);
