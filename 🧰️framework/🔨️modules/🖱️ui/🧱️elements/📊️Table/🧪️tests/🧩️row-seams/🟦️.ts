/** 🧩️ Subject adapter of the table row seams case: the rendered table markup is parsed and its band structure is projected.
 * @see ./🥒️.feature */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { defineTestAdapter } from "../../../../../🧪️test/🔌️adapter/🟦️.ts";
import { Table, TableSkeleton } from "../../🟦️.tsx";

type Row = { id: string; name: string };
const columns = [{ id: "name", header: "Name", accessor: (row: Row) => row.name }] as never;
const rows: Row[] = [{ id: "a", name: "Alpha" }, { id: "b", name: "Beta" }];
const css = readFileSync(resolve(import.meta.dirname, "../../../../🎨️styling/🖌️ui/🎨️.css"), "utf8");

function parse(element: React.ReactElement): Document {
  return new JSDOM(`<body>${renderToStaticMarkup(element)}</body>`).window.document;
}

function bandsOf(document: Document) {
  return [...document.querySelectorAll("thead, tbody > tr")].map((band) => ({
    tag: band.tagName.toLowerCase(),
    edges: band.getAttribute("data-shared-border-edges"),
    delegate: band.getAttribute("data-shared-border-delegate"),
    handDrawnBottomBorder: /(^|\s)border-b(\s|$)/u.test(band.getAttribute("class") ?? ""),
  }));
}

function bands() {
  const table = parse(React.createElement(Table as never, { columns, data: rows, getRowId: (row: Row) => row.id, onRowClick: () => {} }));
  const skeleton = parse(React.createElement(TableSkeleton as never, { columns, rowCount: 2 }));
  return { table: bandsOf(table), skeleton: bandsOf(skeleton).map((band) => ({ ...band, delegate: undefined })) };
}

function cells() {
  const document = parse(React.createElement(Table as never, { columns, data: rows, getRowId: (row: Row) => row.id }));
  return [...document.querySelectorAll("thead th, tbody td")].map((cell) => ({ tag: cell.tagName.toLowerCase(), seamPixel: (cell.getAttribute("class") ?? "").includes("var(--stroke-hairline)") }));
}

function lastBand() {
  return { removesBlockPadding: /tr\[data-shared-border-edges="bottom"\]:last-child > td \{\s*padding-block: 0;/u.test(css) };
}

function density() {
  return [["compact", "h-small"], ["normal", "h-medium"], ["comfortable", "h-large"]].map(([rowHeight, height]) => {
    const document = parse(React.createElement(Table as never, { columns, data: rows, rowHeight }));
    const scroll = document.querySelector("table")?.closest('[data-slot="scroll-area"]');
    return { density: rowHeight, rowHeightClass: height, cellHasClass: document.querySelector("tbody td")?.classList.contains(height!) ?? false, scrollAreaOverflowAuto: scroll?.classList.contains("overflow-auto") ?? false };
  });
}

function specified<T>(projection: T, check: (value: T) => void): { projection: T } {
  check(projection);
  return { projection };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "bands-draw-no-hand-drawn-border": {
      subject: () =>
        specified(bands(), (found) => {
          for (const list of [found.table, found.skeleton]) {
            assert.equal(list.length, 3);
            for (const band of list) {
              assert.equal(band.handDrawnBottomBorder, false);
              assert.equal(band.edges, "bottom");
            }
          }
          for (const band of found.table) assert.equal(band.delegate, "self");
        }),
    },
    "cells-contain-the-seam-pixel": {
      subject: () =>
        specified(cells(), (found) => {
          assert.equal(found.length, 3);
          for (const cell of found) assert.equal(cell.seamPixel, true);
        }),
    },
    "last-band-keeps-row-height": { subject: () => specified(lastBand(), (found) => assert.equal(found.removesBlockPadding, true)) },
    "density-sets-row-height": {
      subject: () =>
        specified(density(), (found) => {
          for (const row of found) {
            assert.equal(row.cellHasClass, true, row.density);
            assert.equal(row.scrollAreaOverflowAuto, true, row.density);
          }
        }),
    },
  },
});
