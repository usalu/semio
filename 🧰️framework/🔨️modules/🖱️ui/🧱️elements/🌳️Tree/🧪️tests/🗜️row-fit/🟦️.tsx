/** 🗜️ Chromium lays out property rows: every label stays readable, its control beside it or below it, and an untitled section draws no header. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { renderToStaticMarkup } from "react-dom/server";
import { compile } from "@tailwindcss/node";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️";
import { describe, expect, it } from "vitest";
import { Tree } from "../../🟦️.tsx";
import { Input } from "../../../✏️Input/🟦️.tsx";
import { Toggle } from "../../../🔀️Toggle/🟦️.tsx";
import fixture from "../🧫️fixtures/🗜️row-fit/🔣️.json";
import description from "./description.json";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const cssPath = resolve(ui, "🎨️styling/🖌️ui/🎨️.css");
const locales = ["en", "de"] as const;

const panel = (width: number, locale: (typeof locales)[number]) =>
  renderToStaticMarkup(
    <section data-panel={`${locale}-${width}`} style={{ width, "--ui-spacing": `${fixture.uiSpacingPx}px`, "--tree-indent-per-level": `${fixture.indentPx}px`, "--tree-toggle-width": `${fixture.togglePx}px`, "--size-workbench": `${fixture.workbenchPx}px` } as React.CSSProperties}>
      <Tree
        sortableSections={false}
        sections={[{ id: "fields", label: "Fields", defaultOpen: true, items: fixture.rows.map((row) => ({ id: `${locale}-${width}-${row.id}`, label: row[locale], control: <Input type="number" className="h-medium w-full min-w-0" defaultValue={1} aria-label={row[locale]} /> })) }]}
      />
    </section>,
  );

describe("Tree property row fit", () => {
  it("keeps every label readable and stacks its control only when both do not fit", async () => {
    const markup = locales.flatMap((locale) => fixture.widths.map((width) => panel(width, locale))).join("");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const classes = [...markup.matchAll(/class="([^"]*)"/g)].flatMap((match) => match[1].split(" "));
    const browser = await launchChromium();
    try {
      const page = await browser.newPage();
      await page.setContent(markup);
      await page.addStyleTag({ content: compiler.build(classes) + readFileSync(resolve(ui, "🌐️globals/🎨️.css"), "utf8") });
      for (const locale of locales) for (const width of fixture.widths) for (const row of fixture.rows) {
        const fit = await page.locator(`[data-panel="${locale}-${width}"] [id="${locale}-${width}-${row.id}"]`).evaluate((element) => {
          const label = element.querySelector<HTMLElement>('[data-slot="tree-label"]')!;
          const control = element.querySelector<HTMLElement>('[data-slot="tree-item-control"]')!;
          const range = document.createRange();
          range.selectNodeContents(label);
          const text = range.getBoundingClientRect(), box = label.getBoundingClientRect(), value = control.getBoundingClientRect(), own = element.getBoundingClientRect();
          return { clippedX: text.right - box.right, clippedY: text.bottom - own.bottom, outside: value.right - own.right, stacked: value.top >= box.bottom - 1, overlap: value.top < box.bottom - 1 && value.left < text.right - 1, title: label.title, name: label.textContent, gap: value.left - label.parentElement!.getBoundingClientRect().right };
        });
        const at = `${locale} ${width} ${row.id}`;
        expect(fit.clippedX, at).toBeLessThanOrEqual(1);
        expect(fit.clippedY, at).toBeLessThanOrEqual(1);
        expect(fit.outside, at).toBeLessThanOrEqual(1);
        expect(fit.overlap, at).toBe(false);
        expect([fit.name, fit.title], at).toEqual([row[locale], row[locale]]);
        if (!fit.stacked) expect(fit.gap, at).toBeGreaterThanOrEqual(2 * fixture.uiSpacingPx - 1);
        const placement = fixture.placements.find((candidate) => candidate.width === width && candidate.row === row.id);
        if (placement) expect(fit.stacked, at).toBe(placement.stacked);
      }
    } finally {
      await browser.close();
    }
  });

  it("keeps a label readable while its secondary description yields space", async () => {
    const markup = renderToStaticMarkup(<section style={{ width: description.width }}><Tree sections={[{ id: "s", label: "Fields", defaultOpen: true, items: [{ id: "described", label: description.label, description: description.description }] }]} /></section>);
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const shell = markup.matchAll(/class="([^"]*)"/g);
    const classes = [...shell].flatMap((match) => match[1].split(" "));
    const browser = await launchChromium();
    try {
      const page = await browser.newPage();
      await page.setContent(markup);
      await page.addStyleTag({ content: compiler.build(classes) + readFileSync(resolve(ui, "🌐️globals/🎨️.css"), "utf8") });
      const result = await page.locator("#described").evaluate((row) => {
        const label = row.querySelector<HTMLElement>('[data-slot="tree-label"]')!;
        const secondary = row.querySelector<HTMLElement>('[data-slot="tree-description"]')!;
        const text = document.createRange(); text.selectNodeContents(label);
        return { clipping: text.getBoundingClientRect().right - label.getBoundingClientRect().right, title: secondary.title, shrink: getComputedStyle(secondary).flexShrink };
      });
      expect(result.clipping).toBeLessThanOrEqual(1);
      expect(result.title).toBe(description.description);
      expect(Number(result.shrink)).toBeGreaterThan(1);
    } finally { await browser.close(); }
  }, 30_000);

  it("marks a pressed toggle that has no icon and no words of its own, and keeps the unpressed one the same size", () => {
    const markup = renderToStaticMarkup(<><Toggle pressed aria-label="Visible" /><Toggle pressed={false} aria-label="Locked" /></>);
    const [on, off] = markup.split('aria-label="Locked"');
    expect(on).toContain("<svg");
    expect(off).not.toContain("<svg");
    expect(off).toContain('data-slot="toggle-blank"');
  });

  it("draws no header for an untitled section, even in a sortable tree", () => {
    const markup = renderToStaticMarkup(<Tree sections={[{ id: "untitled", defaultOpen: true, items: [{ id: "a", label: "Import" }] }, { id: "titled", label: "Export", defaultOpen: true, items: [{ id: "b", label: "Format" }] }]} />);
    expect(markup.match(/data-slot="tree-section-row"/g)).toHaveLength(1);
    expect(markup).toContain("Import");
  });
});
