import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import type {Page} from "playwright";
import fixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with {type:"json"};

const origin = new URL(process.argv[2] ?? "");
if (origin.protocol !== "http:" || !["127.0.0.1", "localhost"].includes(origin.hostname)) throw Error("A local Flow playground address is required");
origin.searchParams.set("example", "demo");
const {chromium, expect} = await import(resolve(process.argv[3]!, "test.mjs")) as typeof import("@playwright/test");
const browser = await chromium.launch({args:["--in-process-gpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"]});

type Wire = (typeof fixture.wires)[number];
type Snapshot = {widgets:{id:string; kind:string; neuronKind?:string; value?:number}[]; synapses:Wire[]};

/** ⌨️ Runs one exact command through the keyboard palette. */
async function palette(page:Page, title:string, command:string):Promise<void> {
 await page.keyboard.press("Escape");
 await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
 await page.keyboard.press("ControlOrMeta+p");
 await page.locator("[role=dialog] [data-slot=command-input]").first().fill(title);
 await expect(page.locator(`[data-command-item-id$="${command}"]`).first()).toBeVisible();
 const active = page.locator("[role=option][aria-selected=true]").first();
 for (let step = 0; step < 12 && !(await active.getAttribute("data-command-item-id"))?.endsWith(command); step++) await page.keyboard.press("ArrowDown");
 expect(await active.getAttribute("data-command-item-id")).toMatch(new RegExp(`${command.replaceAll(".", "\\.")}$`));
 await page.keyboard.press("Enter");
}

/** 🌊️ Runs the published Flow demo's real graph edit against the direct renderer. */
async function exercise(page:Page, labels:(typeof fixture.locales)[keyof typeof fixture.locales]):Promise<void> {
 const {surface, insertion, connection, slider, inspection, evaluation, wires, archive, undo, redo} = fixture;
 const graph = page.locator(`[data-surface-id="${surface}"][data-host-snapshot-json]`);
 const snapshot = async () => JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as Snapshot;
 const status = async (id:string) => JSON.parse((await graph.getAttribute("data-status-json")) ?? "{}")[id]?.status;
 await page.goto(origin.href, {waitUntil:"domcontentloaded", timeout:90_000});
 await expect(graph).toBeVisible({timeout:90_000});
 const thumb = graph.getByRole("slider", {name:slider.label, exact:true});
 await expect(thumb).toHaveAttribute("aria-valuenow", String(slider.initial));
 const initial = await snapshot();
 expect(initial.synapses).toMatchObject(wires);
 await expect.poll(() => status(evaluation.id), {timeout:20_000}).toBe(evaluation.status);

 const canvas = graph.locator('[data-gesture-surface="flow"]');
 const bounds = await canvas.boundingBox();
 if (!bounds) throw Error("Flow gesture canvas is unavailable");
 await canvas.dblclick({position:{x:bounds.width * insertion.xFraction, y:bounds.height * insertion.yFraction}});
 const search = graph.getByRole("textbox");
 await search.fill(insertion.operator);
 await expect(graph.getByRole("option").getByText(insertion.operator, {exact:true})).toBeVisible();
 await search.press("Enter");
 const initialIds = new Set(initial.widgets.map(({id}) => id));
 const added = async () => (await snapshot()).widgets.filter(({id}) => !initialIds.has(id));
 await expect.poll(added).toMatchObject([{kind:"neuron", neuronKind:insertion.operator}]);
 const [{id}] = await added();

 const open = graph.getByTestId("flow-connect-open");
 await expect(open).toHaveAccessibleName(labels.connectPorts);
 const sourceNode = graph.getByRole("combobox", {name:labels.sourceNode, exact:true});
 const sourcePort = graph.getByRole("combobox", {name:labels.sourcePort, exact:true});
 const targetNode = graph.getByRole("combobox", {name:labels.targetNode, exact:true});
 const targetPort = graph.getByRole("combobox", {name:labels.targetPort, exact:true});
 const submit = graph.getByRole("button", {name:labels.connect, exact:true});
 const newWires = async () => (await snapshot()).synapses.filter(wire => wire.to === id);
 await open.press("Enter");
 await expect(sourceNode).toBeFocused();
 await expect(submit).toBeDisabled();
 await sourceNode.press("Escape");
 await expect(sourceNode).toHaveCount(0);
 await expect(open).toBeFocused();
 expect(await newWires()).toEqual([]);
 const expected = connection.toPorts.map(toPort => ({from:connection.from, fromPort:connection.fromPort, to:id, toPort}));
 for (const [index, wire] of expected.entries()) {
  await open.press("Enter");
  await sourceNode.selectOption(wire.from);
  await sourcePort.selectOption(wire.fromPort);
  await targetNode.selectOption(wire.to);
  await targetPort.selectOption(wire.toPort);
  await submit.press("Enter");
  await expect.poll(newWires).toEqual(expect.arrayContaining(expected.slice(0, index + 1).map(item => expect.objectContaining(item))));
 }
 await expect.poll(() => status(id), {timeout:20_000}).toBe(connection.status);
 await graph.press(undo);
 await expect.poll(newWires).toMatchObject([expected[0]]);
 await graph.press(redo);
 await expect.poll(newWires).toEqual(expect.arrayContaining(expected.map(wire => expect.objectContaining(wire))));

 const panel = page.locator(`[data-slot="panel"][data-active-tab-id="${inspection.tab}"][data-panel-visible="true"]`);
 if (!(await panel.isVisible())) await page.locator(`[id="${inspection.tab}"]`).click();
 const row = panel.getByRole("treeitem", {name:inspection.row, exact:true});
 for (const _ of (await snapshot()).widgets) {
  if ((await graph.getAttribute("data-diagram-focused-node")) === slider.id) break;
  await graph.press(inspection.focusKey);
 }
 await expect(graph).toHaveAttribute("data-diagram-focused-node", slider.id);
 await graph.press(inspection.selectKey);
 await expect(row).toBeVisible();
 await graph.press(inspection.clearKey);
 await expect(row).toHaveCount(0);

 const sliderValue = async () => (await snapshot()).widgets.find(widget => widget.id === slider.id)?.value;
 await thumb.press(slider.key);
 await expect.poll(sliderValue).toBe(slider.edited);
 await expect(thumb).toHaveAttribute("aria-valuenow", String(slider.edited));
 await graph.press(undo);
 await expect.poll(sliderValue).toBe(slider.initial);
 await graph.press(redo);
 await expect.poll(sliderValue).toBe(slider.edited);
 await expect.poll(() => status(evaluation.id), {timeout:20_000}).toBe(evaluation.status);

 const saved = await snapshot();
 const download = page.waitForEvent("download", {timeout:30_000});
 void download.catch(() => {});
 await palette(page, labels.exportDocument, archive.exportCommand);
 const file = await download;
 expect(file.suggestedFilename().endsWith(archive.extension)).toBe(true);
 const buffer = await readFile(await file.path());
 expect(buffer.length).toBeGreaterThan(0);
 await page.reload({waitUntil:"domcontentloaded", timeout:90_000});
 await expect(graph).toBeVisible({timeout:90_000});
 await expect.poll(sliderValue, {timeout:20_000}).toBe(slider.initial);
 const name = `flow${archive.extension}`;
 const opened = page.getByText(labels.opened.replace("{file}", name), {exact:true}).waitFor({state:"visible", timeout:60_000});
 void opened.catch(() => {});
 const chooser = page.waitForEvent("filechooser", {timeout:20_000});
 void chooser.catch(() => {});
 await palette(page, labels.importDocument, archive.importCommand);
 await (await chooser).setFiles({name, mimeType:"application/octet-stream", buffer});
 await opened;
 await expect.poll(sliderValue, {timeout:20_000}).toBe(slider.edited);
 expect((await snapshot()).widgets.map(({id, kind}) => ({id, kind}))).toEqual(saved.widgets.map(({id, kind}) => ({id, kind})));
 expect((await snapshot()).synapses).toEqual(saved.synapses);
 await expect.poll(() => status(id), {timeout:20_000}).toBe(connection.status);
}

try {
 for (const [locale, labels] of Object.entries(fixture.locales)) {
  const context = await browser.newContext({locale});
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
   if (message.type() === "error" || /^input #\d+ .* refused: /.test(message.text())) errors.push(message.text());
  });
  page.on("response", response => {
   if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
  });
  page.on("requestfailed", request => errors.push(`${request.failure()?.errorText} ${request.url()}`));
  try {
   await exercise(page, labels);
   expect(errors).toEqual([]);
   console.log(`Flow ${locale} opened, evaluated, connected, replayed, saved, and reopened`);
  } catch (error) {
   console.error((await page.locator("body").ariaSnapshot().catch(() => "Page unavailable")).slice(0, 4000));
   throw error;
  } finally {
   await context.close();
  }
 }
} finally {
 await browser.close();
}
