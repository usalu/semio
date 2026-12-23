/** 🧷️ Keeps one browser with one opened workbook and runs small step files against it, so that a fault is looked at without booting again.
 * Usage: `XLSX_TOUCH=375 bun shell-hold.ts [en|de]` (no XLSX_TOUCH: 1440 px desktop), then `curl -s --data /absolute/step.ts 127.0.0.1:6281`; a step file exports
 * `default async (j, tools) => string`. The body `open` boots and opens the workbook again (after a source change), `end` closes the browser. */
import { join } from "node:path";
import { appendFileSync, mkdirSync } from "node:fs";
import { editorId, inBrowser, target } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

target.url = process.env.XLSX_PANE_URL ?? "http://127.0.0.1:6280/";
const locale = process.argv[2] === "de" ? "de" : "en";
const width = Number(process.env.XLSX_TOUCH ?? 1440);
const out = join(import.meta.dir, `../🗑️generated/pane/shell/${width}-${locale}`);
mkdirSync(out, { recursive: true });
const book = () => workbook([{ name: "Data", cells: rowCells(Array.from({ length: 80 }, (_, row) => Array.from({ length: 12 }, (_, column) => row * 12 + column))) }]);

await inBrowser(async (j) => {
  const lines: string[] = [];
  j.page.on("console", (message) => { if (!/stallprobe|\[vite\]|typed-operation slots/u.test(message.text())) { const line = `${message.type()} ${message.text().slice(0, 600)}`; lines.push(line); appendFileSync(join(out, "console.log"), `${new Date().toISOString().slice(11, 19)} ${line}\n`); } });
  j.page.on("pageerror", (error) => appendFileSync(join(out, "console.log"), `${new Date().toISOString().slice(11, 19)} PAGE ERROR ${String(error.stack ?? error).slice(0, 900)}\n`));
  let picture = 0;
  const watch = setInterval(() => void j.page.screenshot({ path: join(out, `watch-${String(picture++ % 30).padStart(2, "0")}.jpg`), type: "jpeg", quality: 40, scale: "css", timeout: 5_000 }).catch(() => undefined), 20_000);
  if (!process.env.XLSX_TOUCH) await j.page.setViewportSize({ width: 1440, height: 900 });
  const session = await j.page.context().newCDPSession(j.page);
  const touch = (type: "touchStart" | "touchMove" | "touchEnd", x?: number, y?: number) => session.send("Input.dispatchTouchEvent", { type, touchPoints: x === undefined ? [] : [{ x, y: y! }] });
  const centre = async (reference: string) => { const box = (await j.cell("Data", reference).boundingBox())!; return [box.x + box.width / 2, box.y + box.height / 2] as const; };
  const open = async () => {
    await j.s.boot();
    const opened = await j.s.openViaPicker(book(), "Touch.xlsx", 1, editorId);
    return `opened ${JSON.stringify(opened.notes).slice(0, 300)}; grid visible ${await j.grid("Data").isVisible()}`;
  };
  const tools = { touch, centre, lines, out, width, session, book, open };
  let end!: () => void;
  const done = new Promise<void>((resolve) => { end = resolve; });
  const server = Bun.serve({
    port: 6281, hostname: "127.0.0.1", idleTimeout: 0,
    async fetch(request) {
      const step = (await request.text()).trim();
      if (step === "end") { end(); return new Response("ended\n"); }
      const from = lines.length;
      const result = await Promise.race([step === "open" ? open() : import(`${step}?${Date.now()}`).then((module) => module.default(j, tools)), new Promise<string>((stop) => setTimeout(() => stop("STOPPED after 700 s"), 700_000))]).catch((error: unknown) => `FAILED ${String(error).slice(0, 900)}`);
      return new Response(`${result}\n--- console\n${lines.slice(from).slice(-60).join("\n")}\n`);
    },
  });
  console.log("holding");
  await done;
  clearInterval(watch);
  server.stop(true);
})(locale, `shell-${width}`, out);
