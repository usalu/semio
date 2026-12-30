// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { beforeAll, expect, it } from "vitest";
import { launchChromium } from "../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import compact from "./compact.json";
import { strips } from "./wrap.cases.json";

const ui = resolve(import.meta.dirname, "../..");

async function preparePanel() {
  const base = resolve(ui, "🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, jsx: "automatic", format: "esm", write: false, define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: ui, loader: "tsx", contents: `
      import { useState } from "react";
      import { createRoot } from "react-dom/client";
      import { Panel } from "./🧱️elements/🖼️Panel/🟦️.tsx";
      import { ShellScopeProvider, createShellScope } from "./🧱️elements/🐚️ShellScope/🟦️.tsx";
      import { singleTreeLeaf } from "./🧱️elements/🧭️PanelTabBar/🟦️.tsx";
      import { createMemoryStoragePort } from "./🔨️modules/🗄️storage-port/🟦️.ts";
      const root = createRoot(document.querySelector("main"));
      function Editor({ anchor, leaves, group }) {
        const [path, setPath] = useState([...(group ? ["tools"] : []), leaves.at(-1).id]);
        const tabs = group ? [{ id: "tools", name: group, kind: "branch", icon: () => null, children: leaves }] : leaves;
        return <Panel anchor={anchor} size={600} minSize={120} maxSize={600} visible activeTabPath={path}
          onActiveTabPathChange={setPath} tabs={tabs} tabBarHost="panel" />;
      }
      window.mount = ({ anchor, locale, tabs, group }) => {
        const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
        scope.rootRef.current = document.body;
        scope.portalLayerRef.current = document.querySelector("aside");
        const items = Array.from({ length: ${compact.items} }, (_, n) => ({ id: "item"+n, label: "Row "+n, actions: [] }));
        if (group) items.unshift({ id: "versions", label: group, defaultOpen: true, alternatives: [
          [{ id: "original", label: tabs[0] }], [{ id: "alternate", label: tabs[1] }],
        ] });
        const leaves = tabs.map((name, order) => singleTreeLeaf({
          id: "tab"+order, name, order, icon: () => null, tree: { sections: [{ id: "item", label: name, defaultOpen: true, items }] },
        }));
        root.render(<ShellScopeProvider scope={scope}><Editor key={anchor+locale+group} anchor={anchor} leaves={leaves} group={group} /></ShellScopeProvider>);
      };
    ` },
  });
  return { browser: await launchChromium(), theme, script: bundle.outputFiles[0]!.text };
}

let panel: Awaited<ReturnType<typeof preparePanel>>;
beforeAll(async () => {
  panel = await preparePanel();
  return () => panel.browser.close();
}, 30000);

const layouts = strips.flatMap(strip => compact.anchors.map(anchor => ({ ...strip, anchor })));
it.each(layouts)("keeps wrapped tabs and both panel ends reachable after resizing ($locale, $anchor)", async ({ locale, tabs, anchor }) => {
  const page = await panel.browser.newPage();
  page.setDefaultTimeout(5000);
  try {
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.setContent('<!doctype html><body class="semio-scope"><main style="position:fixed;width:640px;height:420px"></main><aside></aside></body>');
    await page.addScriptTag({ type: "module", content: panel.script });
    await page.evaluate(input => Reflect.get(window, "mount")(input), { anchor, locale, tabs });
    await page.locator(`[data-slot=panel][data-anchor="${anchor}"]`).filter({ hasText: tabs.at(-1)! }).waitFor({ state: "attached" });
    const classes = await page.evaluate(() => Array.from(document.querySelectorAll("[class]")).flatMap(el => Array.from(el.classList)));
    await page.addStyleTag({ content: panel.theme.build([...new Set(classes)]) });
    for (const size of compact.hosts) {
      const name = [locale, anchor, size.width, size.height].join(" ");
      await page.locator("main").evaluate((el, box) => {
        Object.assign(el.style, { width: box.width+"px", height: box.height+"px" });
      }, size);
      await page.waitForFunction(box => {
        const panel = document.querySelector("[data-slot=panel]");
        return panel?.clientWidth === box.width && panel.clientHeight === box.height;
      }, size);
      const chip = page.locator("[data-window-frame-chip]").first();
      const buttons = chip.locator("[data-slot=panel-tab-button]");
      await expect.poll(() => buttons.count()).toBe(tabs.length);
      const visible = () => chip.evaluate(el => {
        const tab = el.querySelector("button:focus") ?? el.querySelector("button[data-active=true]");
        if (!tab) return false;
        const box = tab.getBoundingClientRect(), bounds = el.getBoundingClientRect();
        return box.top >= bounds.top - 1 && box.bottom <= bounds.bottom + 1 && tab.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
      });
      await expect.poll(visible, { message: name }).toBe(true);
      for (const button of await buttons.all()) {
        await button.focus();
        expect(await visible(), name).toBe(true);
      }
      const metrics = await chip.evaluate(el => {
        const frame = el.closest("[data-window-frame]")!;
        const top = el.getAttribute("data-dock") === "top";
        const depth = getComputedStyle(frame).getPropertyValue(top ? "--window-frame-top-clearance" : "--window-frame-bottom-clearance");
        const bounds = frame.getBoundingClientRect(), cap = el.getBoundingClientRect();
        return { edge: top ? cap.top - bounds.top : bounds.bottom - cap.bottom, clearance: parseFloat(depth), cap: cap.height, body: bounds.height - cap.height, row: el.querySelector("button")!.offsetHeight };
      });
      expect(metrics.edge, name).toBeCloseTo(0);
      expect(metrics.clearance, name).toBeCloseTo(metrics.cap);
      expect(metrics.body, name).toBeGreaterThanOrEqual(compact.minimumBodyRows * metrics.row);
      for (const index of [0, compact.items - 1]) {
        const row = page.getByText("Row "+index, { exact: true });
        await row.scrollIntoViewIfNeeded();
        await row.click({ trial: true });
      }
    }
    const group = locale === "de" ? "Werkzeuge" : "Tools";
    await page.evaluate(input => Reflect.get(window, "mount")(input), { anchor, locale, tabs, group });
    const list = page.getByRole("tablist");
    await list.waitFor();
    const root = page.locator("[data-window-frame-chip]").getByRole("button", { name: group, exact: true });
    await root.focus();
    await page.keyboard.press("Tab");
    const selected = list.locator('[aria-selected="true"]');
    const focused = () => selected.evaluate(tab => {
      const b = tab.getBoundingClientRect();
      return document.activeElement === tab && tab.contains(document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2));
    });
    await expect.poll(focused).toBe(true);
    for (const [key, index] of [["ArrowRight", 0], ["End", tabs.length - 1], ["Home", 0], ["ArrowLeft", tabs.length - 1]] as const) {
      await page.keyboard.press(key);
      await expect.poll(() => selected.textContent()).toBe(tabs[index]);
      await expect.poll(focused).toBe(true);
      expect(await list.locator('[tabindex="0"]').count()).toBe(1);
    }
    await page.locator("main").evaluate(el => { el.style.height = "420px"; });
    const branches = page.locator('[data-slot="tree-branch-nav"]');
    const cells = branches.locator("[data-shared-border-cell]");
    await branches.scrollIntoViewIfNeeded();
    const edges = await cells.evaluateAll(nodes => nodes.map(node => {
      const { left, right, height } = node.getBoundingClientRect();
      return { left, right, height };
    }));
    expect(edges).toHaveLength(3);
    for (let i = 1; i < edges.length; i++) {
      expect(edges[i]!.left).toBeCloseTo(edges[i - 1]!.right);
      expect(edges[i]!.height).toBeCloseTo(edges[0]!.height);
    }
    const buttons = branches.getByRole("button");
    expect(await buttons.first().isDisabled()).toBe(true);
    await buttons.last().click();
    expect(await buttons.last().isDisabled()).toBe(true);
    expect(await page.locator('[id="alternate"]').count()).toBe(1);
    await buttons.first().click();
    expect(await page.locator('[id="original"]').count()).toBe(1);
    expect(errors).toEqual([]);
  } finally {
    await page.close();
  }
}, 30000);
