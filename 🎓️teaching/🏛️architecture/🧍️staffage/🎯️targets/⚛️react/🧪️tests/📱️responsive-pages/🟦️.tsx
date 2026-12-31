/** 📱️ The layout rules of the archive pages that jsdom can state: the playback row, the side panel of a plant page and the title of a tile.
 * @see ./🥒️.feature — the scenarios */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { useEffect } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { VIEWS, type Language } from "@teaching/staffage";
import { ArchiveProvider, useArchive, useRows } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { AssetCard } from "../../🔨️modules/🗃️browse/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { CatalogStore, bundledCatalog } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { DEFAULT_VIEWER } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { Viewer } from "../../🔨️modules/🎛️viewer/🟦️.tsx";
import { sampleFigure } from "../🧰️support/🧰️.ts";

afterEach(cleanup);

const wrap = (language: Language, node: React.ReactNode, catalog = new CatalogStore(bundledCatalog)) => <ArchiveProvider language={language} t={translator(language)} catalog={catalog} store={new ArchiveStore(memoryStorage(), VIEWS)}>{node}</ArchiveProvider>;

describe.each(["en", "de"] as const)("📄️ the plant page in %s", (language) => {
  const viewer = () => render(wrap(language, <Viewer asset={sampleFigure} viewer={{ ...DEFAULT_VIEWER, selection: { kind: "clip", clip: "walk" }, timeS: 0 }} onChange={() => undefined} />));

  it("keeps rate, repeat and frame rate at the width of their words, so the row wraps", () => {
    viewer();
    const repeat = screen.getByRole("checkbox", { name: translator(language)("transport.loop") }).closest("label")!;
    const rate = screen.getByRole("combobox", { name: translator(language)("transport.rate") }).closest("[data-staffage-select]")!;
    for (const cell of [repeat, rate]) {
      expect(cell.className).toContain("min-w-fit");
      expect(cell.className).not.toContain("min-w-0");
      expect(cell.className).toContain("whitespace-nowrap");
    }
  });

  it("stretches the side panel to the bottom of the row and scrolls inside it", () => {
    const { container } = viewer();
    const panel = container.querySelector<HTMLElement>("[data-viewer] > details")!;
    expect(panel.className).toContain("self-stretch");
    expect(panel.className).not.toContain("self-start");
    const pane = panel.querySelector<HTMLElement>("form[data-staffage-scroll]")!;
    expect(pane.className).toContain("absolute");
    expect(pane.className).toContain("inset-0");
    expect(pane.className).not.toContain("max-h-");
  });
});

describe("🃏️ the category tile", () => {
  function Card() {
    const { rows } = useRows();
    const { catalog } = useArchive();
    useEffect(() => void catalog.loadManifest(), [catalog]);
    const row = rows.find((candidate) => candidate.entry.id === "agave");
    return row === undefined ? null : <AssetCard row={row} />;
  }

  it("lets the name take the tile up to the menu button", async () => {
    const { container } = render(wrap("en", <Card />));
    await waitFor(() => expect(container.querySelector('[data-card="asset:agave"]')).toBeTruthy(), { timeout: 30_000 });
    const card = container.querySelector<HTMLElement>('[data-card="asset:agave"]')!;
    expect(card.querySelector("h2")!.textContent).toBe("Agave");
    expect(card.parentElement!.parentElement!.className).not.toContain("pr-12");
    const css = readFileSync(resolve(import.meta.dirname, "../../🎨️.css"), "utf8");
    expect(css).toMatch(/\[data-card\^="asset:"\] \{[^}]*container-type: inline-size/u);
    expect(css).toMatch(/\[data-card\^="asset:"\] \[data-slot="staffage-card-title-chip"\] \{[^}]*max-inline-size: calc\(100cqi - 3\.25rem\)/u);
  });
});
