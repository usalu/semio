// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../🧪️tests/🌐️chromium-launch/styles.ts";
import fixture from "./viewport.json";

it("keeps the active command and its shortcut reachable as the dialog resizes", async () => {
  const base = resolve(import.meta.dirname, "../../../../🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, write: false, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { createShellScope, ShellScopeProvider } from "../../../🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
      import sample from "./viewport.json";
      const locale = document.documentElement.lang;
      const scope = createShellScope({storage:createMemoryStoragePort(), initialLocale:locale});
      const embedded = document.body.classList.contains("touch");
      const host = document.querySelector("main");
      scope.rootRef.current = embedded ? host : document.body;
      import { CommandDialog, CommandInput, CommandGroup, CommandList, CommandItem, CommandShortcut } from "../../🟦️.tsx";
      const [group, verb, label] = sample.labels[locale];
      const root = createRoot(host);
      function render(reverse) {
        root.render(<ShellScopeProvider scope={scope}>
          <CommandDialog open isolationRoot={embedded ? host : undefined} title={group} description={verb}>
            <CommandInput aria-label={verb} />
            <CommandList style={{ overflowAnchor: "none" }}>
              {(reverse ? [1, 0] : [0, 1]).map(n => <CommandGroup key={n} heading={group + " " + n}>
                {Array.from({ length: sample.groupSize }, (_, i) =>
                  <CommandItem key={i} value={n + "-" + i} onSelect={value => document.body.dataset.picked = value}>
                    <span>{i === sample.groupSize - 1 ? label : verb} {i}</span>
                    <CommandShortcut>Ctrl+R</CommandShortcut>
                  </CommandItem>)}
              </CommandGroup>)}
            </CommandList>
          </CommandDialog>
        </ShellScopeProvider>);
      }
      render(false);
      document.addEventListener("reorder", () => render(true));
    ` },
  });
  const browser = await launchChromium();
  try {
    for (const locale of Object.keys(fixture.labels)) for (const touch of [false, true]) {
      const page = await browser.newPage({ hasTouch: touch });
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.setContent(`<!doctype html><html lang="${locale}"><body class="semio-scope ${touch ? "touch" : ""}"><main style="position:fixed;inset:8px"></main></body></html>`);
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      const input = page.getByRole("combobox");
      await input.waitFor({ state: "attached", timeout: 5000 });
      const settle = await observeFixtureStyles(page, theme);
      await settle();
      await input.focus();
      await page.keyboard.press("End");
      for (const [width, height] of fixture.sizes) {
        await page.setViewportSize({ width: width!, height: height! });
        await settle();
        await page.evaluate(async () => {
          await Promise.all(document.getAnimations().filter(animation => animation.effect?.getTiming().iterations !== Infinity).map(animation => animation.finished.catch(() => {})));
        });
        const result = await page.evaluate(touchMinimum => {
          const list = document.querySelector('[data-slot="command-list"]')!;
          const input = document.querySelector('[role="combobox"]')!;
          const item = document.getElementById(input.getAttribute("aria-activedescendant")!)!;
          const area = list.getBoundingClientRect();
          const row = item.getBoundingClientRect();
          const field = input.parentElement!.getBoundingClientRect();
          const close = document.querySelector('[data-slot="dialog-close"]')!.getBoundingClientRect();
          const shortcut = item.querySelector('[data-slot="command-shortcut"]')!.getBoundingClientRect();
          const hit = (y: number) => item.contains(document.elementFromPoint(row.left + 5, y));
          const viewport = document.querySelector("main")!.getBoundingClientRect();
          const controlSizes = [input, ...list.querySelectorAll('[role="option"]')].map(control => control.getBoundingClientRect().height);
          return {
            touch: !touchMinimum || (Math.min(close.width, close.height, ...controlSizes) >= touchMinimum
              && area.left >= viewport.left && area.right <= viewport.right && field.top >= viewport.top && area.bottom <= viewport.bottom),
            id: item.getAttribute("data-value"), focused: input === document.activeElement,
            inside: [hit(row.top + 2), hit(row.bottom - 2)], inset: [row.left - area.left, area.left + list.clientWidth - row.right],
            clear: input.getBoundingClientRect().right <= close.left && area.top >= close.bottom,
            seam: area.top - field.bottom, shortcut: shortcut.right <= row.right,
            overflow: item.scrollWidth - item.clientWidth,
          };
        }, touch ? fixture.touchMinimum : 0);
        expect.soft(result, locale + " " + width + " touch=" + touch).toEqual({ touch: true, id: "1-" + (fixture.groupSize - 1), focused: true,
          inside: [true, true], inset: [fixture.seam, fixture.seam], seam: fixture.seam, clear: true, shortcut: true, overflow: 0 });
      }
      await page.keyboard.press("Enter");
      expect(await page.locator("body").getAttribute("data-picked")).toBe("1-" + (fixture.groupSize - 1));
      await page.evaluate(() => document.dispatchEvent(new Event("reorder")));
      await settle();
      const selected = page.getByRole("option", { selected: true });
      expect(await selected.getAttribute("data-value")).toBe("1-" + (fixture.groupSize - 1));
      expect.soft(await selected.evaluate(item => {
        const box = item.getBoundingClientRect();
        return item.contains(document.elementFromPoint(box.left + 5, box.top + box.height / 2));
      }), "selected command after reordering").toBe(true);
      await page.keyboard.press("Home");
      await settle();
      const first = page.getByRole("option").first();
      expect(await first.getAttribute("aria-selected")).toBe("true");
      if (touch) {
        await first.tap({ timeout: 1500 });
        expect(await page.locator("body").getAttribute("data-picked")).toBe("1-0");
      }
      expect(errors).toEqual([]);
      await page.close();
    }
  } finally {
    await browser.close();
  }
}, 30000);
