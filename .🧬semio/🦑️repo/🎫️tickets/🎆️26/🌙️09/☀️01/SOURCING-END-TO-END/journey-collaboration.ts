import { readFileSync } from "node:fs";
import { assert, awaitBeacon, dismissIntroduction, join, out, root, runJourneys, session, stockNames, url, writeFile, type Browser, type Locator } from "./journey-kit.ts";

/** 👥️ Sourcing curation collaboration journey (6081): the presence roster of a lone session (role, localized label and empty text), two browser contexts of one host staying isolated, and the curated state the `catalog:out` port exports (kinds and counts of `🔌️catalog-out/🔣️.json`, asserted by the Rust port tests) typed through the UI; English and German.
 * The native dev host runs `S_LOCAL_ONLY=1` without a hub, and a hub is the only transport of presence between sessions (`PresenceBar` roster, interaction marks of the broadcast `rows` domain), so peers appear only on a hub-linked host; no hub binary is built here (see `📓️presence-catalog-port-2026-11-28.md`).
 * Relay steps: with `SOURCING_RELAY_URL` (the hub-linked dev host, convention `http://127.0.0.1:6083/`, never 6081) two contexts open the same hub document; A's selection of a Pool row must mark that row for B (`data-peer-marks`, localized `aria-description`) and in B's Grid (`peer-selection`), and vanish when A leaves. Without it these steps are not run and not reported as passed.
 * Usage: `JOURNEY=collaboration bun journey-collaboration.ts [en|de ...]` with the native sourcing host on 6081; `SOURCING_RELAY_URL=http://127.0.0.1:6083/ ...` adds the relay steps.
 * @see ./journey-kit.ts
 * @see ./presence-catalog-port-2026-11-28.md */

const fixtureRoot = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures";
const fixture = (name: string) => JSON.parse(readFileSync(join(root, fixtureRoot, name), "utf8"));
const oracle = fixture("🔌️catalog-out/🔣️.json") as { curated: { objectId: string; count: number }[]; expected: { objectKindIds: string[]; curated: { id: string; count: number }[]; totalCount: number } };
const stockIds = (fixture("📦️expected-stock.json") as { id: string }[]).map(kind => kind.id);
const relayUrl = process.env.SOURCING_RELAY_URL;
const peerLabel = { en: (name: string) => `${name}'s selection`, de: (name: string) => `Auswahl von ${name}` } as const;
const roster = { en: { label: "People here", empty: "No one else is here" }, de: { label: "Anwesende", empty: "Niemand sonst ist hier" } } as const;

async function journey(browser: Browser, language: "en" | "de") {
  const a = await session(browser, language);
  const b = await session(browser, language);
  const rowIn = (scope: Locator, id: string) => scope.locator(`tbody tr[data-row-id="${id}"]`);
  const counts = (scope: Locator) => scope.locator("tbody tr[data-row-id]").evaluateAll(rows => Object.fromEntries(rows.map(row => [row.getAttribute("data-row-id") ?? "", Number((row.querySelector("input[role=spinbutton]") as HTMLInputElement | null)?.value ?? "NaN")])));
  const boot = async (s: typeof a) => {
    await s.page.goto(url);
    assert.match((await awaitBeacon(s.page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(s.page);
    await s.settle(3000);
  };
  const type = async (s: typeof a, id: string, value: number) => {
    const box = rowIn(s.pool(), id).getByRole("spinbutton").first();
    await box.click();
    await box.fill(String(value));
    await box.press("Enter");
    await s.eventually(async () => assert.equal(await box.inputValue(), String(value)));
  };
  const rosterOf = (s: typeof a) => s.page.locator("[id='s-presence-peers']");
  try {
    await boot(a);
    await boot(b);

    await a.step("presence: a lone session announces an accessible, localized empty roster", async () => {
      const element = rosterOf(a);
      assert.equal(await element.getAttribute("role"), "list");
      assert.equal(await element.getAttribute("aria-label"), roster[language].label);
      assert.equal((await element.innerText()).trim(), roster[language].empty);
      assert.equal(await element.locator("[data-row-id^='peer:']").count(), 0);
      return { label: roster[language].label, empty: roster[language].empty };
    });

    await a.step("presence: two browser contexts of one host stay isolated and each reports a lone roster", async () => {
      const [first, second] = oracle.curated;
      await type(a, first.objectId, first.count);
      await a.eventually(async () => assert.equal((await counts(a.curated()))[first.objectId], first.count));
      await b.settle(2000);
      const seen = await counts(b.curated());
      assert.ok(!(first.objectId in seen), `the second context saw ${JSON.stringify(seen)}`);
      for (const s of [a, b]) assert.equal((await rosterOf(s).innerText()).trim(), roster[language].empty);
      await type(a, first.objectId, 0);
      return { first: first.objectId, second: second.objectId, secondContextRows: Object.keys(seen).length };
    });

    await a.step("catalog:out: the curated kinds and counts typed in the UI equal the oracle the port tests assert", async () => {
      for (const row of oracle.curated) await type(a, row.objectId, row.count);
      const shown = await counts(a.curated());
      const expected = Object.fromEntries(oracle.expected.curated.map(row => [row.id, row.count]));
      assert.deepEqual(shown, expected);
      assert.deepEqual(Object.keys(shown).sort(), [...oracle.expected.objectKindIds].sort());
      assert.equal(Object.values(shown).reduce((sum, count) => sum + count, 0), oracle.expected.totalCount);
      const names = [...stockNames[language].kinds, ...stockNames[language].reuseRows];
      const text = await a.curated().innerText();
      for (const id of oracle.expected.objectKindIds) assert.ok(text.includes(names[stockIds.indexOf(id)]), `${id} is not named in ${language}`);
      return { shown, total: oracle.expected.totalCount };
    });

    await a.step("catalog:out: removing a curated kind removes it from the state the port exports", async () => {
      const [gone] = oracle.expected.curated;
      await type(a, gone.id, 0);
      await a.eventually(async () => assert.ok(!(gone.id in (await counts(a.curated())))));
      const rest = await counts(a.curated());
      assert.deepEqual(rest, Object.fromEntries(oracle.expected.curated.slice(1).map(row => [row.id, row.count])));
      return { rest };
    });

    if (relayUrl !== undefined) {
      const c = await session(browser, language);
      await a.page.goto(relayUrl);
      await c.page.goto(relayUrl);
      for (const s of [a, c]) { await dismissIntroduction(s.page); await s.settle(3000); }
      const [{ id: target }] = oracle.expected.curated;
      const marked = (s: typeof a) => rowIn(s.pool(), target).evaluate(row => ({ marks: row.getAttribute("data-peer-marks"), description: row.getAttribute("aria-description") }));
      await a.step("relay: A selects a Pool row and B sees A's mark on that row, accessibly named in the language", async () => {
        await rowIn(a.pool(), target).click();
        await c.eventually(async () => assert.match((await marked(c)).marks ?? "", /^selection:/u), 20_000);
        const seen = await marked(c);
        assert.match(seen.description ?? "", language === "en" ? /'s selection$/u : /^Auswahl von /u);
        assert.equal(await rowIn(a.pool(), target).getAttribute("data-peer-marks"), null);
        return { target, ...seen };
      });
      await a.step("relay: B's Grid marks the object A selected", async () => {
        await c.eventually(async () => assert.ok((await c.page.locator("[data-testid=peer-selection]").count()) > 0), 20_000);
        return { grid: await c.page.locator("[data-testid=peer-selection]").evaluateAll(marks => marks.map(mark => mark.getAttribute("aria-label"))) };
      });
      await a.step("relay: A leaves and the marks disappear for B", async () => {
        await a.page.close();
        await c.eventually(async () => assert.equal((await marked(c)).marks, null), 30_000);
        assert.equal(await c.page.locator("[data-testid=peer-selection]").count(), 0);
        return { left: true, label: peerLabel[language]("A") };
      });
      await c.context.close();
    }
  } finally {
    await a.shot("final").catch(() => undefined);
    await writeFile(`${out}/collaboration-console-${language}.txt`, `${[...a.faults, ...b.faults].join("\n")}\n`);
    await a.context.close();
    await b.context.close();
  }
}

await runJourneys("collaboration", journey);
