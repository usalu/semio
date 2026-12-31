const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { dirname, resolve } = require("node:path");
const { build } = require("esbuild");
const { chromium } = require("playwright");

const ui = "🧰️framework/🔨️modules/🖱️ui";
const stylesheet = resolve(ui, "🧵️styles/🎨️.css");
const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const preview = fixture.openingShares.find(row => row.window === "flow-preview");
const titles = new Map(fixture.flowProfiles.flatMap(profile => profile.panes.map(([id, title]) => [id, title])));
const profiles = [...fixture.flowProfiles, { mode: "reopened-preview", panes: preview.expected.map(([id, share]) => [id, titles.get(id), share]) }];

async function main() {
  const compiler = await require("@tailwindcss/node").compile(readFileSync(stylesheet, "utf8"), {
    base: dirname(stylesheet),
    onDependency() {},
  });
  const bundle = await build({
    stdin: { resolveDir: process.cwd(), loader: "tsx", contents: `
      import React from "react";
      import {createRoot} from "react-dom/client";
      import {Canvas, Mode} from "./${ui}/🧱️elements/🎨️Canvas/🟦️.tsx";
      import {Layout} from "./${ui}/🧱️elements/📐️Layout/🟦️.tsx";
      import {uiDataLabel} from "./${ui}/🧱️elements/🎗️UiLabel/🟦️.tsx";
      import {ShellScopeProvider,createShellScope} from "./${ui}/🧱️elements/🐚️ShellScope/🟦️.tsx";
      import {createMemoryStoragePort} from "./${ui}/🔨️modules/🗄️storage-port/🟦️.ts";
      const {panes} = window.flowLayoutProfile;
      const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"});
      scope.rootRef.current=document.body;
      const windows=panes.map(([id,title])=>({id,title:uiDataLabel(title),iconId:"app-window",children:<button>{title}</button>}));
      const layout={kind:"split",axis:"horizontal",children:panes.map(([id,,size])=>({kind:"stack",activeWindowId:id,size,children:[{kind:"window",windowKindId:id}]}))};
      createRoot(document.querySelector("main")).render(<ShellScopeProvider scope={scope}><Layout canvas={<Canvas><Mode windows={windows} layout={layout} activeWindowId={windows[0].id}/></Canvas>}/></ShellScopeProvider>);
    ` },
    loader: { ".css": "empty" }, bundle: true, jsx: "automatic", write: false, logLevel: "silent",
    define: { "process.env.NODE_ENV": '"production"' },
  });
  const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--disable-gpu"] });
  try {
    for (const profile of profiles) {
      for (const width of [834, 1440]) {
        const page = await browser.newPage({ viewport: { width, height: 900 } });
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.setContent('<!doctype html><html lang="en"><body class="semio-scope" style="margin:0"><main style="width:100vw;height:100vh"></main></body></html>');
        await page.evaluate(value => window.flowLayoutProfile = value, profile);
        await page.addScriptTag({ content: bundle.outputFiles[0].text });
        const stack = page.locator('[data-slot="mode-dock-stack"]');
        await stack.first().waitFor();
        const style = await page.addStyleTag({ content: " " });
        const classes = new Set();
        for (let iteration = 0; iteration < 4; iteration++) {
          for (const token of await page.evaluate(() => [...document.querySelectorAll("[class]")].flatMap(element => [...element.classList]))) classes.add(token);
          await style.evaluate((node, css) => node.textContent = css, compiler.build([...classes]));
          await page.evaluate(() => new Promise(requestAnimationFrame));
        }
        assert.deepEqual(errors, []);
        assert.equal(await stack.count(), profile.panes.length);
        const bounds = await stack.evaluateAll(elements => elements.map(element => {
          const bounds = element.getBoundingClientRect();
          return [element.querySelector("[data-window-id]").getAttribute("data-window-id"), bounds.left, bounds.width, bounds.right];
        }));
        let edge = 0;
        for (const [index, [id, left, actualWidth, right]] of bounds.entries()) {
          const [expectedId, , share] = profile.panes[index];
          assert.equal(id, expectedId);
          assert.ok(Math.abs(left - edge) <= 1, JSON.stringify({ profile, width, left, edge }));
          assert.ok(Math.abs(actualWidth - share * width) <= 1, JSON.stringify({ id, actualWidth, expected: share * width }));
          edge = right;
        }
        assert.ok(Math.abs(edge - width) <= 1);
        const seamSamples = await page.evaluate(edges => {
          const segments = [];
          for (const element of document.querySelectorAll("[data-shared-border-segment]")) {
            if (!element.getClientRects().length || getComputedStyle(element).stroke === "none") continue;
            const matrix = element.getScreenCTM();
            if (!matrix) continue;
            let previous;
            for (const [, command, x, y] of element.getAttribute("d").matchAll(/([ML])\s*(-?[\d.]+)\s+(-?[\d.]+)/g)) {
              const point = new DOMPoint(Number(x), Number(y)).matrixTransform(matrix);
              if (command === "L" && previous) segments.push([previous, point]);
              previous = point;
            }
          }
          return edges.flatMap(edge => [240.3, 380.3, 550.3, 700.3].map(y => segments.filter(([a,b]) =>
            Math.abs(a.x - b.x) < 0.1 && Math.abs(a.x - edge) <= 1.5 && y > Math.min(a.y, b.y) && y < Math.max(a.y, b.y)
          ).length));
        }, bounds.slice(0, -1).map(([, , , right]) => right));
        assert.ok(seamSamples.every(count => count === 1), JSON.stringify({ mode: profile.mode, width, seamSamples }));
        console.log(JSON.stringify({ mode: profile.mode, width, bounds, seamSamples: seamSamples.length }));
        await page.close();
      }
    }
  } finally {
    await browser.close();
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
