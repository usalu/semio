// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { tablePinnedBandsV1 } from "../../📊️table-window/🟦️.ts";
import fixture from "./viewport.json";

const ui = resolve(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui");

it("reserves one scrolling column beside the gutter and pinned columns", () => {
  const cases = readFileSync(resolve(ui, "🧪️tests/🧫️fixtures/📊️table-picks/pinned-columns.tsv"), "utf8").trim().split("\n").slice(1);
  for (const row of cases) {
    const [width, gutter, requested, pinned] = row.split("\t").map(Number);
    expect(tablePinnedBandsV1(width!, 0, 24, gutter!, 0, requested!).pinnedColumns, row).toBe(pinned);
  }
});

it("reserves one scrolling row beside the heading and pinned rows", () => {
  const cases = readFileSync(resolve(ui, "🧪️tests/🧫️fixtures/📊️table-picks/pinned-rows.tsv"), "utf8").trim().split("\n").slice(1);
  for (const row of cases) {
    const [height, pitch, requested, pinned] = row.split("\t").map(Number);
    expect(tablePinnedBandsV1(0, height!, pitch!, 0, requested!, 0).pinnedRows, row).toBe(pinned);
  }
});

it("keeps frozen headers aligned with the full table after scrolling in compact editors", async () => {
  const base = resolve(ui, "🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, jsx: "automatic", format: "esm", outfile: "table.js", write: false, external: ["node:*"], define: { "import.meta.vitest": "undefined", "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
      import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
      import { ShellScopeProvider, createShellScope } from "../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
      import snapshot from "../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🧩️component/📊️table/📸️snapshot.json";
      import fixture from "./viewport.json";
      const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
      scope.rootRef.current = document.body;
      const root = createRoot(document.querySelector("main"));
      window.mount = ({virtual, editable}) => {
        const [grid, row] = structuredClone(snapshot.nodes);
        const all = Array.from({length: fixture.columns}, (_, i) => "Column " + i);
        const columns = virtual ? [all[0], ...all.slice(fixture.offset)] : all;
        const ids = Array.from({length: fixture.rows}, (_, i) => i + 1);
        grid.children = ids;
        grid.component = { type: "table", label: "Spaces", columns, frozenColumns: 1, frozenRows: 1, rowHeaders: true,
          ...(virtual ? {columnWindow:{offset:fixture.offset,total:all.length}} : {}) };
        const inputs = [];
        const nodes = ids.map(id => {
          const cells = columns.map(c => c + "/" + id);
          const children = editable ? cells.map((value, col) => {
            const field = structuredClone(snapshot.nodes[3]);
            field.id = ids.length + inputs.length + 1;
            field.key = "cell-" + field.id;
            field.component.value = value;
            field.accessibility.label = value;
            field.bindings[0].args.row = id - 1;
            field.bindings[0].args.column = all.indexOf(columns[col]);
            inputs.push(field);
            return field.id;
          }) : [];
          return { ...row, id, key: "row" + id, children, component: {type:"tableRow", header: String(id), cells} };
        });
        const store = new UiDocumentStore(snapshot.surface);
        store.loadSnapshot({...snapshot, nodes:[grid, ...nodes, ...inputs]});
        root.render(<ShellScopeProvider scope={scope}><UiNodeView key={String(virtual)+String(editable)} store={store} id={0} context={{ store, onAction() {}, onIntent() {} }} /></ShellScopeProvider>);
      };
    ` },
  });
  const browser = await launchChromium();
  try {
    const page = await browser.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.setContent('<!doctype html><body class="semio-scope"><main style="display:flex;flex-direction:column"></main></body>');
    await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
    for (const virtual of [false, true]) for (const editable of [false, true]) {
      await page.evaluate(v => Reflect.get(window, "mount")(v), {virtual, editable});
      const grid = page.getByRole("grid");
      await grid.waitFor({ timeout: 3000 }).catch(error => { throw new Error(errors.join(", ") || String(error)); });
      await page.waitForFunction(count => document.querySelectorAll('[role="gridcell"] input').length === count, editable ? fixture.rows * (virtual ? fixture.columns - fixture.offset + 1 : fixture.columns) : 0, { timeout: 3500 });
      const classes = await page.evaluate(() => Array.from(document.querySelectorAll("[class]")).flatMap(el => Array.from(el.classList)));
      await page.addStyleTag({ content: theme.build([...new Set([...classes, "sr-only"])]) });
      for (const host of fixture.hosts) {
        const { width, pinnedRow, pinnedColumn } = host;
        const result = await page.locator("[data-slot=table-window-scroll]").evaluate(async (el, size) => {
          Object.assign(document.querySelector("main")!.style, { width: size.width+"px", height: size.height+"px" });
          const settle = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          await settle();
          el.scrollLeft = el.scrollWidth;
          el.scrollTop = el.scrollHeight;
          await settle();
          const rect = el.getBoundingClientRect();
          const status = el.closest("[role=grid]")!.parentElement!.querySelector("[role=status]")!;
          const rows = [...el.querySelectorAll("[role=row]")];
          const bounds = (element: Element) => element.getBoundingClientRect();
          const head = rows[0]!, last = rows.at(-1)!;
          const endCell = last.querySelector<HTMLElement>('[data-table-column-index="'+(size.columns - 1)+'"]')!;
          const seam = bounds(head).bottom;
          const strokes = [...head.querySelectorAll("[data-shared-border-overlay] path")].map(bounds)
            .filter(line => !line.height && Math.abs(line.top-seam) <= 1.1);
          const coverage = Array.from({ length: 9 }, (_, i) => {
            const x = rect.left + el.clientWidth * (i+1)/10;
            return strokes.some(line => line.left <= x && line.right >= x);
          });
          return {
            covered: coverage.every(Boolean),
            virtual: !!el.querySelector('[data-tree-window-axis="column"]'),
            extent: el.scrollHeight, width: el.scrollWidth, visible: el.clientWidth, height: el.clientHeight,
            status: bounds(status).height,
            statusEdge: status.hasAttribute("data-shared-border-frame"),
            lastColumn: bounds(endCell).right-rect.left-el.clientWidth,
            headerColumn: bounds(head.querySelector("[data-table-column-index]")!).left-rect.left,
            bottomRowHeader: bounds(last.querySelector("[role=rowheader]")!).right-rect.left,
            horizontalPadding: parseFloat(getComputedStyle(el).scrollPaddingInlineStart),
            verticalPadding: parseFloat(getComputedStyle(el).scrollPaddingTop),
            pitch: Number(el.getAttribute("data-table-row-px")),
            top: bounds(head).top-rect.top,
            frozen: bounds(rows[1]!).top-bounds(head).bottom,
            leading: bounds(last.querySelector("[role=rowheader]")!).left-rect.left,
            column: bounds(last.querySelector("[role=gridcell]")!).left-rect.left,
            trailing: bounds(last).right-rect.left-el.clientWidth,
            bottom: bounds(last).bottom-rect.top-el.clientHeight,
          };
        }, { ...host, columns: fixture.columns });
        const context = JSON.stringify({ virtual, editable, width, result });
        expect.soft(result.extent, context).toBe((fixture.rows+1)*result.pitch);
        expect.soft(result.height, context).toBeGreaterThanOrEqual(2 * result.pitch);
        if (host.height < 3 * result.pitch) expect.soft(result.status, context).toBeLessThanOrEqual(1);
        else expect.soft(result.statusEdge, context).toBe(true);
        expect.soft(result.virtual, context).toBe(virtual);
        expect.soft(result.covered, context).toBe(true);
        expect.soft(result.width, context).toBe(Math.max(result.visible, fixture.rowHeader + fixture.column * fixture.columns));
        expect.soft(result.visible, context).toBeLessThanOrEqual(width);
        const pinnedWidth = fixture.rowHeader + (pinnedColumn ? fixture.column : 0);
        const firstColumn = fixture.rowHeader - (pinnedColumn ? 0 : result.width-result.visible);
        if (pinnedRow) expect.soft(Math.abs(result.frozen), context).toBeLessThanOrEqual(fixture.maxEdgeError);
        else expect.soft(result.frozen, context).toBeLessThan(0);
        for (const delta of [
          result.top, result.leading, result.column-firstColumn, result.headerColumn-firstColumn,
          result.trailing, result.bottom, result.lastColumn, result.bottomRowHeader-fixture.rowHeader,
          result.horizontalPadding-pinnedWidth, result.verticalPadding-result.pitch*(pinnedRow ? 2 : 1),
        ]) {
          expect.soft(Math.abs(delta), context).toBeLessThanOrEqual(fixture.maxEdgeError);
        }
        const active = page.locator("[data-table-row-index][tabindex='0']");
        await active.evaluate(el => (el as HTMLElement).focus({ preventScroll: true }));
        await page.keyboard.press("Home");
        await page.keyboard.press("PageDown");
        const pageStep = Math.max(1, Math.floor(result.height/result.pitch) - (pinnedRow ? 2 : 1));
        expect.soft(await active.getAttribute("data-table-row-index"), context).toBe(String(pageStep));
        await page.keyboard.press("End");
        expect.soft(await active.getAttribute("data-table-row-index"), context).toBe(String(fixture.rows - 1));
        await page.locator("main").evaluate((el, h) => { el.style.height = h+"px"; }, Math.min(...fixture.hosts.map(host => host.height)));
        const visible = await active.evaluate(async el => {
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          const viewport = el.closest("[data-slot=table-window-scroll]")!;
          const rect = el.getBoundingClientRect();
          return {
            focused: el === document.activeElement,
            start: rect.top - viewport.querySelector("[role=row]")!.getBoundingClientRect().bottom,
            end: viewport.getBoundingClientRect().bottom - rect.bottom,
          };
        });
        expect.soft(visible.focused, context).toBe(true);
        expect.soft(Math.min(visible.start, visible.end), "focused row "+JSON.stringify(visible)).toBeGreaterThanOrEqual(-fixture.maxEdgeError);
      }
    }
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
  }
}, 60000);
