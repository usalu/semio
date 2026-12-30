/** 🔬️ Applies one kind of edit to a fresh form, reloads and tells which edits keep the stored form from opening: `reopen-bisect.ts <origin> [case,…]`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
process.env.FORMS_JOURNEY_PATH ??= "/";
const { Forms } = await import("../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts");
const suite = createRequire(join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts"));
const { chromium } = suite("@playwright/test") as typeof import("@playwright/test");
const [origin, list] = process.argv.slice(2);
if (!origin) throw Error("usage: reopen-bisect.ts <origin> [case,…]");
type F = InstanceType<typeof Forms>;
const kinds = ["text", "single", "multi", "number", "date", "rating", "matrix", "ranking", "slider", "calculated", "vector", "note", "file", "image", "signature"];
const add = async (forms: F, count: number) => { const step = await forms.addStep(), ids: string[] = []; for (let index = 0; index < count; index++) ids.push(await forms.addQuestion(step, kinds[index % kinds.length]!)); return { step, ids }; };
const conditional = async (forms: F, pages: number[], target: number) => { const ids: string[] = []; for (const count of pages) ids.push(...(await add(forms, count)).ids); await forms.select(forms.block(ids[target]!)); await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.condition.question.root.add")).click(); await forms.page.waitForTimeout(1500); };
const cases: Record<string, (forms: F) => Promise<unknown>> = {
  two: forms => add(forms, 2),
  cleared: async forms => { await forms.clearSteps(); await add(forms, 2); },
  title: async forms => { await add(forms, 1); await forms.property("forms-play-inspector.title.control", "Feedback"); },
  delete: async forms => { const { ids } = await add(forms, 3); const row = forms.block(ids[1]!).locator("[data-bl-focus]").first(); await row.focus(); await row.press("Delete"); await forms.page.waitForTimeout(1500); },
  undo: async forms => { await add(forms, 3); await forms.history("undo"); await forms.page.waitForTimeout(1500); },
  redo: async forms => { await add(forms, 3); await forms.history("undo"); await forms.page.waitForTimeout(1000); await forms.history("redo"); await forms.page.waitForTimeout(1500); },
  move: async forms => { const { ids } = await add(forms, 3); const row = forms.block(ids[1]!).locator("[data-bl-focus]").first(); await row.focus(); await row.press("Alt+ArrowUp"); await forms.page.waitForTimeout(1500); },
  condition: async forms => { const { ids } = await add(forms, 3); await forms.select(forms.block(ids[2]!)); await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.condition.question.root.add")).click(); await forms.page.waitForTimeout(1500); },
  fifteen: forms => add(forms, 15),
  thirty: forms => add(forms, 30),
  conditions: async forms => { const first = await add(forms, 3), second = await add(forms, 2); for (const [row, key] of [[forms.builder.locator(`[data-step-id="${second.step}"]`), "step"], [forms.block(second.ids[1]!), "question"]] as const) { await forms.select(row); await (await forms.reveal(await forms.panel("inspection"), `forms-play-inspector.condition.${key}.root.add`)).click(); await forms.page.waitForTimeout(1500); } void first; },
  pageCondition: async forms => { await add(forms, 1); const { step } = await add(forms, 1); await forms.select(forms.builder.locator(`[data-step-id="${step}"]`)); await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.condition.step.root.add")).click(); await forms.page.waitForTimeout(1500); },
  crossCondition: async forms => { await add(forms, 1); const { ids } = await add(forms, 1); await forms.select(forms.block(ids[0]!)); await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.condition.question.root.add")).click(); await forms.page.waitForTimeout(1500); },
  same2: forms => conditional(forms, [2], 1),
  same2b: forms => conditional(forms, [2], 0),
  cross1: forms => conditional(forms, [1, 1], 1),
  cross2: forms => conditional(forms, [2, 2], 2),
  cross3: forms => conditional(forms, [1, 2], 2),
  back: forms => conditional(forms, [1, 1], 0),
  pages3: forms => conditional(forms, [1, 0, 1], 1),
  option: async forms => { const { ids } = await add(forms, 2); await forms.select(forms.block(ids[1]!)); await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.options.add")).click(); await forms.page.waitForTimeout(1500); },
  label: async forms => { const { ids } = await add(forms, 2); await forms.select(forms.block(ids[1]!)); await forms.property("forms-play-inspector.question.label.control", "Colour"); await forms.node("forms-play-inspector.question.required.control").click(); await forms.page.waitForTimeout(1500); },
  ...Object.fromEntries(kinds.map(kind => [`kind-${kind}`, async (forms: F) => { await forms.addQuestion(await forms.addStep(), kind); }])),
};
/** 📼️ Writes every stored checkpoint of the page beside the probe's output for a native replay. */
async function writeStore(page: import("@playwright/test").Page, name: string): Promise<void> {
  const rows = await page.evaluate(async () => {
    const open = await new Promise<IDBDatabase>(done => { const request = indexedDB.open("semio-local-documents"); request.onsuccess = () => done(request.result); });
    const read = (store: string) => new Promise<unknown[]>(done => { const request = open.transaction(store).objectStore(store).getAll(); request.onsuccess = () => done(request.result); });
    const plain = async (value: unknown): Promise<unknown> => value instanceof Blob ? { blob: Array.from(new Uint8Array(await value.arrayBuffer())) } : value instanceof ArrayBuffer ? { blob: Array.from(new Uint8Array(value)) } : ArrayBuffer.isView(value) ? { blob: Array.from(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) } : Array.isArray(value) ? Promise.all(value.map(plain)) : value && typeof value === "object" ? Object.fromEntries(await Promise.all(Object.entries(value).map(async ([key, item]) => [key, await plain(item)]))) : value;
    return { checkpoints: await plain(await read("checkpoints")), heads: await plain(await read("heads")) };
  });
  await Bun.write(join("/private/tmp/claude-501/s/037368078642/scratchpad/dbg", `store-${name}.json`), JSON.stringify(rows));
}
const browser = await chromium.launch();
for (const name of list ? list.split(",") : Object.keys(cases)) {
  const context = await browser.newContext({ baseURL: origin, locale: "en-US", viewport: { width: 1440, height: 4000 } }), page = await context.newPage(), notes: string[] = [];
  page.on("console", message => { if (process.env.DEBUG_NOTES || message.type() !== "debug") notes.push(`${message.type()} ${message.text().slice(0, 900)}`); });
  page.on("pageerror", error => notes.push(`pageerror ${error.message.slice(0, 500)}`));
  try {
    const forms = new Forms(page, "en", { annotations: [], attach: async () => {}, outputPath: (file: string) => join("/private/tmp", file) } as never);
    await forms.open();
    await cases[name]!(forms);
    await page.waitForTimeout(2500);
    if (process.env.DUMP_STORE) await writeStore(page, name);
    const before = await forms.blocks.count(), from = Date.now();
    await page.reload({ waitUntil: "domcontentloaded" });
    const outcome = await Promise.race([
      page.waitForFunction(count => document.querySelectorAll("[data-block-id]").length >= count && document.querySelectorAll("[data-step-id]").length > 0, before, { timeout: 60_000 }).then(() => "reopened", () => "TIMEOUT"),
      page.getByText(/stopped loading/u).first().waitFor({ timeout: 60_000 }).then(() => "STOPPED", () => "TIMEOUT"),
    ]);
    console.log(`CASE ${name}: ${before} questions, ${outcome} after ${Date.now() - from} ms${notes.length ? `\n   ${notes.join("\n   ")}` : ""}`);
  } catch (error) { console.log(`CASE ${name}: probe failed ${(error as Error).message.split("\n")[0]}`); }
  await context.close();
}
await browser.close();
