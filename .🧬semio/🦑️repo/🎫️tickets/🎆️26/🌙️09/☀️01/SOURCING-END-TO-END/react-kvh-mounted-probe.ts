import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, awaitBeacon, dismissIntroduction } from "./journey-kit.ts";
import { installKvhTrace } from "./react-kvh-trace.ts";

/** 🔬 Observes one physical Pool increase in an isolated browser context with response-local instrumentation.
 * @see ./react-first-add-dispatch-trace.md */
const out = join(import.meta.dir, "🗑️generated", "react-kvh-mounted-probe.json");
const browser = await chromium.launch({ headless: true });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1800, height: 1100 } });
const page = await context.newPage();
const deadline = setTimeout(() => { setTimeout(() => process.exit(124), 5_000); void browser.close().finally(() => process.exit(124)); }, 360_000);
const { events, patched, faults } = await installKvhTrace(context, process.env.KVH_RECEIPT_FIX === "1");
page.on("pageerror", error => faults.push("pageerror: " + error.message));
page.on("console", message => { if (message.type() === "error") faults.push("console: " + message.text()); });
let beacon: string | null | undefined;
let before: unknown;
let after: unknown;
let failure: string | undefined;
try {
  await page.goto(process.env.SOURCING_URL ?? "http://127.0.0.1:54953/", { waitUntil: "commit", timeout: 60_000 });
  beacon = await awaitBeacon(page, Date.now() + 300_000);
  await dismissIntroduction(page);
  const pool = page.getByRole("tabpanel", { name: "Pool", exact: true });
  const curated = page.getByRole("tabpanel", { name: "Curated", exact: true });
  const row = pool.getByRole("row").filter({ hasText: "KVH C24 100×200" }).first();
  await row.getByRole("button", { name: "Increase Curated", exact: true }).waitFor({ timeout: 30_000 });
  before = { pool: await row.innerText(), curated: await curated.innerText() };
  await row.getByRole("button", { name: "Increase Curated", exact: true }).click();
  await page.waitForTimeout(12_000);
  after = { pool: await row.innerText(), curated: await curated.innerText() };
  if (["table", "funnel", "dispatch", "retained", ...(process.env.KVH_RECEIPT_FIX === "1" ? ["receipt-fix"] : [])].some(kind => patched[kind] !== 1)) throw new Error("Required route instrumentation did not match exactly once; see receipt");
  const descriptor = events.find((event: any) => event.stage === "table") as any;
  if (descriptor?.value?.descriptor?.args?.objectId !== "beam-kvh-c24" || descriptor?.value?.patch?.delta !== 1) throw new Error("Expected KVH curationSetCount descriptor was not observed; see receipt");
} catch (error) {
  failure = String(error);
  throw error;
} finally {
  clearTimeout(deadline);
  await mkdir(join(import.meta.dir, "🗑️generated"), { recursive: true });
  await writeFile(out, JSON.stringify({ beacon, receiptFixRequested: process.env.KVH_RECEIPT_FIX === "1", patched, faults, before, after, events, failure }, null, 2));
  await context.close();
  await browser.close();
}
