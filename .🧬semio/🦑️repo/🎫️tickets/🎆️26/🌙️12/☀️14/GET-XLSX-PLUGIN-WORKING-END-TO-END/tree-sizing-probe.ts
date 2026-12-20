import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import cases from './tree-sizing-cases.json' with { type: 'json' };
const root = resolve(import.meta.dir, '../../../../../../..');
const { repoPlaywrightBrowsersPath } = await import(join(root, '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts'));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(root);
const { chromium } = createRequire(join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json'))('playwright');
const { treePropertyHeaderGridStyle } = await import(join(root, '🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎨️chrome/🟦️.tsx'));
const browser = await chromium.launch();
try {
 const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
 await page.goto('data:text/html,<meta charset=utf-8>');
 const result = await page.evaluate(({original, cases}) => {
   const run = (track: string, width: number, inputWidth: number, buttonWidth: number) => {
     const row = document.createElement('div'); row.style.cssText = `display:grid;width:${width}px;grid-template-columns:${track};gap:2px;--tree-value-column:160px`;
     const main = document.createElement('div'); main.style.cssText = 'display:flex;min-width:0;overflow:hidden';
     const label = document.createElement('button'); label.textContent = 'Sheet1'; label.style.cssText = 'display:flex;flex:1 1 auto;min-width:0;overflow:hidden;padding:0;border:0'; main.append(label);
     const control = document.createElement('div'); control.style.cssText = 'min-width:0;width:100%;max-width:100%;display:flex;overflow-x:clip';
     const group = document.createElement('div'); group.style.cssText = 'display:flex';
     const input = document.createElement('input'); input.style.width = `${inputWidth}px`;
     const button = document.createElement('button'); button.textContent = 'Remove worksheet'; button.style.width = `${buttonWidth}px`;
     group.append(input, button); control.append(group); row.append(main, control); document.body.append(row);
     const value = { row: row.getBoundingClientRect().width, label: label.getBoundingClientRect().width, main: main.getBoundingClientRect().width, control: control.getBoundingClientRect().width, columns: getComputedStyle(row).gridTemplateColumns };
     row.remove(); return value;
   };
   const bounded = 'minmax(0, 1fr) fit-content(60%)';
   return { original: run(original, cases.narrow.row, cases.narrow.input, cases.narrow.button), bounded: run(bounded, cases.narrow.row, cases.narrow.input, cases.narrow.button), ordinaryOriginal: run(original, cases.ordinary.row, cases.ordinary.input, cases.ordinary.button), ordinaryBounded: run(bounded, cases.ordinary.row, cases.ordinary.input, cases.ordinary.button) };
 }, {original: treePropertyHeaderGridStyle.gridTemplateColumns!, cases});
 console.log(JSON.stringify(result));
 assert(result.original.label < cases.narrow.maximumOriginalLabel); assert(result.bounded.label > cases.narrow.minimumBoundedLabel);
} finally { await browser.close(); }
