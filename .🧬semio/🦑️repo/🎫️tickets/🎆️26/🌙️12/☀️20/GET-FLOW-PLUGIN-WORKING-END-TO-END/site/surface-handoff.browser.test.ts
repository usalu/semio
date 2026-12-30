import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import Ajv from "ajv";
import scenarios from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/♿️surface-focus/focus-handoff.json" with { type: "json" };
import schema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/♿️surface-focus/focus-handoff.schema.json" with { type: "json" };

const shell = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/♿️surface-shell/🟦️.tsx", import.meta.url));

test("renderer changes retain surface focus without taking focus from outside", async () => {
  expect(new Ajv().validate(schema, scenarios)).toBe(true);
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "surface-focus-"));
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    const entry = join(root, "browser.tsx");
    await writeFile(entry, `
      import React, { useState } from "react";
      import { createRoot } from "react-dom/client";
      import { SurfaceAccessibilityShell } from ${JSON.stringify(shell)};
      function App() {
        const [kind, setKind] = useState("world-3d");
        window.setKind = setKind;
        const record = { id: 7, key: "surface", component: { type: "surface", kind }, accessibility: { label: "Preview" }, bindings: [] };
        return <><button id="outside">Outside</button><SurfaceAccessibilityShell record={record} context={{}}><div key={kind} data-drawing-surface="" tabIndex={0}><button onKeyDown={event => { if (event.key === "Enter") { event.currentTarget.parentElement.focus(); setKind(kind === "world-3d" ? "canvas-2d" : "world-3d"); } }}>Outline</button></div></SurfaceAccessibilityShell></>;
      }
      createRoot(document.querySelector("#mount")).render(<App />);
    `);
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    expect(built.success).toBe(true);
    const script = await built.outputs[0]!.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) { return new URL(request.url).pathname === "/browser.js" ? new Response(script, { headers: { "content-type": "application/javascript" } }) : new Response('<div id="mount"></div><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } }); } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    for (const scenario of scenarios) {
      const page = await browser.newPage();
      await page.goto(server.url.href);
      await page.locator("[data-drawing-surface]").waitFor();
      await page.evaluate((kind) => (window as any).setKind(kind), scenario.from);
      await page.locator("[data-drawing-surface] button").focus();
      if (scenario.focus === "outside") {
        await page.locator("#outside").focus();
        await page.evaluate((kind) => (window as any).setKind(kind), scenario.to);
      } else await page.keyboard.press("Enter");
      await expect(page.locator(scenario.focus === "outside" ? "#outside" : "[data-drawing-surface]").evaluate((element) => element === document.activeElement)).resolves.toBe(true);
      await page.close();
    }
  } finally {
    await browser?.close();
    await server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 35_000);
