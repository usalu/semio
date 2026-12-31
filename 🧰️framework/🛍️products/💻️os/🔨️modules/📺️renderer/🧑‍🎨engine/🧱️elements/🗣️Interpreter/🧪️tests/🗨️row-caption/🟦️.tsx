/** 🗨️ A property row that explains itself: the label, then the control beside it or, where they do not fit, below it, and the explanation on its own
 * full-width line below, in a 300 px panel, in both languages. Chromium (Playwright, third party) lays the rows out under the
 * real stylesheet; `SEMIO_ROW_CAPTION_SHOTS` names a folder for the screenshots. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { Tree } from "@semio-tech/ui-react";
import type { Browser } from "playwright";
import { cleanup, render } from "@testing-library/react";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { treeItemToTreeData } from "../../🧱️node-tree/🟦️.tsx";
import fixture from "./🔣️.json";

const stylesPath = join(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
const LOCALES = ["en", "de"] as const;

function rowData(row: (typeof fixture.rows)[number], locale: (typeof LOCALES)[number]) {
  const record = (id: number, key: string, component: object, children: number[] = []) => ({ id, key, component, layout: { kind: "stack", axis: "vertical", gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: false, wrap: false }, style: {}, activity: "idle", disabled: false, transition: null, accessibility: {}, bindings: [], menu: null, children });
  const surface = `panel:row-caption-${row.key}-${locale}`;
  const nodes = [
    record(0, row.key, { type: "treeItem", label: row.label[locale], description: row.help[locale] }, [1, 2]),
    record(1, `${row.key}.control`, { type: "input", kind: "number", value: row.value }),
    record(2, `${row.key}.help`, { type: "text", value: row.help[locale] }),
  ];
  const store = new UiDocumentStore(surface);
  store.loadSnapshot({ surface, revision: 1, root: 0, nodes } as never);
  const item = store.getState().nodes.get(0)!;
  return treeItemToTreeData(store, store.getState(), { record: item, props: item.component } as never, { store, onAction: () => {}, onIntent: () => {} } as never, { byKey: new Map() } as never);
}

function markupOf(node: React.ReactNode): string {
  const html = render(<>{node}</>).container.innerHTML;
  cleanup();
  return html;
}

describe("an explained property row", () => {
  let browser: Browser;
  let stylesheet: Awaited<ReturnType<typeof compile>>;
  beforeAll(async () => {
    stylesheet = await compile(readFileSync(stylesPath, "utf8"), { base: dirname(stylesPath), from: stylesPath, onDependency: () => {} });
    stylesheet.build(new Scanner({ sources: stylesheet.sources }).scan());
    browser = await launchChromium();
  }, 120_000);
  afterAll(async () => {
    await browser?.close();
  });

  for (const [locale, state, exclude, remove] of [["en", "Used in the model", "Exclude", "Remove"], ["de", "Im Modell verwendet", "Ausschließen", "Entfernen"]] as const) {
    it(`keeps a picture's name readable beside its state and buttons (${locale})`, async () => {
      const names = ["figure-00.jpg", "figure-01.jpg"];
      const items = names.map((name) => ({ id: name, label: name, description: state, actions: [{ id: `${name}.exclude`, icon: "eye-off" as const, title: exclude, onClick: () => undefined }, { id: `${name}.remove`, icon: "trash-2" as const, title: remove, onClick: () => undefined }] }));
      const markup = markupOf(<Tree sections={[{ id: "photos", label: "Photos", defaultOpen: true, items }]} />);
      const classes = [...new Set(["semio-scope", ...[...markup.matchAll(/class="([^"]*)"/gu)].flatMap((found) => found[1]!.replaceAll("&amp;", "&").replaceAll("&gt;", ">").split(/\s+/u))])].filter(Boolean);
      const page = await browser.newPage({ viewport: { width: fixture.width, height: 300 } });
      try {
        await page.setContent(`<style>${stylesheet.build(classes)}</style><body class="semio-scope" style="margin:0;width:${fixture.width}px">${markup}</body>`);
        const shots = process.env.SEMIO_ROW_CAPTION_SHOTS;
        if (shots) await page.screenshot({ path: join(shots, `photo-rows-${fixture.width}-${locale}.png`) });
        const rows = await page.evaluate(() => [...document.querySelectorAll('[data-slot="tree-item-row"][data-tree-row-kind="leaf"]')].map((row) => {
          const label = row.querySelector('[data-slot="tree-label"]') as HTMLElement;
          const buttons = [...row.querySelectorAll("button")].filter((button) => button.querySelector('[data-slot="inline-label"]'));
          return { cut: label.scrollWidth - label.clientWidth, words: buttons.map((button) => button.querySelector('[data-slot="inline-label"]')!.getBoundingClientRect().width), titles: buttons.map((button) => button.querySelector('[data-slot="inline-label"]')?.textContent), right: Math.max(...buttons.map((button) => button.getBoundingClientRect().right)) };
        }));
        expect(rows).toHaveLength(names.length);
        for (const row of rows) {
          expect(row.cut).toBeLessThanOrEqual(0);
          expect(row.words.every((width) => width <= 1)).toBe(true);
          expect(row.titles).toEqual([exclude, remove]);
          expect(row.right).toBeLessThanOrEqual(fixture.width + 0.5);
        }
      } finally {
        await page.close();
      }
    }, 60_000);
  }

  for (const locale of LOCALES) {
    it(`keeps the explanation out of the control column (${locale})`, () => {
      for (const row of fixture.rows) {
        const data = rowData(row, locale);
        expect([data.label, data.caption, data.description]).toEqual([row.label[locale], row.help[locale], row.help[locale]]);
        expect(markupOf(data.control)).not.toContain(row.help[locale]);
      }
    });

    it(`lays out label, control and explanation in a ${fixture.width} px panel (${locale})`, async () => {
      const markup = markupOf(<Tree sections={[{ id: "parameters", label: locale === "de" ? "Aufnahme" : "Ingest", defaultOpen: true, items: fixture.rows.map((row) => rowData(row, locale)) }]} />);
      const classes = [...new Set(["semio-scope", ...[...markup.matchAll(/class="([^"]*)"/gu)].flatMap((found) => found[1]!.replaceAll("&amp;", "&").replaceAll("&gt;", ">").split(/\s+/u))])].filter(Boolean);
      const page = await browser.newPage({ viewport: { width: fixture.width, height: 600 } });
      try {
        await page.setContent(`<html lang="${locale}"><style>${stylesheet.build(classes)}</style><body class="semio-scope" style="margin:0;width:${fixture.width}px">${markup}</body></html>`);
        const shots = process.env.SEMIO_ROW_CAPTION_SHOTS;
        if (shots) await page.screenshot({ path: join(shots, `row-caption-${fixture.width}-${locale}.png`) });
        const rows = await page.evaluate(() =>
          [...document.querySelectorAll('[data-slot="tree-caption"]')].map((caption) => {
            const row = caption.parentElement!;
            const box = (element: Element) => element.getBoundingClientRect().toJSON() as DOMRect;
            const label = row.querySelector('[data-slot="tree-label"]') as HTMLElement;
            return { row: box(row), label: box(label), control: box(row.querySelector("input")!), caption: box(caption), cut: label.scrollWidth - label.clientWidth, page: document.body.scrollWidth };
          }),
        );
        expect(rows).toHaveLength(fixture.rows.length);
        for (const { row, label, control, caption, cut, page: width } of rows) {
          expect(label.width).toBeGreaterThan(80);
          expect(cut).toBeLessThanOrEqual(0);
          expect(label.right <= control.left + 0.5 || control.top >= label.bottom - 0.5).toBe(true);
          expect(caption.top).toBeGreaterThanOrEqual(Math.max(label.bottom, control.bottom) - 0.5);
          expect(caption.width).toBeGreaterThan(row.width * 0.95);
          expect(width).toBeLessThanOrEqual(fixture.width);
        }
      } finally {
        await page.close();
      }
    }, 60_000);
  }
});
