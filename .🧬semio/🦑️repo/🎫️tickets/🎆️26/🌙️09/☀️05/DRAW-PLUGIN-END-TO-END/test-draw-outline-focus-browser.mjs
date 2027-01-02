import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile, mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join, resolve } from "node:path";

const [host, focusModule] = process.argv.slice(2).map(path => resolve(path));
const ticket = fileURLToPath(new URL(".", import.meta.url));
const generated = join(ticket, "🗑️generated");
const ui = resolve("🧰️framework/🔨️modules/🖱️ui");
const fixture = JSON.parse(await readFile(join(host, "🧪️tests/🌳️outline/focus-retirement.json"), "utf8"));
const paging = JSON.parse(await readFile(join(host, "🧪️tests/🌳️outline/paging-publication.json"), "utf8"));
const outlinePath = join(host, "🌳️outline/🟦️.tsx");
const production = await readFile(outlinePath, "utf8");
const opening = production.indexOf("  const shown = outline != null && outline.rows.length > 0;");
const closing = production.indexOf("\n}\n\nfunction SelectionOutlinePanelV1", opening);
assert(opening >= 0 && closing > opening);
const previous = production.slice(0, opening)
  + '  return outline?.rows.length ? <SelectionOutlinePanelV1 outline={outline} onAction={onAction} onLeave={onLeave} /> : null;'
  + production.slice(closing)
    .replace(', onLeave, attachPanel }:', ', onLeave }:')
    .replace('; readonly attachPanel: (element: HTMLElement | null) => void', '')
    .replace('      ref={attachPanel}\n', '');
const impl = {
  "@semio-tech/ui-react": [
    `export { SharedBorderRow } from ${JSON.stringify(join(ui, "🧱️elements/🪢️SharedBorderRow/🟦️.tsx"))};`,
    `export { windowChromeScrollClearanceVar } from ${JSON.stringify(join(ui, "🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx"))};`,
    'export { useTranslation } from "react-i18next";',
  ].join("\n"),
  "@semio-tech/framework": `export { canvas2dLayerRecords } from ${JSON.stringify(join(ui, "🎬️scene/🛤️lanes/🧩️records/🟦️.ts"))};`,
};
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const engines = [["Chromium", chromium, { channel: "chrome" }]];
if (existsSync(webkit.executablePath())) engines.push(["WebKit", webkit, {}]);

await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "outline-browser-"));
try {
  const entry = join(folder, "entry.tsx");
  await writeFile(entry, `
    import {createElement} from "react";
    import {createRoot} from "react-dom/client";
    import {flushSync} from "react-dom";
    import {createInstance} from "i18next";
    import {I18nextProvider} from "react-i18next";
    import {SelectionOutlineV1} from ${JSON.stringify(outlinePath)};
    import {focusDrawingSurfaceV1} from ${JSON.stringify(focusModule)};
    export async function mountPaging() {
      const language = createInstance();
      await language.init({lng:"en", resources:{en:{translation:{}}}});
      const surface = document.createElement("section");
      const container = document.createElement("div");
      surface.tabIndex = 0;
      surface.dataset.drawingSurface = "";
      surface.append(container);
      document.body.append(surface);
      const root = createRoot(container);
      const replies = [];
      const before = {label:"Layer pages", hint:"", domainId:"layers", granularity:"layer", total:130, offset:0,
        before:null, after:"c", summary:"0 selected", page:{action:"outlinePage",anchor:"a",step:50,earlier:"Earlier",later:"Later"},
        rows:[{id:"a",label:"A",selected:false},{id:"b",label:"B",selected:false}]};
      const next = {...before,offset:50,before:"b",after:"e",rows:[{id:"c",label:"C",selected:false},{id:"d",label:"D",selected:false}]};
      const render = outline => flushSync(() => root.render(createElement(I18nextProvider,{i18n:language},
        createElement(SelectionOutlineV1,{outline,onAction:()=>new Promise(resolve=>replies.push(resolve)),onLeave:()=>focusDrawingSurfaceV1(surface)}))));
      render(before);
      const listbox = container.querySelector('[role="listbox"]');
      listbox.focus();
      return {
        accept: async () => { replies[0]?.(); await Promise.resolve(); await new Promise(resolve=>requestAnimationFrame(resolve)); },
        publish: () => render(next),
        replace: () => render({...before,domainId:"changed",page:{...before.page,anchor:"new"}}),
        read: () => ({calls:replies.length,busy:listbox.getAttribute("aria-busy")==="true",focused:document.activeElement===listbox}),
        close: () => { flushSync(() => root.unmount()); surface.remove(); },
      };
    }
    export async function verify(fixture) {
      const language = createInstance();
      await language.init({lng:"en", resources:{en:{translation:{}}}});
      const held = {label:"Layers", hint:"", domainId:"layers", granularity:"layer", total:2, offset:0,
        before:null, after:null, summary:"1 selected", page:{domainId:"options", granularity:"option", keep:[], anchor:"a", step:50},
        rows:[{id:"a", label:"A", selected:true}, {id:"b", label:"B", selected:false}]};
      return fixture.map(({start, transition}) => {
        const surface = document.createElement("section");
        const elsewhere = document.createElement("button");
        const container = document.createElement("div");
        surface.tabIndex = 0;
        surface.dataset.drawingSurface = "";
        surface.append(container);
        document.body.append(surface, elsewhere);
        const root = createRoot(container);
        let leaves = 0;
        const render = outline => flushSync(() => root.render(createElement(I18nextProvider, {i18n:language},
          createElement(SelectionOutlineV1, {outline, onAction:()=>{}, onLeave:() => {
            leaves++; focusDrawingSurfaceV1(surface);
          }}))));
        render(held);
        const listbox = container.querySelector('[role="listbox"]');
        const button = container.querySelector("button");
        const starts = {listbox, button, elsewhere};
        starts[start].focus();
        if (document.activeElement !== starts[start]) throw new Error("Cannot establish starting focus: " + start);
        if (transition === "unmount") flushSync(() => root.unmount());
        else render(transition === "updated" ? {...held, summary:"Updated"} :
          transition === "empty" ? {...held, total:0, rows:[]} : null);
        const targets = {surface, elsewhere, body:document.body, listbox};
        const focus = Object.keys(targets).find(key => targets[key] === document.activeElement);
        if (transition !== "unmount") flushSync(() => root.unmount());
        surface.remove();
        elsewhere.remove();
        return {focus, leaves};
      });
    }
  `);
  const bundles = [];
  for (const source of [previous, production]) {
    const build = await Bun.build({
      entrypoints: [entry], target: "browser", format: "esm",
      define: { "process.env.NODE_ENV": JSON.stringify("production") },
      plugins: [{
        name: "draw-outline-browser-entry",
        setup(build) {
          build.onResolve({ filter: /^@semio-tech\/(?:ui-react|framework)$/u }, ({path}) => ({path, namespace:"outline-import"}));
          build.onLoad({ filter: /.*/u, namespace: "outline-import" }, ({path}) => ({
            contents: impl[path], loader: "ts", resolveDir: process.cwd(),
          }));
          build.onLoad({ filter: /🌳️outline\/🟦️\.tsx$/u }, ({path}) => path === outlinePath ? {
            contents: source, loader: "tsx", resolveDir: join(host, "🌳️outline"),
          } : undefined);
        },
      }],
    });
    assert(build.success, build.logs.join("\n"));
    bundles.push(await build.outputs[0].text());
  }
  for (const [name, engine, options] of engines) {
    const browser = await engine.launch({ headless: true, ...options });
    try {
      const page = await browser.newPage();
      const run = text => page.evaluate(async ({text, fixture}) => {
        const url = URL.createObjectURL(new Blob([text], {type:"text/javascript"}));
        try { return await (await import(url)).verify(fixture); }
        finally { URL.revokeObjectURL(url); }
      }, {text, fixture});
      const old = await run(bundles[0]);
      const current = await run(bundles[1]);
      const expected = fixture.map(({focus, leaves}) => ({focus, leaves}));
      assert.equal(old.filter((row, i) => row.focus !== expected[i].focus).length, 3, name + " baseline");
      assert.deepEqual(current, expected, name + " current");
      console.log(name + " verified all " + current.length + " Draw outline focus transitions");
      for (const test of paging.cases.filter(row => row.steps.includes("publish") || row.steps.includes("replace"))) {
        const handle = await page.evaluateHandle(async text => {
          const url = URL.createObjectURL(new Blob([text],{type:"text/javascript"}));
          try { return await (await import(url)).mountPaging(); }
          finally { URL.revokeObjectURL(url); }
        }, bundles[1]);
        try {
          await page.keyboard.press("PageDown");
          for (const [index,step] of test.steps.entries()) {
            if (step === "press") await page.keyboard.press("PageDown");
            else await handle.evaluate((mounted,step) => mounted[step === "acceptFirst" ? "accept" : step](), step);
            assert.deepEqual(await handle.evaluate(mounted => mounted.read()), {
              calls:test.calls[index],busy:test.busy[index],focused:true,
            }, name + " " + test.name + " " + step);
          }
          console.log(name + " verified " + test.name);
        } finally {
          await handle.evaluate(mounted => mounted.close());
          await handle.dispose();
        }
      }
    } finally { await browser.close(); }
  }
  if (engines.length === 1) console.log("The managed WebKit executable was unavailable; Chromium ran.");
} finally { await rm(folder, {recursive:true, force:true}); }
