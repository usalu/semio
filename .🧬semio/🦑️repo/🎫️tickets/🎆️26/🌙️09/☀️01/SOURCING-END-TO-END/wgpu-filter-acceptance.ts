import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import type { Page } from "playwright";

type Language = "en" | "de";
type Row = { id: string; module: string; typology: string; availability: number; en: string; de: string };
type Filters = { query: string; module: string; typology: string; minimum: number };
const words = { en: { search: "Search", minimum: "Minimum availability", typology: "Typology", slabs: "Slabs", steel: "Steel", all: "All Typologies" }, de: { search: "Suchen", minimum: "Mindestverfügbarkeit", typology: "Typologie", slabs: "Decken", steel: "Stahl", all: "Alle Typologien" } } as const;

/** 🔍 Exercises combined Pool filters through the WGPU accessibility projection. */
export async function filterAcceptance(page: Page, language: Language) {
  const rows = JSON.parse(await readFile(new URL("./wgpu-filter-fixture.json", import.meta.url), "utf8")) as Row[];
  assert.equal(new Set(rows.map(row => row.id)).size, rows.length);
    const filters: Filters = { query: "", module: "", typology: "", minimum: 0 };
    const expected = () => rows.filter(row => (!filters.query || row[language].toLowerCase().includes(filters.query)) && (!filters.module || row.module === filters.module) && (!filters.typology || row.typology === filters.typology || row.typology.startsWith(filters.typology + "/")) && row.availability >= filters.minimum).map(row => row.id).sort();
    const snapshots: Record<string, string[]> = {};
    const cursor = async () => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()))).actions.at(-1)?.seq ?? 0;
    const perform = async (action: string, run: () => Promise<unknown>) => {
      const before = await cursor(); await run();
      await page.waitForFunction(async ({ before, action }) => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).actions.some((entry: any) => entry.seq > before && entry.action === action), { before, action }, { timeout: 30_000 });
    };
    const check = async (stage: string) => {
      const ids = expected();
      await page.waitForFunction(async (expected: string[]) => {
        const tree = JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());
        const pool = tree.windows.filter((window: any) => /sourcing.?pool/iu.test(window.windowId));
        if (pool.length !== 1) return false;
        const actual = pool[0].nodes.filter((node: any) => node.role === "spinbutton" && /\.row\..+\.curated\.stepper$/u.test(node.key)).map((node: any) => node.key.match(/\.row\.(.+)\.curated\.stepper$/u)[1]).sort();
        return JSON.stringify(actual) === JSON.stringify(expected);
      }, ids, { timeout: 30_000 });
      snapshots[stage] = ids;
    };
    const control = (role: "textbox" | "spinbutton" | "combobox" | "button", name: string) => page.getByRole(role, { name, exact: true });
    const search = control("textbox", words[language].search);
    const minimum = control("spinbutton", words[language].minimum);
    const typology = control("combobox", words[language].typology);
    const slabs = page.locator('[data-semio-wgpu-accessibility] [data-node-key$="sourcing-filter-module-slabs"]');
    const choose = async (label: string, index: number) => {
      await typology.focus(); await typology.press("ArrowDown");
      await page.getByRole("option", { name: label, exact: true }).waitFor({ state: "attached", timeout: 20_000 });
      await typology.press("Home");
      for (let i = 0; i < index; i++) await typology.press("ArrowDown");
      await typology.press("Enter");
    };
    await check("initial");
    assert.equal(await slabs.count(), 1);
    assert.equal(await slabs.getAttribute("aria-label"), words[language].slabs);
    filters.query = language === "de" ? "stahl" : "steel";
    await perform("setFilterQuery", () => search.fill(filters.query)); await check("query");
    filters.typology = "beams/steel"; await perform("setFilterTypology", () => choose(words[language].steel, 5)); await check("typology");
    filters.minimum = 10; await perform("setFilterMinAvailability", async () => { await minimum.fill("10"); await minimum.press("Enter"); }); await check("minimum");
    filters.module = "slabs"; await perform("setFilterModule", () => slabs.press("Enter")); await check("module");
    filters.module = ""; await perform("setFilterModule", () => slabs.press("Enter")); await check("clearModule");
    filters.minimum = 0; await perform("setFilterMinAvailability", async () => { await minimum.fill("0"); await minimum.press("Enter"); }); await check("clearMinimum");
    filters.query = ""; await perform("setFilterQuery", () => search.fill("")); await check("clearQuery");
    filters.typology = ""; await perform("setFilterTypology", () => choose(words[language].all, 0)); await check("clearTypology");
    await page.waitForFunction(({ search, minimum, typology, all }) => {
      const nodes = [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')];
      const named = (label: string) => nodes.filter(node => node.getAttribute("aria-label") === label);
      const query = named(search).filter(node => node instanceof HTMLInputElement), number = named(minimum).filter(node => node instanceof HTMLInputElement), select = named(typology).filter(node => node.getAttribute("role") === "combobox");
      const module = nodes.filter(node => node.dataset.nodeKey?.endsWith("sourcing-filter-module-slabs"));
      return query.length === 1 && (query[0] as HTMLInputElement).value === "" && number.length === 1 && (number[0] as HTMLInputElement).value === "0" && select.length === 1 && select[0]?.textContent === all && module.length === 1 && (module[0]?.getAttribute("aria-pressed") === "false" || module[0]?.getAttribute("aria-checked") === "false");
    }, { search: words[language].search, minimum: words[language].minimum, typology: words[language].typology, all: words[language].all }, { timeout: 30_000 });
    assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
    return snapshots;
}
