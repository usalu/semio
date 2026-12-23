/** 🔬️ Does the page become idle after opening a workbook? Worker messages and long tasks per second, the CPU of the browser processes, the console lines naming the
 * load job, and whether a typed value is drawn. Usage: `bun probe-idle.ts [rows ...]` (10 columns each). */
import { execSync } from "node:child_process";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

function count(): void {
  const log = { messages: 0, tasks: 0, taskMs: 0 };
  (window as unknown as { __idle: typeof log }).__idle = log;
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      this.addEventListener("message", () => (log.messages += 1));
    }
    postMessage(...args: unknown[]): void {
      log.messages += 1;
      (Native.prototype.postMessage as (...values: unknown[]) => void).apply(this, args);
    }
  } as typeof Worker;
  new PerformanceObserver((list) => {
    for (const entry of list.getEntries()) {
      log.tasks += 1;
      log.taskMs += entry.duration;
    }
  }).observe({ entryTypes: ["longtask"] });
}

const cpu = () => execSync("ps -Ao pcpu,command").toString().split("\n").filter((line) => /chrome-headless|chromium/iu.test(line)).reduce((sum, line) => sum + Number.parseFloat(line.trim()), 0);
for (const rows of process.argv.slice(2).map(Number)) {
  await inBrowser(async (j) => {
    const named = new Map<string, number>();
    j.page.on("console", (message) => {
      const text = message.text();
      for (const word of ["load-workbook", "fault", "refus", "stall"]) if (text.includes(word) && !text.includes("stallprobe]")) named.set(word, (named.get(word) ?? 0) + 1);
      if (text.includes("load-workbook") && (named.get("load-workbook") ?? 0) <= 3) console.log("[probe] line", text.slice(0, 300));
    });
    await j.page.addInitScript(count);
    await j.s.boot();
    const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
    const opened = await j.s.openViaPicker(bytes, "Idle.xlsx", 1, editorId);
    await j.grid("Data").waitFor({ timeout: 240_000 });
    console.log(`[probe] ${rows * 10} cells: grid after ${Math.round(performance.now() - opened.chosenAt)} ms`);
    const read = () => j.page.evaluate(() => ({ ...(window as unknown as { __idle: { messages: number; tasks: number; taskMs: number } }).__idle }));
    for (let window = 1; window <= 4; window += 1) {
      const before = await read();
      await j.page.waitForTimeout(5_000);
      const after = await read();
      console.log(`[probe] ${rows * 10} cells, seconds ${window * 5 - 5}-${window * 5}: worker messages ${after.messages - before.messages}, long tasks ${after.tasks - before.tasks} (${Math.round(after.taskMs - before.taskMs)} ms), browser CPU ${Math.round(cpu())} %, console ${JSON.stringify([...named])}`);
    }
    await j.select("Data", "B2");
    await j.editor("Data", "B2");
    await j.page.keyboard.type("7");
    const started = performance.now();
    await j.page.keyboard.press("Enter");
    await j.expectCells("Data", { B2: "7" }, "typing", 60_000);
    console.log(`[probe] ${rows * 10} cells: typed value drawn after ${Math.round(performance.now() - started)} ms; notices ${JSON.stringify((await j.s.notices()).slice(-3))}`);
  })("en", `probe-idle-${rows * 10}`, join(import.meta.dir, `../🗑️generated/pane/probe-idle-${rows * 10}`)).catch((error) => console.log(`[probe] ${rows * 10} cells stopped: ${String(error).slice(0, 400)}`));
}
