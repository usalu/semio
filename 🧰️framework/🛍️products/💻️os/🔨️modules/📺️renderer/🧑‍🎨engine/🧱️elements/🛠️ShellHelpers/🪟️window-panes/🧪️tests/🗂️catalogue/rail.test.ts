// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import fixture from "./rail.json";
import ownership from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/ownership.json";

const ui = resolve(import.meta.dirname, "../../../../../../../../../../🔨️modules/🖱️ui");

it("identifies the exact window and destination of a focused utility pager", () => {
  for (const { focus, window, start, transfer } of fixture.utilityFocus) {
    const target = /^framework\.utility\.page\.(\d+)\.(.+)$/u.exec(focus ?? "");
    expect(target?.[2] === window && Number(target[1]) === start).toBe(transfer);
  }
});

it("keeps panel search visible and editor content reachable in fixed and auto-sized hosts", async () => {
  const base = resolve(ui, "🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, jsx: "automatic", format: "esm", outfile: "rail.js", write: false, external: ["node:*"], define: { "import.meta.vitest": "undefined", "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { ShellScopeProvider, createShellScope } from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "../../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";

      import { UnsavedMarker } from "../../../../🏛️ShellHost/🚪️close-guard/🟦️.tsx";
      import { TimeTravelWindowIndicator } from "../../../⏪️time-travel/🟦️.tsx";
      import { Window as EditorWindow } from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx";
      import { Search } from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx";
      import { Layout } from "@semio-tech/ui-react";
      import { buildToolTabs, buildCommandCategoryTabs } from "../../../🎛️command-registry/🟦️.tsx";
      import { WindowFaultStatus } from "../../../../🏛️ShellHost/🎚️shell-model/🟦️.tsx";
      import { WindowActionPane, WindowCataloguePane } from "../../🟦️.tsx";
      import fixture from "./rail.json";
      const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
      scope.rootRef.current = document.body;
      const children = Array.from({ length: fixture.rows }, (_, i) => ({ kind:"toggle", id:"catalogue."+i, label:"Action "+i, text:"Ctrl+K", onChange:{controllerId:"cad",action:"run"} }));
      const groups = [{ kind:"group", id:"draw", label:"Draw", children }];
      const actions = children.map(({id, label}) => ({ id, label, category:"Draw", kind:"mutation", args:[] }));
      const execute = () => window.count++;
      window.count = 0;
      const spec = fixture.panels.find(panel => panel.kind === document.body.dataset.kind);
      const panel = () => {
        if (spec.kind === "scroll") return <Layout canvas={<div />} scrollCanvas />;
        const commands = actions.map(action => ({ definition: { ...action, inPalette:true }, address: { owner: { app: { pluginId:"cad", appId:"draw" } }, commandId:action.id } }));
        const tabs = spec.kind === "tools"
          ? buildToolTabs([{ id:"brush", label:"Brush", iconId:"paintbrush" }], { current: { brush: children.map(row => ({...row, iconId:"paintbrush", pressed:false})) } }, execute)
          : buildCommandCategoryTabs(commands, [{ id:"Draw", label:"Draw" }], { current:null }, { current:{} }, execute, () => {});
        const props = { visible:true, tabs, activeTabPath:[tabs[0].id] };
        return <Layout canvas={<div />} mobile={!spec.anchor} mobilePanel={spec.anchor ? undefined : props} panels={spec.anchor ? { [spec.anchor]:props } : undefined} />;
      };
      const pane = document.body.dataset.kind === "controls"
        ? <EditorWindow id="review" fill active onOpenInNewWindow={execute} onMaximize={execute} onClose={execute}
            controls={<>
              <UnsavedMarker saved={{ kind:"unsaved", pending:1, failure:{code:"folder-write-failed"} }} locale="de" onRetry={execute} />
              <TimeTravelWindowIndicator stage="review" description={fixture.controls.history} />
            </>}
            measures={<div>Measures</div>} actionPane={<div>Actions</div>} search={{input:{id:"find"}}}>
            <div data-viewport="review" />
          </EditorWindow>
        : document.body.dataset.kind === "interaction"
        ? <EditorWindow id="drawing" fill active
            actionPane={<div>{children.map(row => <button key={row.id} className="block">{row.label}</button>)}</div>}
            utilityBar={<div>{children.map(row => <button key={row.id} className="block">{row.label}</button>)}</div>}
            engagement={{ sessionActive:true, status:[{ id:"engagement-step", content:fixture.interaction.step }] }}
            search={{ surface:"interaction", sessionActive:true, input:{id:"length", onSubmit:execute} }}>
            <div data-engagement-viewport tabIndex={0} />
          </EditorWindow>
        : document.body.dataset.kind === "suggestions"
        ? <Search active input={{ id:"draw" }} possibles={children.map((row, i) => ({ id:row.id, label:row.label, onSelect:() => window.count += i+1 }))} />
        : spec ? panel() : document.body.dataset.kind === "fault"
        ? <WindowFaultStatus fault={{ class:"unknown", code:"paint.unknown", message:"x".repeat(256), notice:{en:"Try another layer.",de:"Andere Ebene wählen."} }} />
        : document.body.dataset.kind === "catalogue"
        ? <WindowCataloguePane groups={groups} onExecute={execute} />
        : <WindowActionPane windowId="main" controllerId="cad" actions={actions} stagedArgsByKey={{}} expandedActionId={null} disabled={false} onExecute={execute} />;
      if (document.body.dataset.kind === "editors") {
        for (const id of ["peer", "owner"]) {
          const root = document.createElement("section");
          root.dataset.shellId = id;
          document.querySelector("main").append(root);
          const editor = createShellScope({ shellId:id, storage:createMemoryStoragePort(), initialLocale:id === "peer" ? "de" : "en" });
          editor.rootRef.current = root;
          createRoot(root).render(<ShellScopeProvider scope={editor}>
            <EditorWindow id={id} active search={{ input:{ id, onChange:value => root.dataset.draft = value } }}>
              <button data-viewport={id}>{id}</button>
            </EditorWindow>
          </ShellScopeProvider>);
        }
      } else createRoot(document.querySelector("main")).render(<ShellScopeProvider scope={scope}>{pane}</ShellScopeProvider>);
    ` },
  });
  const browser = await launchChromium();
  try {
    for (const kind of [...fixture.panels.map(spec => spec.kind), "controls", "interaction", "editors", "suggestions", "catalogue", "actions", "fault"]) {
      const page = await browser.newPage();
      for (const example of fixture.utilityAnchors) {
        const anchor = await page.evaluate(({ active, order }) => {
          const host = document.createElement("section");
          document.body.append(host);
          for (const owner of order) {
            const pane = document.createElement("div");
            pane.toggleAttribute("data-active", owner === active);
            const button = document.createElement("button");
            button.dataset.utility = "draw";
            button.style.cssText = "position:fixed;left:" + (owner === "west" ? 12 : 312) + "px";
            pane.append(button);
            host.append(pane);
          }
          const target = host.querySelector("[data-active] [data-utility=draw]");
          const x = target?.getBoundingClientRect().x ?? null;
          host.remove();
          return x;
        }, example);
        expect(anchor).toBe(example.expected);
      }
      for (const example of fixture.utilityPages) {
        const pages = await page.evaluate(({ width, unit, cells }) => {
          const rail = document.createElement("div");
          rail.style.cssText = "display:flex;flex-wrap:wrap;width:" + (width - unit) + "px";
          document.body.append(rail);
          const controls = cells.map(size => {
            const button = document.createElement("div");
            button.style.cssText = "flex:none;max-width:100%;height:24px;width:" + size + "px";
            rail.append(button);
            return button;
          });
          const lines = new Map<number, number[]>();
          for (const button of controls) {
            const rect = button.getBoundingClientRect();
            lines.set(rect.top, [...(lines.get(rect.top) ?? []), rect.width]);
          }
          rail.remove();
          return Array.from(lines.values());
        }, example);
        expect(pages).toEqual(example.pages);
      }
      const errors: string[] = [];
      const applyTheme = async () => {
        const classes = await page.evaluate(() => Array.from(document.querySelectorAll("[class]")).flatMap(el => Array.from(el.classList)));
        await page.addStyleTag({ content: theme.build([...new Set(classes)]) });
      };
      page.on("pageerror", error => errors.push(error.message));
      await page.setContent('<!doctype html><body class="semio-scope"><main style="display:flex;flex-direction:column"></main></body>');
      await page.evaluate(value => { document.body.dataset.kind = value; }, kind);
      const spec = fixture.panels.find(panel => panel.kind === kind);
      if (spec) {
        await page.setViewportSize({ width: spec.width, height: spec.height });
        await page.addStyleTag({ content: "body{margin:0}main{width:100vw;height:100vh;position:relative}" });
      }
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      if (kind === "controls") {
        await page.addStyleTag({ content: "body{margin:0}main{width:100vw;height:100vh;position:relative}" });
        const anchor = page.locator("[data-slot=window-controls-anchor]");
        await anchor.waitFor({ state:"attached", timeout: 3500 });
        for (const example of fixture.controls.statusLayout) {
          const boxes = await page.evaluate(({ width, height, unit, row }) => {
            const grid = document.createElement("section");
            grid.style.cssText = "position:fixed;left:13px;top:27px;display:grid;width:" + width + "px;height:" + height + "px";
            grid.style.gridTemplate = row
              ? '"marker clock" ' + unit + 'px "pane pane" 1fr / 1fr 1fr'
              : '"pane marker" 1fr "pane clock" 1fr / 1fr ' + unit + 'px';
            document.body.append(grid);
            const items = ["pane", "clock", "marker"].map(area => {
              const item = document.createElement("div");
              item.style.gridArea = area;
              grid.append(item);
              return item;
            });
            const result = items.map(item => {
              const { x, y, width, height } = item.getBoundingClientRect();
              return [x-13, y-27, width, height];
            });
            grid.remove();
            return result;
          }, example);
          expect(boxes).toEqual(example.boxes);
        }
        const retry = anchor.getByRole("button", { name:fixture.controls.retry });
        expect(await anchor.getByRole("status").textContent()).toContain(fixture.controls.failure);
        expect(await anchor.getByRole("note", { name:fixture.controls.history }).count()).toBe(1);
        await applyTheme();
        for (const [width, height] of fixture.controls.sizes) {
          await page.setViewportSize({ width: width!, height: height! });
          await anchor.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
          await applyTheme();
          const areas = await anchor.evaluate(async controls => {
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve))));
            const window = controls.closest("[data-slot=window]")!;
            const frame = window.getBoundingClientRect();
            const top = controls.getBoundingClientRect();
            const pane = window.querySelector("[data-slot=window-body]")!;
            const body = pane.getBoundingClientRect();
            const chips = Array.from(pane.querySelectorAll("[data-slot=window-pane-chrome-toggle]")).map(chip => chip.getBoundingClientRect()).filter(chip => chip.top < body.top + 2);
            const boxes = [top, ...chips];
            return {
              bounds: [controls.className, getComputedStyle(controls).right, ...boxes.map(box => [box.x,box.y,box.width,box.height].map(Math.round))],
              count: chips.length,
              inside: boxes.every(box => box.width > 0 && box.left >= frame.left - 1 && box.right <= frame.right + 1),
              separate: boxes.every((box, i) => boxes.slice(i+1).every(other => Math.min(box.right, other.right) - Math.max(box.left, other.left) <= 1 || Math.min(box.bottom, other.bottom) - Math.max(box.top, other.top) <= 1)),
              seam: Math.round(body.top > top.top ? body.top - top.bottom : 0),
              body: body.height > frame.height / 2,
            };
          });
          expect.soft(areas, width+" "+JSON.stringify(areas.bounds)).toMatchObject({count:3, inside:true, separate:true, seam:0, body:true});
          const buttons = anchor.locator("button");
          await retry.focus();
          if (width === 164) {
            await page.keyboard.press("Enter");
            expect(await page.evaluate(() => Reflect.get(window, "count"))).toBe(1);
          }
          for (let index = 0; index < await buttons.count(); index++) {
            if (index) await page.keyboard.press("Tab");
            const state = await buttons.nth(index).evaluate(control => {
              const box = control.getBoundingClientRect();
              const row = control.closest("[data-slot=window-controls-anchor]")!.getBoundingClientRect();
              return [control === document.activeElement, box.left >= row.left - 1, box.right <= row.right + 1];
            });
            expect.soft(state, width+" button "+index).toEqual([true, true, true]);
          }
        }
        expect(errors).toEqual([]);
        await page.close();
        continue;
      }
      if (kind === "interaction") {
        await page.addStyleTag({ content: "body{margin:0}main{width:100vw;height:100vh;position:relative}" });
        const field = page.locator("[data-slot=window-interaction-line] input");
        await field.waitFor({ state:"attached", timeout: 3500 });
        await applyTheme();
        for (const [width, height] of fixture.interaction.sizes) {
          await page.setViewportSize({ width: width!, height: height! });
          const bounds = await field.evaluate(async input => {
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
            const line = input.closest("[data-slot=search]")!.getBoundingClientRect();
            const prompt = document.querySelector("[data-slot=window-tool-step]")!;
            const step = prompt.getBoundingClientRect();
            const frame = prompt.closest("[data-shared-border-frame]");
            const shared = !!frame && frame.contains(input) && getComputedStyle(prompt).borderTopWidth === "0px";
            const strokes = [...document.querySelectorAll("[data-shared-border-overlay] path")].map(path => path.getBoundingClientRect());
            const dividers = [0.1, 0.5, 0.9].map(t => strokes.filter(edge => edge.left <= line.left + t*line.width && edge.right >= line.left + t*line.width && Math.abs(edge.bottom - line.bottom) <= 1).length);
            return { shared, dividers, seam: Math.round(step.top - line.bottom), inside: line.top >= 0 && step.bottom <= innerHeight && line.left >= 0 && line.right <= innerWidth };
          });
          expect.soft(bounds, String(width)).toEqual({ shared: true, dividers: [1, 1, 1], seam: fixture.interaction.seam, inside: true });
        }
        expect(await field.evaluate(input => document.getElementById(input.getAttribute("aria-describedby") ?? "")?.textContent)).toBe(fixture.interaction.step);
        await page.setViewportSize({ width: 1280, height: 900 });
        for (const slot of fixture.interaction.panes) {
          const pane = page.locator('[data-slot="'+slot+'"]');
          if (await pane.getAttribute("data-folded") === null) await pane.locator("[data-slot=window-pane-chrome-toggle]").click({ timeout: 3000 });
        }
        for (const [width, height] of fixture.interaction.embedded) {
          await page.locator("main").evaluate((root, [w, h]) => {
            Object.assign(root.style, { margin: "48px", width: w+"px", height: h+"px" });
          }, [width, height]);
          await expect.poll(() => field.evaluate(input => {
            const body = input.closest('[data-slot="window-body"]')!;
            const limits = body.getBoundingClientRect();
            const top = body.querySelector('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]')!.getBoundingClientRect();
            const bottom = body.querySelector('[data-slot="utility-bar-overlay"] [data-slot="window-pane-chrome-toggle"]')!.getBoundingClientRect();
            const prompt = body.querySelector('[data-slot="window-tool-step"]')!;
            const scroll = prompt.parentElement!;
            scroll.scrollTop = 0;
            const field = input.getBoundingClientRect();
            const box = scroll.getBoundingClientRect();
            scroll.scrollTop = scroll.scrollHeight;
            return {
              clear: field.top >= Math.max(limits.top, top.bottom) - 1 && box.bottom <= Math.min(bottom.top, limits.bottom) + 1,
              visible: box.height > 0 && field.height > 0 && field.left >= limits.left && field.right <= limits.right,
              reachable: prompt.getBoundingClientRect().bottom <= box.bottom + 1 && scroll.scrollWidth <= scroll.clientWidth + 1,
              fixed: input.getBoundingClientRect().top === field.top,
              overflow: scroll.scrollHeight > scroll.clientHeight + 1,
            };
          }), { message: width+" × "+height }).toMatchObject({
            clear: true, visible: true, reachable: true, fixed: true,
            ...(width === 164 ? { overflow: height === 120 } : {}),
          });
        }
        for (const slot of fixture.interaction.panes) {
          const pane = page.locator('[data-slot="'+slot+'"]');
          const toggle = pane.locator('[data-slot=window-pane-chrome-toggle]');
          if (await pane.getAttribute("data-folded")) await toggle.click({ timeout: 3000 });
          await applyTheme();
          for (const [width, height] of fixture.interaction.paneSizes) {
            await page.locator("main").evaluate((root, [w, h]) => {
              Object.assign(root.style, { width: w+"px", height: h+"px" });
            }, [width, height]);
            let before = 0;
            await expect.poll(() => pane.evaluate(root => {
              const body = root.closest('[data-slot="window-body"]')!;
              const frame = body.getBoundingClientRect();
              const line = body.querySelector('[data-slot="window-interaction-line"]')!;
              const field = line.querySelector("input")!.getBoundingClientRect();
              const band = line.parentElement!.getBoundingClientRect();
              const bounds = root.getBoundingClientRect();
              const top = root.getAttribute("data-anchor")!.startsWith("top");
              return {
                field: field.top,
                separation: Math.round(top ? band.top - bounds.bottom : bounds.top - band.bottom),
                inside: band.top >= frame.top - 1 && band.bottom <= frame.bottom + 1,
                fits: top || Math.abs(bounds.height - frame.height / 2) <= 1,
              };
            }).then(({ field, ...state }) => {
              before = field;
              return state;
            }), { message: slot+" "+width+" before keyboard focus" }).toEqual({ separation: 0, inside: true, fits: true });
            const buttons = pane.getByRole("button", { name: /^Action [0-9]+$/ });
            await buttons.nth(fixture.rows - 2).focus({ timeout: 3000 });
            await page.keyboard.press("Tab");
            const space = await pane.evaluate(async root => {
              await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
              const tools = document.querySelector("[data-slot=window-interaction-line]")!.parentElement!.getBoundingClientRect();
              const bounds = root.getBoundingClientRect();
              const body = root.closest("[data-slot=window-body]")!.getBoundingClientRect();
              const focus = document.activeElement!;
              const row = focus.getBoundingClientRect();
              const rail = root.querySelector('[data-slot=window-engagement-body],[data-slot=utility-bar-body]')!;
              const clip = rail.getBoundingClientRect();
              const chip = root.querySelector('[data-slot=window-pane-chrome-toggle]')!.getBoundingClientRect();
              return {
                separation: Math.round(root.getAttribute("data-anchor")!.startsWith("top") ? tools.top - bounds.bottom : bounds.top - tools.bottom),
                inside: tools.top >= body.top - 1 && tools.bottom <= body.bottom + 1,
                open: !root.hasAttribute("data-folded") && bounds.height > 24,
                focused: focus.textContent,
                clipped: Math.max(0, row.bottom - clip.bottom, clip.top - row.top),
                fixed: document.querySelector("[data-slot=window-interaction-line] input")!.getBoundingClientRect().top,
                geometry: { body: [body.top, body.bottom], band: [tools.top, tools.bottom], bounds: [bounds.top, bounds.bottom], clip: [clip.top, clip.bottom], chip: [chip.top, chip.bottom], rail: [rail.clientHeight, rail.scrollHeight], scroll: root.closest("[data-slot=window-body]")!.scrollTop },
              };
            });
            expect.soft(space, slot+" "+width+" "+JSON.stringify(space.geometry)).toMatchObject({ inside:true, open:true, separation:0, focused:"Action "+(fixture.rows-1), clipped:expect.closeTo(0, 0), fixed:before });
          }
          await toggle.click({ timeout: 3000 });
        }
        await field.fill("2.75", { timeout: 3500 });
        await field.press("Enter");
        expect(await page.evaluate(() => Reflect.get(window, "count"))).toBe(1);
        expect(errors).toEqual([]);
        await page.close();
        continue;
      }
      if (kind === "editors") {
        await page.addStyleTag({ content: "section{width:640px;height:340px;position:relative}" });
        const peer = page.locator("section[data-shell-id=peer]");
        const owner = page.locator("section[data-shell-id=owner]");
        await owner.locator("[data-viewport]").waitFor({ timeout: 3500 });
        await applyTheme();
        for (const [shell, text] of [[peer, ownership.peer], [owner, ownership.owner]] as const) {
          const viewport = shell.locator("[data-viewport]");
          const field = shell.locator("[data-slot=search] input");
          await viewport.press(text[0]!, { timeout: 3500 });
          await field.waitFor({ state: "attached", timeout: 3500 });
          await expect.poll(() => field.evaluate(el => document.activeElement === el)).toBe(true);
          await page.keyboard.type(text.slice(1));
          await expect.poll(() => shell.getAttribute("data-draft")).toBe(text);
        }
        expect(await peer.getAttribute("data-draft")).toBe(ownership.peer);
        expect(await peer.locator("[data-slot=search] input").inputValue()).toBe(ownership.peer);
        expect(errors).toEqual([]);
        await page.close();
        continue;
      }
      if (kind === "suggestions") {
        await page.setViewportSize({ width: 360, height: 480 });
        const field = page.getByRole("combobox");
        await field.waitFor({ timeout: 3500 });
        await applyTheme();
        await field.press("Alt+ArrowDown");
        const list = page.getByRole("listbox");
        await list.waitFor({ timeout: 3500 });
        await applyTheme();
        await field.press("ArrowUp");
        await expect.poll(() => list.evaluate(el => {
          const field = document.querySelector('[role="combobox"]')!;
          const selected = el.querySelector('[aria-selected="true"]')!;
          const bounds = el.getBoundingClientRect();
          const row = selected.getBoundingClientRect();
          return {
            active: field.getAttribute("aria-activedescendant") === selected.id,
            visible: row.top >= bounds.top - 1 && row.bottom <= Math.min(bounds.bottom, innerHeight) + 1,
            text: selected.textContent,
            gap: Math.round(el.closest('[data-slot="search-autocomplete"]')!.getBoundingClientRect().top - field.closest('[data-slot="search-row"]')!.getBoundingClientRect().bottom),
          };
        })).toEqual({ active: true, visible: true, text: "Action"+(fixture.rows-1), gap: 0 });
        await field.press("Enter");
        expect(await page.evaluate(() => Reflect.get(window, "count"))).toBe(fixture.rows);
        expect(errors).toEqual([]);
        await page.close();
        continue;
      }
      if (kind === "scroll" && spec) {
        const layout = page.locator("[data-slot=layout]");
        await layout.waitFor({ state:"attached", timeout:3500 });
        await applyTheme();
        expect.soft(await layout.evaluate(el => el.clientHeight)).toBe(spec.height);
        await page.locator("main").evaluate(el => { el.style.height = "auto"; });
        expect.soft(await layout.evaluate(el => el.clientHeight), "scrolling intrinsic height").toBeGreaterThanOrEqual(384);
        await page.close();
        continue;
      }
      if (kind === "fault") {
        const alert = page.getByRole("alert");
        await alert.waitFor({ timeout: 3500 }).catch(error => { throw new Error(errors.join(", ") || String(error)); });
        await applyTheme();
        await page.locator("main").evaluate((el, size) => Object.assign(el.style, { width: size[0]+"px", height: size[1]+"px" }), fixture.hosts[0]!);
        expect.soft(await alert.innerText()).toContain("Try another layer.");
        expect.soft(await alert.innerText()).not.toContain("paint.unknown");
        await alert.locator("summary").press("Enter");
        const state = await alert.evaluate(el => {
          el.scrollTop = el.scrollHeight;
          return { horizontal: el.scrollWidth-el.clientWidth, vertical: el.scrollHeight-el.clientHeight-el.scrollTop, open: el.querySelector("details")!.open };
        });
        expect(state).toEqual({ horizontal: 0, vertical: 0, open: true });
        await page.close();
        continue;
      }
      const search = page.getByRole("searchbox");
      await search.waitFor({ timeout: 3500 }).catch(async error => { throw new Error(kind+" "+(await page.locator("body").innerText()).slice(0,120)+" "+(errors.join(", ") || String(error))); });
      await applyTheme();
      if (spec) {
        await search.press("ArrowDown");
        for (const key of ["End", "Home"]) {
          await page.keyboard.press(key);
          const box = await search.evaluate(async el => {
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
            const area = el.closest("[data-slot=panel-content]")!.getBoundingClientRect();
            const scroll = el.closest("[data-slot=scroll-area]")!;
            const tree = scroll.querySelector("[role=tree]")!.getBoundingClientRect();
            const field = el.getBoundingClientRect();
            const row = document.activeElement!.getBoundingClientRect();
            const cap = el.closest("[data-slot=window-chrome-stack]")?.querySelector("[data-slot=window-chrome-cap]")?.getBoundingClientRect();
            const top = cap && cap.top < area.top+1 ? cap.bottom : area.top;
            const bottom = cap && cap.bottom > area.bottom-1 ? cap.top : area.bottom;
            return { overflow: scroll.scrollHeight-scroll.clientHeight, gap: tree.top-field.bottom, search: Math.round(field.top-Math.max(0,top)), first: Math.round(row.top-field.bottom), last: Math.round(Math.min(innerHeight,bottom)-row.bottom), height:area.height, label: document.activeElement?.textContent?.slice(0,40) };
          });
          const reason = kind+" "+key+" "+JSON.stringify(box);
          expect.soft(box.overflow, reason).toBeLessThanOrEqual(1);
          expect.soft(Math.abs(box.gap), reason).toBeLessThanOrEqual(1);
          expect.soft(box.height, reason).toBeLessThanOrEqual(spec.height);
          expect.soft(box.search, reason).toBeGreaterThanOrEqual(-1);
          expect.soft(box.first, reason).toBeGreaterThanOrEqual(-1);
          expect.soft(box.last, reason).toBeGreaterThanOrEqual(-1);
          expect.soft(box.label, reason).toContain("Action");
        }
        await page.locator("main").evaluate(el => { el.style.height = "auto"; });
        expect.soft(await page.locator("[data-slot=layout]").evaluate(el => el.clientHeight), kind+" intrinsic height").toBeGreaterThanOrEqual(384);
        expect(errors).toEqual([]);
        await page.close();
        continue;
      }
      for (const [width, height] of fixture.hosts) {
        await page.locator("main").evaluate((el, size) => Object.assign(el.style, { width: size[0]+"px", height: size[1]+"px" }), [width, height]);
        await search.focus();
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("End");
        const state = await page.locator("main").evaluate(async el => {
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          const panel = el.getBoundingClientRect();
          const field = el.querySelector("[data-slot=tree-search]")!.getBoundingClientRect();
          const tree = el.querySelector("[role=tree]")!;
          const focus = document.activeElement!;
          const rect = focus.getBoundingClientRect();
          const strokes = [...el.querySelectorAll("[data-shared-border-overlay] path")].map(path => path.getBoundingClientRect());
          const edge = [0.1, 0.5, 0.9].every(t => strokes.some(line => line.left <= field.left+t*field.width && line.right >= field.left+t*field.width && Math.abs(line.bottom-field.bottom) <= 1));
          return { edge, top: field.top-panel.top, seam: tree.getBoundingClientRect().top-field.bottom, overflow: tree.scrollWidth-tree.clientWidth, bottom: panel.bottom-rect.bottom, focused: focus.textContent?.slice(0, 60) };
        });
        expect(state, JSON.stringify(state)).toMatchObject({ edge: true, top: 0, seam: 0, overflow: 0 });
        expect(state.bottom).toBeGreaterThanOrEqual(-1);
        expect(state.focused).toContain("Action "+(fixture.rows-1));
      }
      await search.fill("Action "+(fixture.rows-1));
      await page.getByText("Action 0", { exact: true }).waitFor({ state: "hidden", timeout: 2000 });
      await search.press("ArrowDown");
      await page.keyboard.press("End");
      await page.keyboard.press("Enter");
      expect(await page.evaluate(() => Reflect.get(window, "count"))).toBe(1);
      await search.press("Escape");
      expect(await search.inputValue()).toBe("");
      expect(errors).toEqual([]);
      await page.close();
    }
  } finally {
    await browser.close();
  }
}, 60000);
