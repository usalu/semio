import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./pool-row-hit-cases.json";
import { chromium } from "./journey-kit.ts";

const workspace = process.cwd();
const interpreter = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter");
const require = createRequire(join(interpreter, "🎛️control-port", "container.tsx"));
const { createElement: h } = require("react") as typeof import("react");
const { renderToStaticMarkup } = require("react-dom/server") as typeof import("react-dom/server");
const { UiContainerFrame } = await import(pathToFileURL(join(interpreter, "🎛️control-port", "container.tsx")).href);

const browser = await chromium.launch({ headless: true });
try {
  const page = await browser.newPage();
  const results = [];
  for (const test of vectors.cases) {
    const button = h("button", { id: "restock", style: { height: vectors.controlHeight } }, "Restock");
    const toolbar = renderToStaticMarkup(h(UiContainerFrame, {
      record: {
        id: 1, key: "pool.filter", activity: "idle",
        component: { type: "container", role: "plain" },
        layout: { kind: "stack", axis: test.axis, gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: test.grow, wrap: false },
        style: {},
        accessibility: { live: "off", hidden: false },
      },
      id: "controls",
      row: test.shared,
      children: button,
    }));
    const rows = "<tr><td>Stock</td></tr>".repeat(vectors.rowCount);
    await page.setContent(`<style>
      .pool {height:${vectors.viewportHeight}px;width:320px;display:flex;flex-direction:column}
      .stock {min-height:0;overflow:auto}
      table {width:100%;border-spacing:0}
      th {height:28px;position:sticky;top:0;background:white}
      td {height:22px}
      #restock {flex:none}
    </style>
    <div class="pool">${toolbar}<div class="stock"><table><thead><tr><th>Curated</th></tr></thead><tbody>${rows}</tbody></table></div></div>`);
    const actual = await page.evaluate((intrinsic) => {
      const row = document.querySelector<HTMLElement>("#controls")!;
      const button = document.querySelector<HTMLButtonElement>("#restock")!;
      const target = () => {
        const { x, y, width, height } = button.getBoundingClientRect();
        return document.elementFromPoint(x + width / 2, y + height / 2) === button;
      };
      const rendered = { presentation: getComputedStyle(row).minHeight, clickable: target() };
      row.style.minHeight = "0";
      const formerlyClickable = target();
      row.style.minHeight = intrinsic ? "auto" : "0";
      return { ...rendered, formerlyClickable, nativeFlexOracle: target() };
    }, test.axis === "horizontal" && test.shared);
    results.push({ name: test.name, ...actual, expected: test });
  }
  console.log(JSON.stringify(results, null, 2));
  for (const { name, presentation, clickable, formerlyClickable, nativeFlexOracle, expected } of results) {
    assert.equal(formerlyClickable, expected.formerlyClickable, name);
    assert.equal(nativeFlexOracle, expected.clickable, name);
    assert.equal(presentation, expected.presentation, name);
    assert.equal(clickable, nativeFlexOracle, name);
  }
} finally {
  await browser.close();
}
