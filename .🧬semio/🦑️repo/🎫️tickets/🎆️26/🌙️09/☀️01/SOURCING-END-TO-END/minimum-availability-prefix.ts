import { assert, awaitBeacon, dismissIntroduction, runJourneys, session, url } from "./journey-kit.ts";

const cases = ["query", "module", "typology"] as const;

await runJourneys("minimum-availability-prefix", async (browser, language) => {
  for (const prefix of cases) {
    const s = await session(browser, language);
    const { context, page, t, pool, names, n, eventually, step, faults } = s;
    try {
      await page.goto(url, { waitUntil: "commit", timeout: 60_000 });
      assert.match(await awaitBeacon(page, Date.now() + 180_000) ?? "", /^ready:/u);
      await dismissIntroduction(page);
      await step(`minimum availability after ${prefix}`, async () => {
        const total = (await names(pool())).length;
        assert.equal(total, 12);
        const search = pool().getByRole("textbox", { name: t.search, exact: true });
        await search.fill(language === "de" ? "stahl" : "steel");
        await eventually(async () => assert.equal((await names(pool())).length, 2));
        await search.fill("");
        await eventually(async () => assert.equal((await names(pool())).length, total));
        if (prefix !== "query") {
          const toggle = pool().locator('[id="window:sourcing-pool/sourcing-filter-module-slabs"]');
          await toggle.click();
          await eventually(async () => assert.equal((await names(pool())).length, 3));
          await toggle.click();
          await eventually(async () => assert.equal((await names(pool())).length, total));
        }
        if (prefix === "typology") {
          const select = pool().getByRole("combobox", { name: t.typology, exact: true });
          await select.click();
          await page.getByRole("option").nth(1).click();
          await eventually(async () => assert.equal((await names(pool())).length, 4));
          await select.click();
          await page.getByRole("option").first().click();
          await eventually(async () => assert.equal((await names(pool())).length, total));
        }
        const input = pool().getByRole("spinbutton", { name: t.minimum, exact: true });
        await input.fill("25");
        await input.press("Enter");
        await eventually(async () => {
          assert.ok(!faults.some(line => /plugin\.command-stalled/u.test(line)), "Native command stalled");
          assert.deepEqual((await names(pool())).sort(), [n("KVH C24 100×200"), n("Concrete Slab 240mm")].sort());
        });
        return { rows: await names(pool()) };
      });
    } finally {
      await context.close();
    }
  }
});
