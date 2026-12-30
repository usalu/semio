// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import compact from "./🧫️fixtures/♿️modal/compact.json";
import modal from "./🧫️fixtures/♿️modal/🔣️.json";

const ui = resolve(import.meta.dirname, "../../..");

it("keeps the form, footer and wrapped keyboard focus visible in a resized editor", async () => {
  const base = resolve(ui, "🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, jsx: "automatic", format: "esm", write: false, define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: ui, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { UIDialog } from "./🧱️elements/📨️UIDialog/🟦️.tsx";
      import { ShellScopeProvider, createShellScope } from "./🧱️elements/🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "./🔨️modules/🗄️storage-port/🟦️.ts";
      const root = createRoot(document.querySelector("main"));
      window.mount = ({ row, fields, choices }) => {
        const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: row.locale });
        scope.rootRef.current = document.querySelector("section");
        scope.portalLayerRef.current = document.querySelector("aside");
        const label = value => ({ native: { [row.locale]: value } });
        const dialog = {
          id: "create", title: label(row.title), body: label(fields ? row.description : (row.description+" ").repeat(${compact.descriptionRepeats})),
          args: Array.from({length:fields}, (_, i) => ({ id:"name"+i, label:label(row.field+" "+i), schema:{kind:"string", options:[]} })),
          choices: Array.from({length:choices}, (_, i) => ({ id:"kind"+i, label:label(row.kind+" "+i), description:label(row.description), action:"choose" })),
          submitAction:"create", submitLabel:label(row.submit), cancelAction:"cancel", cancelLabel:label(row.cancel),
        };
        root.render(<ShellScopeProvider scope={scope}><UIDialog key={row.locale+choices+":"+fields} dialog={dialog}
          notice={<><input type="hidden" /><div hidden><button type="button">Hidden</button></div><button type="button" className="sr-only" tabIndex={-1}>Skip</button></>}
          renderField={(def,value,change,field)=><input id={def.id} className="min-w-0 w-full" aria-labelledby={field.labelledBy} />}
          onSubmit={()=>{}} onChoose={()=>{}} onCancel={()=>{}} /></ShellScopeProvider>);
      };
    ` },
  });
  const browser = await launchChromium();
  try {
    const page = await browser.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.setContent('<!doctype html><body class="semio-scope"><section style="position:relative;width:640px;height:420px"><main></main><aside></aside></section></body>');
    await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
    for (const row of modal.cases) for (const [fields, choices] of [[compact.fields, 0], [compact.fields, compact.choices], [0, 0], [1, 0]] as const) {
      await page.evaluate(input => Reflect.get(window, "mount")(input), { row, fields, choices });
      const heading = page.getByRole("heading", { name: row.title });
      await heading.waitFor({ state: "attached", timeout: 2500 });
      await page.waitForFunction(({ choices, fields }) =>
        document.querySelectorAll("[data-dialog-choice-group]").length === choices &&
        document.querySelectorAll("[data-slot=ui-dialog-arguments] input").length === fields, { choices, fields }, { timeout: 2000 });
      const classes = await page.evaluate(() => Array.from(document.querySelectorAll("[class]")).flatMap(el => Array.from(el.classList)));
      await page.addStyleTag({ content: theme.build([...new Set(classes)]) });
      for (const size of compact.hosts) {
        const context = [row.locale, fields, choices, size.width, size.height].join(" ");
        await page.locator("section").evaluate((el, box) => {
          Object.assign(el.style, { width: box.width+"px", height: box.height+"px" });
        }, size);
        await page.getByRole("dialog").evaluate(async el => {
          await Promise.all(el.getAnimations().map(animation => animation.finished));
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        });
        const checkGeometry = async () => {
          const geometry = await page.getByRole("dialog").evaluate(dialog => {
            const footer = dialog.querySelector<HTMLElement>("[data-slot=ui-dialog-footer]")!;
            const form = dialog.querySelector<HTMLElement>("[data-slot=ui-dialog-body]")!;
            const host = dialog.closest("section")!.getBoundingClientRect();
            const rect = dialog.getBoundingClientRect();
            const seam = footer.getBoundingClientRect().top;
            const painted = Array.from(dialog.querySelectorAll<SVGPathElement>("[data-shared-border-overlay] path"))
              .map(path => path.getBoundingClientRect())
              .filter(box => box.height === 0 && Math.abs(box.top - seam) <= 1.1);
            const coverage = Array.from({ length: 9 }, (_, i) => {
              const x = rect.left + rect.width * (i+1)/10;
              return painted.some(box => box.left <= x && box.right >= x);
            });
            return {
              overlays: dialog.querySelectorAll(":scope > [data-shared-border-overlay]").length,
              covered: coverage.every(Boolean),
              overflow: Math.max(host.left-rect.left, rect.right-host.right, host.top-rect.top, rect.bottom-host.bottom, dialog.scrollWidth-dialog.clientWidth, dialog.scrollHeight-dialog.clientHeight),
              seam: Math.abs(footer.getBoundingClientRect().top-form.getBoundingClientRect().bottom),
              body: form.clientHeight, actions: footer.clientHeight,
              footerOverflow: footer.scrollWidth-footer.clientWidth,
            };
          });
          expect.soft(geometry.overlays, context+" frame count").toBe(1);
          expect.soft(geometry.covered, context+" footer border").toBe(true);
          expect(geometry.overflow, context+JSON.stringify(geometry)).toBeLessThanOrEqual(compact.maxEdgeError);
          expect(geometry.seam, context).toBeLessThanOrEqual(compact.maxEdgeError);
          expect(geometry.footerOverflow, context).toBeLessThanOrEqual(compact.maxEdgeError);
          expect(Math.min(geometry.body, geometry.actions), context+JSON.stringify(geometry)).toBeGreaterThanOrEqual(compact.minimumVisibleHeight);
        };
        await checkGeometry();
        if (fields === 0) {
          const body = page.locator("[data-slot=ui-dialog-body]");
          expect(await body.evaluate(el => el.tabIndex === 0 && el === document.activeElement), context+" scroll region").toBe(true);
          if (await body.evaluate(el => el.scrollHeight > el.clientHeight)) {
            for (const key of ["End", "Home"]) {
              await body.evaluate(el => {
                el.removeAttribute("data-settled");
                el.addEventListener("scrollend", () => el.setAttribute("data-settled", ""), { once: true });
              });
              await page.keyboard.press(key);
              await page.locator("[data-slot=ui-dialog-body][data-settled]").waitFor({ state: "attached", timeout: 2000 });
              const distance = await body.evaluate((el, key) => key === "Home" ? el.scrollTop : el.scrollHeight - el.clientHeight - el.scrollTop, key);
              expect(distance, context+key).toBeLessThanOrEqual(compact.maxEdgeError);
              await checkGeometry();
            }
          }
          continue;
        }
        const first = page.locator("#name0");
        const focused = await page.evaluate(() => {
          const el = document.activeElement;
          if (!el) return false;
          const box = el.getBoundingClientRect();
          return el.contains(document.elementFromPoint(box.x+box.width/2, box.y+box.height/2));
        });
        expect.soft(focused, context+" after resize").toBe(true);
        const submit = page.getByRole("button", { name: row.submit, exact: true });
        await first.focus();
        for (const [key, target] of [["Shift+Tab", submit], ["Tab", first]] as const) {
          await page.keyboard.press(key);
          await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
          await checkGeometry();
          expect(await target.evaluate(el => document.activeElement === el), context+key).toBe(true);
          expect(await target.evaluate(el => {
            const rect = el.getBoundingClientRect();
            const top = document.elementFromPoint(rect.left+rect.width/2, rect.top+rect.height/2);
            return el.contains(top);
          }), context+key).toBe(true);
        }
        await page.locator("#name"+(fields-1)).focus();
        if (fields === 1 && size === compact.hosts[0]) {
          expect(await page.locator("[data-slot=ui-dialog-body]").evaluate(el => el.scrollHeight - el.clientHeight), context).toBeLessThanOrEqual(compact.maxEdgeError);
        }
      }
    }
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
  }
}, 30000);
