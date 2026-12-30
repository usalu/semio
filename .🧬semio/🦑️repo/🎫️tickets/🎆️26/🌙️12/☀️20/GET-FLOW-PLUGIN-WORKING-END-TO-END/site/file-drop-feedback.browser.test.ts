import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const fileDrop = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🟦️.ts", import.meta.url));

test("the shell's browser bundle draws and clears the file-drop target", async () => {
  const built = await Bun.build({ entrypoints: [fileDrop], target: "browser" });
  const script = await built.outputs.find(output => output.path.endsWith(".js"))!.text();
  const style = await built.outputs.find(output => output.path.endsWith(".css"))!.text();
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/drop.js") return new Response(script, { headers: { "content-type": "application/javascript" } });
    if (path === "/drop.css") return new Response(style, { headers: { "content-type": "text/css" } });
    return new Response('<link rel="stylesheet" href="/drop.css"><main data-slot="window" style="--ring: rgb(10 85 194)"><button>Drop target</button></main>', { headers: { "content-type": "text/html" } });
  } });
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage();
    await page.goto(server.url.href);
    const feedback = await page.evaluate(async () => {
      const { installNaturalFileDropV1 } = await import(new URL("/drop.js", location.href).href);
      const opened: string[] = [];
      const dispose = installNaturalFileDropV1(document, async (file: File) => { opened.push(file.name); });
      const surface = document.querySelector("main")!;
      const target = document.querySelector("button")!;
      const dataTransfer = new DataTransfer();
      dataTransfer.items.add(new File(["Flow"], "flow.json", { type: "application/json" }));
      const drag = () => target.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer }));
      const accepted = !drag();
      const computed = getComputedStyle(surface);
      const ring = [computed.outlineStyle, computed.outlineWidth, computed.outlineColor, computed.outlineOffset];
      target.dispatchEvent(new DragEvent("dragleave", { bubbles: true, dataTransfer }));
      const left = getComputedStyle(surface).outlineStyle;
      drag();
      target.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer }));
      const dropped = getComputedStyle(surface).outlineStyle;
      dispose();
      return { accepted, ring, left, dropped, opened };
    });
    expect(feedback).toEqual({ accepted: true, ring: ["solid", "2px", "rgb(10, 85, 194)", "-2px"], left: "none", dropped: "none", opened: ["flow.json"] });
  } finally {
    await browser?.close();
    server.stop(true);
  }
}, 20_000);
