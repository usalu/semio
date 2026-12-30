// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../🧪️tests/🌐️chromium-launch/styles.ts";
import fixture from "./seam.json";

it("shares the seam between a tree header action and its trailing checkbox", async () => {
  const base = resolve(import.meta.dirname, "../../../../🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, write: false, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { useState } from "react";
      import { Tree } from "../../🟦️.tsx";
      import { sharedBorderCellOwner } from "../../../🗂️WindowChrome/shared-border.ts";
      window.cellOwner = sharedBorderCellOwner;
      function App() {
        const [checked, setChecked] = useState(false);
        return <Tree sections={[{id:"rows", label:"Rows", actions:[
          {icon:<span aria-hidden="true">+</span>, text:"Add", onClick:() => document.body.dataset.presses = String(Number(document.body.dataset.presses || 0) + 1)},
          {kind:"checkbox", checked, ariaLabel:"Visible", onCheckedChange:setChecked},
        ], items:[]}]} />;
      }
      createRoot(document.querySelector("main")).render(<App />);
    ` },
  });
  const browser = await launchChromium();
  try {
    const page = await browser.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.setContent('<!doctype html><html lang="en"><body class="semio-scope"><main></main></body></html>');
    await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
    const group = page.locator('[data-slot="tree-header-actions"]');
    await group.waitFor({ timeout: 5000 });
    const settle = await observeFixtureStyles(page, theme);
    await settle();
    const geometry = await group.evaluate(group => {
      const button = group.querySelector<HTMLElement>('button')!;
      const checkbox = group.querySelector<HTMLElement>('[data-slot="tree-action-checkbox-wrapper"]')!;
      return { gap: checkbox.getBoundingClientRect().left - button.getBoundingClientRect().right,
        owner: (window as any).cellOwner(checkbox) === group };
    });
    expect(geometry).toEqual({ gap: fixture.gap, owner: fixture.owner });
    await group.hover({ timeout: 5000 });
    await page.getByRole("checkbox", { name: "Visible" }).check({ timeout: 5000 });
    expect(await page.getByRole("checkbox", { name: "Visible" }).isChecked()).toBe(fixture.toggle);
    await page.getByRole("button", { name: "Add" }).click({ timeout: 5000 });
    expect(await page.locator("body").getAttribute("data-presses")).toBe(fixture.buttonPresses);
    expect(errors).toEqual([]);
  } finally { await browser.close(); }
}, 30000);
