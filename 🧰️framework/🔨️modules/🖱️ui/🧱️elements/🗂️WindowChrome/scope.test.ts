// @vitest-environment node
import { resolve } from "node:path";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import scope from "./🧪️tests/scope.json";

it("keeps a moved panel painted and retires a parent independently of a nested editor", async () => {
  const bundle = await build({
    entryPoints: [resolve(import.meta.dirname, "shared-border.ts")],
    bundle: true, format: "esm", write: false, define: { "process.env.NODE_ENV": '"production"' },
  });
  const browser = await launchChromium();
  try {
    const page = await browser.newPage();
    await page.setContent("<!doctype html><body></body>");
    await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
    const overlays = await page.evaluate(async count => {
      const batch = document.createElement("div");
      const shells = Array.from({ length: count }, (_, index) => {
        const shell = document.createElement("div");
        shell.className = "semio-scope";
        shell.innerHTML = '<div data-shared-border-frame style="width:48px;height:48px"></div>';
        if (index === 2) {
          shell.firstElementChild!.setAttribute("data-shared-border-anchor", "");
          shell.firstElementChild!.setAttribute("data-shared-border-attached", "bottom");
        }
        batch.append(shell);
        return shell;
      });
      document.body.append(batch);
      const sample = async () => {
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        return shells.map(shell => shell.querySelectorAll("[data-shared-border-overlay]").length);
      };
      const mounted = await sample();
      const target = shells[0]!, child = shells[1]!, source = shells[2]!;
      const roots = () => shells.map(shell => shell.hasAttribute("data-shared-border-root"));
      const moving = document.createElement("div");
      moving.setAttribute("data-shared-border-frame", "");
      moving.style.cssText = "width:48px;height:48px";
      const state = () => [
        moving.hasAttribute("data-shared-border-anchor"),
        moving.hasAttribute("data-shared-border-attached"),
        moving.querySelectorAll("[data-shared-border-overlay]").length,
      ];
      source.append(moving);
      await sample();
      target.firstElementChild!.setAttribute("data-shared-border-edges", "top");
      target.append(moving);
      const moved = await sample(), transfer = state();
      moving.style.width = "96px";
      await sample();
      const svg = moving.querySelector<SVGSVGElement>("[data-shared-border-overlay]")!;
      const resized = [svg.width.baseVal.value, svg.height.baseVal.value];
      const authoredPanel = source.firstElementChild!;
      target.replaceChildren(child);
      await sample();
      const nested = roots(), restored = state();
      for (const box of batch.querySelectorAll("[data-shared-border-frame]")) box.removeAttribute("data-shared-border-frame");
      await sample();
      const authored = [
        authoredPanel.hasAttribute("data-shared-border-anchor"),
        authoredPanel.getAttribute("data-shared-border-attached"),
        authoredPanel.querySelectorAll("[data-shared-border-overlay]").length,
      ];
      return { mounted, moved, transfer, resized, nested, restored, authored, cleared: roots() };
    }, scope.mounted.length);
    expect(overlays).toEqual(scope);
  } finally {
    await browser.close();
  }
});
