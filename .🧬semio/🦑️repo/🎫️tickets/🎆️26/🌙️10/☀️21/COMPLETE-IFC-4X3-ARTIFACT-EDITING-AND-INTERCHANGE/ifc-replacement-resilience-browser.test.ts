import {test} from "bun:test";
import {expect} from "@playwright/test";
import {chromium, type Browser, type Page} from "playwright";
import {readFile} from "node:fs/promises";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv/dist/2020";
import vector from "./ifc-replacement-resilience-cases.json";
import schema from "./ifc-replacement-resilience.schema.json";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const candidate = process.env.IFC_POC_TEST_DIR;
const pin = process.env.IFC_EXPECTED_MANIFEST_SHA256 ?? process.env.IFC_POC_TEST_MANIFEST;
if (!candidate || !pin || !/^[a-f0-9]{64}$/.test(pin)) throw Error("Set IFC_POC_TEST_DIR and IFC_EXPECTED_MANIFEST_SHA256 to the isolated candidate");
const directory = resolve(candidate);
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite, closeStaticSite} = await import(pathToFileURL(host).href);

test("accepted edits survive undo, failed replacement and a conflicting draft save", async () => {
 expect(new Ajv({strict:true}).compile(schema)(vector)).toBe(true);
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
 const original = await readFile(join(directory,"wall.ifc"));
 const {origin, server} = await serveStaticSite(directory);
 let browser: Browser | undefined;
 try {
  browser = await chromium.launch({downloadsPath: join(import.meta.dirname,"🗑️generated","ifc-replacement-resilience-downloads")});
  const context = await browser.newContext({acceptDownloads:true});
  const first = await context.newPage();
  const download = async (page: Page) => {
   const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
   return readFile((await file.path())!);
  };
  const setName = async (page: Page, value: string) => {
   await page.locator("#name").fill(value); await page.locator("#apply").click();
   await expect(page.locator("#export")).toBeEnabled(); await expect(page.locator("#name")).toHaveValue(value);
  };
  const save = async (page: Page) => {
   await page.locator("#draft-save").click();
   await expect(page.locator("#draft-status")).toHaveText("Local draft saved");
  };
  await first.goto(origin); await first.locator("#language").selectOption("en");
  await first.locator("#sample").click(); await first.locator("#entity").selectOption(vector.entity);
  await expect(first.locator("#name")).toHaveValue(vector.original);
  await setName(first,vector.first);
  const edited = await download(first);
  expect(edited.toString()).toBe(original.toString().replace("'"+vector.original+"'","'"+vector.first+"'"));
  await first.locator("#undo").click(); await expect(first.locator("#redo")).toBeEnabled();
  expect(await download(first)).toEqual(original);
  await first.locator("#sample").click();
  const dialog = first.getByRole("alertdialog");
  await expect(dialog).toBeVisible(); await expect(first.locator("#replace-model-keep")).toBeFocused();
  await first.keyboard.press("Escape"); await expect(dialog).toBeHidden();
  await first.locator("#redo").click(); expect(await download(first)).toEqual(edited);
  await first.locator("#file").setInputFiles({name:"malformed.ifc",mimeType:"application/x-ifc",buffer:Buffer.from("not a STEP document")});
  await expect(dialog).toBeVisible(); await first.locator("#replace-model-confirm").click();
  await expect(first.locator("#status")).toContainText("header is malformed", {timeout:10000});
  await expect(first.locator("#name")).toHaveValue(vector.first); expect(await download(first)).toEqual(edited);
  await save(first);
  const second = await context.newPage(); await second.goto(origin); await second.locator("#language").selectOption("en");
  await restoreProbeDraft(second); await second.locator("#entity").selectOption(vector.entity);
  await expect(second.locator("#name")).toHaveValue(vector.first);
  await setName(first,vector.newer); await save(first);
  await setName(second,vector.conflict); const conflict = await download(second);
  await second.locator("#draft-save").click(); await expect(second.locator("#draft-status")).toContainText("changed in another tab");
  await second.locator("#sample").click(); const secondDialog = second.getByRole("alertdialog");
  await expect(secondDialog).toBeVisible(); await second.locator("#replace-model-keep").click();
  await expect(second.locator("#name")).toHaveValue(vector.conflict); expect(await download(second)).toEqual(conflict);
  await expect(second.locator("#undo")).toBeEnabled();
 } finally { await browser?.close(); await closeStaticSite(server); }
}, 120000);
