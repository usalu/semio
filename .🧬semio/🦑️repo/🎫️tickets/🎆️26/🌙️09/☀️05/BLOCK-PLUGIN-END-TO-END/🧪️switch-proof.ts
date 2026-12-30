/** 🧪️ Edit, then leave the document: example switch (at once, after 1 s, after 5 s), New, Back and import, with the header's save state, the shell's dialogs and console lines, and the stored heads logged at each step.
 * Run: `node 🧪️switch-proof.ts <base URL> <screenshot folder> block3d|block5d` */
import { join } from "node:path";
import { chromium, type Page } from "playwright";

const [base, shots, route] = [process.argv[2]!, process.argv[3]!, process.argv[4]!];
const add = route === "block3d" ? /Add Vortex$/u : /Add Grip$/u;
const browser = await chromium.launch({ channel: "chrome" });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 }, acceptDownloads: true })).newPage();
if (process.env.SEMIO_WIRE === "1") await page.addInitScript(() => {
  const Native = window.Worker, words = ["localDocumentArchiveCapture", "documentArchiveHeld", "documentArchiveReplaced", "localDocumentArchive", "documentEditsStored", "externalChanged", "writeFailure", "status", "open", "close", "detach"];
  const describe = (direction: string, data: unknown) => {
    const wire = (data as { wire?: Uint8Array })?.wire;
    const text = wire ? new TextDecoder().decode(wire.subarray(0, 400)) : "";
    const word = words.find(candidate => text.includes(candidate));
    if (word && word !== "open" || (word && text.includes("clientInstanceId"))) console.log(`[wire] ${direction} ${word} ${wire!.length} ${word === "status" ? text.replace(/[^\x20-\x7e]+/g, " ").slice(0, 160) : ""}`);
  };
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) { super(url, options); this.addEventListener("message", event => describe("<-", event.data)); }
    postMessage(message: any, ...rest: any[]) { describe("->", message); return (Native.prototype.postMessage as any).call(this, message, ...rest); }
  } as any;
});
const started = Date.now();
const log = (line: string) => console.log(`${((Date.now() - started) / 1000).toFixed(1).padStart(6)}s ${line}`);
page.on("console", message => { if (/\[os-shell\]|Error|\[wire\]/u.test(message.text())) log(`console ${message.type()}: ${message.text().slice(0, 260)}`); });
page.on("pageerror", error => log(`pageerror ${error.message.slice(0, 260)}`));
page.on("framenavigated", frame => { if (frame === page.mainFrame()) log(`navigated ${frame.url()}`); });

const state = () => page.evaluate(async () => {
  const header = document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? "none";
  const request = indexedDB.open("semio-local-documents");
  const db = await new Promise<IDBDatabase>(done => { request.onsuccess = () => done(request.result); });
  const all = (store: string) => new Promise<{ keys: string[][]; values: any[] }>(done => { const tx = db.transaction(store).objectStore(store), keys = tx.getAllKeys(), values = tx.getAll(); tx.transaction.oncomplete = () => done({ keys: keys.result as string[][], values: values.result }); });
  const [heads, catalogue] = await Promise.all([all("heads"), all("catalogue")]);
  db.close();
  const last = localStorage.getItem("semio-local-documents:last");
  const entries = catalogue.values.map(entry => { const head = heads.values[heads.keys.findIndex(key => key[0] === entry.id)]; return `${entry.id === last ? "*" : ""}${entry.name || "''"}:r${head?.revision ?? 0}/${head?.bytes ?? 0}`; });
  const dialogs = [...document.querySelectorAll('[role="dialog"],[role="alertdialog"],[role="alert"]')].map(node => node.textContent?.trim().slice(0, 220)).filter(Boolean);
  const picker = document.querySelector("#playground\\.navbar\\.fixture")?.textContent?.trim();
  return { header, picker, entries, dialogs };
});
const report = async (step: string) => { log(`${step}: ${JSON.stringify(await state())}`); await page.screenshot({ path: join(shots, `${route}-${step.replace(/[^a-z0-9]+/giu, "-")}.png`) }); };
const ready = async () => {
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 120_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 60_000 }).catch(() => log("switch cover still shown after 60 s"));
  await page.waitForTimeout(2500);
};
const edit = async () => {
  await page.getByRole("menuitem", { name: "Actions", exact: true }).click();
  await page.getByRole("menuitem", { name: add }).first().click({ timeout: 8000 });
};
const example = async (name: string) => {
  await page.getByRole("combobox", { name: "Example" }).click();
  await page.getByRole("option", { name, exact: true }).click();
  const question = page.getByRole("button", { name: "Continue without saving" });
  if (await question.waitFor({ state: "visible", timeout: 2000 }).then(() => true, () => false)) { log("asked: Save this document first?"); await question.click(); }
  await page.waitForTimeout(8000);
};
const step = async (name: string, work: () => Promise<void>) => { try { await work(); } catch (error) { log(`${name} FAILED: ${String((error as Error).message).split("\n")[0]}`); } await report(name); };

await page.goto(new URL(`${route}/`, base).href);
await ready();
await report("start");
if (process.env.SEMIO_WIRE === "1") { await step("edit before 0 ms", edit); await step("switch after 0 ms", () => example("Nakagin Capsule")); await browser.close(); process.exit(0); }
if (process.env.SEMIO_FIRST === "1") { await step("edit", edit); await step("switch at once", () => example("Nakagin Capsule")); await step("edit after switch", edit); await page.waitForTimeout(4000); await report("settled"); await step("reload", async () => { await page.reload(); await ready(); }); await browser.close(); process.exit(0); }
for (const [wait, target] of [[0, "Nakagin Capsule"], [1000, "Hexagonal Cut Concrete Forest Left"], [5000, "Nakagin Capsule"]] as const) {
  await step(`edit before ${wait} ms`, edit);
  await page.waitForTimeout(wait);
  await step(`switch after ${wait} ms to ${target.split(" ")[0]}`, () => example(target));
}
await step("New", async () => { await page.keyboard.press("Alt+n"); const question = page.getByRole("button", { name: "Continue without saving" }); if (await question.waitFor({ state: "visible", timeout: 2000 }).then(() => true, () => false)) await question.click(); await page.waitForTimeout(6000); });
await step("switch from the new one", () => example("Hexagonal Cut Concrete Forest Left"));
await step("edit before Back", edit);
await page.waitForTimeout(3000);
await step("switch for Back", () => example("Nakagin Capsule"));
await step("Back", async () => { await page.getByRole("button", { name: "Back", exact: true }).click({ timeout: 6000 }); await page.waitForTimeout(8000); });
await step("list", async () => { await page.getByRole("menuitem", { name: "File", exact: true }).click(); await page.getByRole("menuitem", { name: /Recent Documents|Documents in this browser/u }).first().click(); await page.waitForTimeout(2000); });
await step("duplicate", async () => { await page.getByRole("button", { name: /^Duplicate/u }).first().click({ timeout: 6000 }); await page.waitForTimeout(3000); });
await step("list closed", async () => { await page.getByRole("button", { name: "Back to the document" }).click({ timeout: 6000 }); await page.waitForTimeout(2000); });
let file = "";
await step("export", async () => {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 20_000 }), page.getByRole("menuitem", { name: /^Export Document$/u }).first().click()]);
  file = join(shots, `${route}-export.semio-archive`); await download.saveAs(file);
});
await step("import", async () => {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), page.getByRole("menuitem", { name: /^Import Document/u }).first().click()]);
  await chooser.setFiles(file);
  const question = page.getByRole("button", { name: "Continue without saving" });
  if (await question.waitFor({ state: "visible", timeout: 2000 }).then(() => true, () => false)) await question.click();
  await page.waitForTimeout(10_000);
});
await step("reload", async () => { await page.reload(); await ready(); });
await browser.close();
