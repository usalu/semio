/** 🔬️ Timeline of two edits, an undo and a save on the published site with the guest's runtime diagnostics armed through its environment: every reactor more-work line with its sources and retained surfaces. Without diagnostics (`save` mode) every timer of 20 s or more is recorded with its stack and whether it fired or was cleared. `probe.ts <out> <save|undo>` */
import { mkdirSync, writeFileSync } from "node:fs";
import { inBrowser, target } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const [out, mode] = process.argv.slice(2) as [string, "save" | "undo"];
mkdirSync(out, { recursive: true });
target.url = "http://127.0.0.1:6290/";
const zero = Date.now();
const lines: string[] = [];
const note = (at: number, text: string) => lines.push(`${String(at - zero).padStart(7)} ${text}`);
const step = (text: string) => { note(Date.now(), `STEP ${text}`); console.log(`${Date.now() - zero} ${text}`); };

await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (/more-work|typed-operation silent|panic/u.test(text)) note(Date.now(), `console.${message.type()} ${text.slice(0, text.includes("silent") ? 6000 : 300)}`); });
  if (mode === "undo") await j.page.context().route("**/*preview2-shim/environment.js", async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: (await response.text()).replace("let _env = [];", 'let _env = [["SEMIO_RUNTIME_DIAGNOSTICS", "1"]];') });
    note(Date.now(), "STEP environment armed");
  });
  await j.page.exposeFunction("__probe", (at: number, text: string) => note(at, text));
  await j.page.addInitScript(() => {
    const tell = (text: string) => void (window as unknown as { __probe?: (at: number, text: string) => void }).__probe?.(Date.now(), text);
    const brief = (value: unknown, depth = 0): string => {
      if (value instanceof Uint8Array || value instanceof ArrayBuffer) {
        const bytes = value instanceof ArrayBuffer ? new Uint8Array(value) : value;
        return `bytes(${bytes.length}:${[...bytes.subarray(0, 60)].map((byte) => (byte > 31 && byte < 127 ? String.fromCharCode(byte) : ".")).join("")})`;
      }
      if (typeof value !== "object" || value === null) return String(value).slice(0, 60);
      if (depth > 2) return "…";
      return `{${Object.entries(value as Record<string, unknown>).slice(0, 8).map(([key, inner]) => `${key}:${brief(inner, depth + 1)}`).join(",")}}`;
    };
    const Native = window.Worker;
    let count = 0;
    window.Worker = class extends Native {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        const name = `w${++count}:${options?.name ?? String(url).split("/").pop()?.slice(0, 40)}`;
        const send = this.postMessage.bind(this);
        this.postMessage = ((message: unknown, transfer?: Transferable[]) => { tell(`> ${name} ${brief(message).slice(0, 300)}`); return send(message, transfer as Transferable[]); }) as Worker["postMessage"];
        this.addEventListener("message", (event) => tell(`< ${name} ${brief(event.data).slice(0, 300)}`));
      }
    };
    const later = window.setTimeout.bind(window), clear = window.clearTimeout.bind(window), long = new Map<number, number>();
    window.setTimeout = ((handler: (...rest: unknown[]) => void, delay?: number, ...rest: unknown[]) => {
      if (typeof handler !== "function" || (delay ?? 0) < 20_000) return later(handler, delay, ...rest);
      const stack = (new Error().stack ?? "").split("\n").slice(2, 7).map((frame) => frame.trim().replace(/https?:\/\/[^/]+\//u, "")).join(" < ");
      const id: number = later(() => { long.delete(id); tell(`TIMER fired ${id} ${delay}`); handler(...rest); }, delay);
      long.set(id, delay!);
      tell(`TIMER set ${id} ${delay} ${stack}`);
      return id;
    }) as typeof window.setTimeout;
    window.clearTimeout = ((id?: number) => { if (id !== undefined && long.delete(id)) tell(`TIMER cleared ${id}`); clear(id); }) as typeof window.clearTimeout;
    let bar = "";
    new MutationObserver(() => {
      const text = [...document.querySelectorAll("[role=status], [data-semio-transient-notice]")].map((element) => (element.textContent ?? "").trim()).filter(Boolean).join(" | ").slice(0, 300);
      if (text !== bar) tell(`bar ${(bar = text)}`);
    }).observe(document, { childList: true, subtree: true, characterData: true });
    window.addEventListener("keydown", (event) => tell(`keydown ${event.metaKey ? "Meta+" : ""}${event.ctrlKey ? "Control+" : ""}${event.key}`), true);
  });
  try {
    await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]), "Site.xlsx", "Data", { A2: "apple" });
    step("opened");
    await j.type("Data", "A3", "pear");
    step("A3 shown");
    const save = async (label: string, cells: Record<string, string>) => {
      step(`${label} pressed`);
      await j.save("Site-saved.xlsx", { sheetNames: ["Data"], cells }).then(() => step(`${label} done`), (error) => step(`${label} failed ${String(error).slice(0, 200)}`));
    };
    if (mode === "save") {
      await j.page.waitForTimeout(3_000);
      await save("save after typing", { "Data!A3": "pear" });
      await save("save unchanged", { "Data!A3": "pear" });
    } else {
      await j.type("Data", "B2", "5");
      step("B2 shown");
      await j.undo();
      step("undo pressed");
      await j.expectCells("Data", { B2: "3" }, "undo", 30_000).then(() => step("undo seen"), (error) => step(`undo NOT seen ${String(error).slice(0, 200)}`));
      await j.page.waitForTimeout(20_000);
      step("end of wait");
      await save("save after undo", { "Data!A3": "pear" });
    }
    step("end");
  } finally {
    writeFileSync(`${out}/timeline.log`, lines.join("\n"));
  }
})("en", "probe", out).then(() => step("DONE"), (error) => { step(`FAILED ${String(error).slice(0, 600)}`); process.exitCode = 1; });
process.exit(process.exitCode ?? 0);
