// @vitest-environment node
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import fixture from "./focus.json";

it("keeps a focused row clear of the sticky bands without scrolling the surrounding host", async () => {
  const bundle = await build({
    bundle: true, write: false, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { Scrollable } from "../🟦️.tsx";
      import { Layout } from "../../📐️Layout/🟦️.tsx";
      import sample from "./focus.json";
      const items = <div>{Array.from({ length: sample.rows }, (_, index) =>
        <button data-row key={index} style={{display:"block",height:sample.item}}>{index}</button>)}</div>;
      const band = <button style={{display:"block",height:sample.band,background:"white"}}>Band</button>;
      createRoot(document.querySelector("main")).render(<>
        <section><Scrollable style={{height:"100%",overflowY:"auto",scrollPaddingBlock:sample.band}}>{items}</Scrollable></section>
        <section><Layout scrollCanvas navbar={band} footer={band} canvas={items}/></section>
      </>);
    ` },
  });
  const browser = await launchChromium();
  try {
    const page = await browser.newPage();
    await page.setContent(`<!doctype html><style>
      main {height:400px;display:flex;overflow:auto}
      section {height:${fixture.initial}px;flex:1;margin-top:50px;margin-bottom:400px}
      [data-slot="layout"] {height:100%;display:flex;flex-direction:column}
      [data-slot="layout-scrollport"] {min-height:0;flex:1;overflow:auto}
      [data-slot="layout-scroll-start"] {position:sticky;top:0}
      [data-slot="layout-scroll-end"] {position:sticky;bottom:0}
    </style><main></main>`);
    await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
    await page.locator("button").first().waitFor();
    for (const slot of ["scroll-area", "layout-scrollport"]) {
      const area = page.locator(`[data-slot="${slot}"]`);
      const result = await area.evaluate(async (node, sample) => {
        const root = node.closest("main")!;
        root.scrollTop = sample.outerOffset;
        const row = node.querySelectorAll<HTMLButtonElement>("[data-row]")[sample.row]!;
        row.focus({ preventScroll: true });
        node.closest("section")!.style.height = sample.compact + "px";
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const box = row.getBoundingClientRect();
        const bounds = node.getBoundingClientRect();
        return { focused: document.activeElement === row, outer: root.scrollTop, top: box.top - bounds.top, bottom: bounds.bottom - box.bottom };
      }, fixture);
      expect(result.focused, slot).toBe(true);
      expect(result.outer, slot).toBe(fixture.outerOffset);
      expect(result.top, slot).toBeGreaterThanOrEqual(fixture.band);
      expect(result.bottom, slot).toBeGreaterThanOrEqual(fixture.band);
      if (slot === "layout-scrollport") {
        const covered = await area.evaluate(async (node, sample) => {
          const footer = node.querySelector<HTMLElement>('[data-slot="layout-scroll-end"]')!;
          footer.style.height = sample.wrappedBand + "px";
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          return document.activeElement!.getBoundingClientRect().bottom - footer.getBoundingClientRect().top;
        }, fixture);
        expect(covered).toBeLessThanOrEqual(0);
        const shift = await area.evaluate(async node => {
          const top = node.scrollTop;
          node.querySelector<HTMLButtonElement>('[data-slot="layout-scroll-start"] button')!.focus({ preventScroll: true });
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          return node.scrollTop - top;
        });
        expect(shift).toBe(0);
      }
    }
  } finally {
    await browser.close();
  }
});
