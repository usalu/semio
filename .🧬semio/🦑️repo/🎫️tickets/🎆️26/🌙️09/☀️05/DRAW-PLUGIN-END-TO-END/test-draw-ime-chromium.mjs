import assert from "node:assert/strict";
import { readFile, mkdir, writeFile, mkdtemp, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join, resolve } from "node:path";
import { chromium, webkit } from "playwright";

const host = resolve(process.argv[2]);
const ui = resolve("🧰️framework/🔨️modules/🖱️ui");
const fixture = JSON.parse(await readFile(join(host, "🧪️tests/🧫️fixtures/📝️text/ime-handoff.json"), "utf8"));
const { overlay } = JSON.parse(await readFile(join(ui, "🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
const rearm = JSON.parse(await readFile(join(host, "🧪️tests/🧫️fixtures/📝️text/type-ahead-rearm.json"), "utf8"));
const recovery = JSON.parse(await readFile(join(host, "🧪️tests/🧫️fixtures/📝️text/type-ahead-recovery.json"), "utf8"));
const generated = fileURLToPath(new URL("🗑️generated", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "ime-chrome-"));
try {
  const entry = join(folder, "entry.tsx");
  await writeFile(entry, `
    import {createElement, useRef} from "react";
    import {createRoot} from "react-dom/client";
    import {flushSync} from "react-dom";
    import {useCanvasTypeAheadV1} from ${JSON.stringify(join(host, "🔤️type-ahead/🟦️.tsx"))};
    import {Canvas2dTextOverlay,parseCanvas2dTextOverlay} from ${JSON.stringify(join(host, "🔤️text-overlay/🟦️.tsx"))};
    const labels = { name:"Draw", kept:"kept", tooLong:"refused", late:"late", retry:"retry",resume:"continue", copy:"copy", copied:"copied",copyFailed:"failed",discard:"discard" };
    const camera = {current:{x:0,y:0,zoom:1}};
    const events = [];
    function Host({published}) {
      const surface = useRef(null);
      const text = parseCanvas2dTextOverlay(JSON.stringify([{role:"meta",textEdit:published}]));
      const ahead = useCanvasTypeAheadV1({surface,camera,ahead:{release:true,boxes:[]},editing:text!==null,labels});
      return <div ref={surface} tabIndex={0} style={{width:500,height:300,position:"relative"}}>
        <canvas width={500} height={300} onPointerUp={event => {
          const box = event.currentTarget.getBoundingClientRect();
          ahead.physicalPress("release",event.clientX-box.left,event.clientY-box.top);
        }} />
        {ahead.element}
        <Canvas2dTextOverlay published={text} camera={camera.current} viewportWidth={500} viewportHeight={300}
          surface={surface} onDispatch={(action,args) => events.push([action,args])}
          prepareTyped={ahead.prepare} takeTyped={ahead.take} deferTyped={ahead.defer} holdsUnsettledText={ahead.holdsUnsettledText} />
      </div>;
    }
    const root = createRoot(document.getElementById("root"));
    const trace = [];
    for (const type of ["compositionstart","compositionupdate","compositionend","beforeinput","input"]) {
      document.addEventListener(type, event => {
        if (event.target instanceof HTMLTextAreaElement) {
          trace.push({type, trusted:event.isTrusted, data:event.data, value:event.target.value,
            ahead:event.target.hasAttribute("data-text-ahead")});
        }
      }, true);
    }
    window.drawImeFixture = {publish: published => flushSync(() => root.render(createElement(Host,{published}))),events,trace};
    window.drawImeFixture.publish();
  `);
  const facades = {
    "@semio-tech/ui-react": `export { SharedBorderRow,SharedBorderRowCell } from ${JSON.stringify(join(ui, "🧱️elements/🪢️SharedBorderRow/🟦️.tsx"))};`,
    "@semio-tech/framework": [
      `export * from ${JSON.stringify(join(ui, "🎬️scene/🔤️text-overlay/🟦️.ts"))};`,
      `export {canvas2dLayerRecords} from ${JSON.stringify(join(ui, "🎬️scene/🛤️lanes/🧩️records/🟦️.ts"))};`,
      `export {applyPinchToCamera} from ${JSON.stringify(resolve("🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts"))};`,
    ].join("\n"),
  };
  const build = await Bun.build({
    entrypoints: [entry], target: "browser", format: "esm",
    define: { "process.env.NODE_ENV": JSON.stringify("production") },
    plugins: [{
      name: "draw-ime-browser-entry",
      setup(build) {
        build.onResolve({ filter: /^@semio-tech\/(?:ui-react|framework)$/u }, ({path}) => ({path, namespace:"ime-import"}));
        build.onResolve({ filter: /(?:⏯️tool-run-trace|📋️clipboard-activation|🧭️navigation)\/🟦️\.tsx?$/u }, ({path}) => ({
          path: path.includes("tool-run-trace") ? "reduced-motion" : path.includes("clipboard-activation") ? "clipboard" : "space-key",
          namespace: "ime-import",
        }));
        build.onLoad({ filter: /.*/u, namespace: "ime-import" }, ({path}) => ({
          contents: facades[path] ?? {
            "reduced-motion": "export const usePrefersReducedMotion = () => true;",
            clipboard: "export function writeSystemClipboardText(){throw Error('Unexpected clipboard use');}",
            "space-key": "export const canvasSpaceHeldV1 = () => false;",
          }[path],
          loader: "ts",
          resolveDir: process.cwd(),
        }));
      },
    }],
  });
  assert(build.success, build.logs.join("\n"));
  const text = await build.outputs[0].text();
  const isWebKit = process.argv.includes("--webkit");
  const browser = isWebKit ? await webkit.launch() : await chromium.launch({ channel: "chrome", headless: true });
  const engineName = isWebKit ? "WebKit" : "Chromium";
  const scenarios = isWebKit ? [] : fixture.cases;
  const mount = async page => {
    await page.setContent('<button id="outside">Outside</button><div id="root"></div>');
    await page.evaluate(async text => {
      const url = URL.createObjectURL(new Blob([text], {type:"text/javascript"}));
      try { await import(url); } finally { URL.revokeObjectURL(url); }
    }, text);
  };
  try {
    for (const row of scenarios) {
      const page = await browser.newPage({ viewport: {width:800,height:600} });
      const client = await page.context().newCDPSession(page);
      try {
        await mount(page);
        await page.locator("canvas").click({ position:{x:100,y:75} });
        await page.waitForFunction(() => document.activeElement?.hasAttribute("data-text-ahead"));
        await client.send("Input.imeSetComposition", { text: row.interim, selectionStart: row.interim.length, selectionEnd: row.interim.length });
        const draft = { ...overlay, id:"draft-" + row.boundary, live: row.live, ...(row.limit === null ? {} : {limit:row.limit}) };
        await page.evaluate(published => window.drawImeFixture.publish(published), draft);
        if (row.intermediate) await client.send("Input.imeSetComposition", {
          text: row.intermediate, selectionStart: row.intermediate.length, selectionEnd: row.intermediate.length,
        });
        assert(await page.evaluate(() => document.activeElement?.hasAttribute("data-text-ahead")), row.name + " lost IME focus");
        if (row.boundary === "withdrawn") await page.evaluate(() => window.drawImeFixture.publish(null));
        if (row.boundary === "replacement") await page.evaluate(draft => window.drawImeFixture.publish({...draft,id:"replacement"}), draft);
        await client.send("Input.insertText", {text:row.committed});
        await page.waitForFunction(() => window.drawImeFixture.trace.some(event => event.type === "compositionend" && event.ahead));
        if (row.expected !== null || row.boundary === "refused") {
          const resume = page.getByRole("button", {name:"continue", exact:true});
          try {
            await page.waitForFunction(({action, expected, boundary}) => {
              const dispatched = window.drawImeFixture.events.some(([name, args]) =>
                name === action && (boundary === "refused" ? args.refused : args.value === expected));
              const frame = document.querySelector("[data-text-ahead-frame]");
              const available = frame && getComputedStyle(frame).visibility === "visible" &&
                [...frame.querySelectorAll("button")].some(button => button.textContent === "continue");
              return dispatched || available;
            }, {action:overlay.actions.input,expected:row.expected,boundary:row.boundary}, {timeout:3000});
            if (await resume.isVisible()) await resume.click();
          } catch (error) {
            const state = await page.evaluate(() => ({
              trace:window.drawImeFixture.trace, actions:window.drawImeFixture.events,
              draft:document.querySelector("[data-text-ahead]")?.value,
              editor:document.querySelector("[data-canvas-text-overlay]")?.value,
              active:document.activeElement?.outerHTML.slice(0,200),
            }));
            throw Error(row.name + ": " + JSON.stringify(state), {cause:error});
          }
        }
        if (row.expected !== null) {
          await page.waitForFunction(expected => document.querySelector("[data-canvas-text-overlay]")?.value === expected, row.expected, {timeout:3000});
        }
        if (row.boundary === "refused") {
          await page.waitForFunction(() => window.drawImeFixture.events.some(([, args]) => args.refused), undefined, {timeout:3000});
        }
        const result = await page.evaluate(() => ({
          trace:window.drawImeFixture.trace,
          eventual:document.querySelector("[data-canvas-text-overlay]")?.value ?? null,
          kept:document.querySelector("[data-text-ahead]")?.value ?? null,
          actions:window.drawImeFixture.events,
        }));
        assert(result.trace.some(event => event.trusted && event.ahead && event.type === "compositionstart"));
        assert(result.trace.some(event => event.trusted && event.ahead && event.type === "input" && event.value === row.committed), JSON.stringify(result));
        assert(result.trace.some(event => event.ahead && event.type === "compositionend" && event.data === row.committed), JSON.stringify(result));
        if (row.expected === null) {
          assert.equal(result.kept, row.committed, row.name);
          assert.notEqual(result.eventual, row.committed, row.name);
          if (row.boundary === "refused") {
            assert.equal(result.actions.length, 1, row.name + ": " + JSON.stringify(result.actions));
            const [[action, args]] = result.actions;
            assert.equal(action, overlay.actions.input);
            assert.equal(args.refused, true);
            assert.equal(args.value, overlay.value);
          } else {
            assert.equal(result.actions.length, 0, row.name + ": " + JSON.stringify(result.actions));
          }
        } else {
          assert.equal(result.eventual, row.expected, row.name);
          assert.deepEqual(result.actions.map(([action,args]) => [action,args.value]), [[overlay.actions.input,row.expected]], row.name);
        }
        console.log("Chromium IME: " + row.name);
      } finally { await client.detach(); await page.close(); }
    }
    for (const row of rearm.cases) {
      const page = await browser.newPage({ viewport: {width:800,height:600} });
      try {
        await mount(page);
        await page.locator("canvas").click({ position:{x:80,y:45} });
        await page.waitForFunction(() => document.activeElement?.hasAttribute("data-text-ahead"));
        await page.keyboard.insertText(rearm.typed);
        if (row.retry) {
          await page.getByRole("button", {name:"Outside"}).click();
          await page.getByRole("button", {name:"retry", exact:true}).click();
        } else {
          await page.locator("canvas").click({ position:{x:440,y:250} });
        }
        await page.evaluate(draft => window.drawImeFixture.publish(draft), {...overlay,id:"rearmed",live:false});
        await page.waitForSelector("[data-canvas-text-overlay]", {state:"attached"});
        const result = await page.evaluate(action => ({
          retained:document.querySelector("[data-text-ahead]")?.value,
          transferred:window.drawImeFixture.events.find(([name]) => name === action)?.[1]?.value ?? null,
        }), overlay.actions.input);
        assert.deepEqual(result, {retained:row.retained,transferred:row.transferred}, row.name);
        console.log(engineName + " pending text: " + row.name);
      } finally { await page.close(); }
    }
    for (const row of recovery.cases) {
      const page = await browser.newPage({ viewport: {width:800,height:600} });
      try {
        await mount(page);
        await page.locator("canvas").click({ position:{x:80,y:45} });
        await page.waitForFunction(() => document.activeElement?.hasAttribute("data-text-ahead"));
        await page.keyboard.insertText(recovery.typed);
        await page.locator("canvas").click({ position:{x:440,y:250} });
        const draft = page.locator("[data-text-ahead]");
        const group = page.locator("[data-text-ahead-frame]");
        await page.getByText("kept", {exact:true}).waitFor();
        assert.equal(await draft.inputValue(), recovery.typed);
        if (row.mode === "discard") {
          const discard = page.getByRole("button", {name:"discard",exact:true});
          assert.equal(await discard.isVisible(), true, row.name);
          await discard.click();
        } else {
          await page.keyboard.press("Tab");
          assert.equal(await draft.evaluate(node => document.activeElement === node), true, row.name);
          if (row.mode === "late") {
            await page.evaluate(draft => window.drawImeFixture.publish(draft), {...overlay,id:"unrelated-editor",live:false});
            await page.getByText("late", {exact:true}).waitFor({timeout:3000});
            assert.equal(await draft.inputValue(), recovery.typed);
            assert.deepEqual(await page.evaluate(() => window.drawImeFixture.events), []);
            console.log(engineName + " draft recovery: " + row.name);
            continue;
          }
          await draft.evaluate(node => node.setSelectionRange(node.value.length, node.value.length));
          await page.keyboard.insertText(row.append);
          assert.equal(await draft.inputValue(), recovery.typed + row.append);
          const retry = page.getByRole("button", { name:"retry", exact:true });
          if (isWebKit) await retry.focus();
          else await page.keyboard.press("Tab");
          assert.equal(await retry.evaluate(node => document.activeElement === node), true);
          await page.keyboard.press("Escape");
        }
        await group.waitFor({state:"hidden",timeout:3000});
        assert.equal(await draft.inputValue(), "");
        const outcome = await page.evaluate(() => ({
          surfaceFocused: document.activeElement === document.querySelector("#root > div"),
          editorActions: window.drawImeFixture.events,
        }));
        assert.deepEqual(outcome, {surfaceFocused:true,editorActions:[]}, row.name);
        console.log(engineName + " draft recovery: " + row.name);
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
} finally { await rm(folder, {recursive:true, force:true}); }
