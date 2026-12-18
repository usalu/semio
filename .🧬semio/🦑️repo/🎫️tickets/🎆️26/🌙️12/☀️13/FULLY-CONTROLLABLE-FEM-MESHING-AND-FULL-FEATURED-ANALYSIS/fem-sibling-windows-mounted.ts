import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const digest = process.env.FEM_EXPECTED_DIGEST;
async function verifyReceipt() {
  const response = await fetch(receipt);
  const served = (await response.json()).wasmSha256;
  if (!response.ok || !/^[0-9a-f]{64}$/.test(served) || served !== digest) throw Error("Unexpected serving receipt");
}
await verifyReceipt();
const matrix = join(resolve(import.meta.dir, "../../../../../../.."), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { activateGuestTrace, writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-window-reset-law.json"), "utf8"));
const out = join(import.meta.dir, "🗑️generated", "sibling-windows-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const records: unknown[] = [];
let phase = "workbench";
const tab = (id: string) => ctx.page.locator('[data-slot="mode-dock-tab"][data-window-id=' + JSON.stringify(id) + ']');

async function matchingWindows(title: string): Promise<string[]> {
  return ctx.page.getByRole("tab", { name: title, exact: true }).evaluateAll(elements => elements.map(element => element.closest("[data-window-id]")?.getAttribute("data-window-id") ?? "").filter(Boolean));
}

async function focus(id: string) {
  const host = tab(id);
  await host.getByRole("tab").press("Enter");
  if (await ctx.until(async () => await host.getAttribute("data-active") === "true", 10_000, 75) < 0) throw Error("Could not focus " + id);
  const body = await host.getByRole("tab").getAttribute("aria-controls");
  if (!body) throw Error("Window did not link its tab to a body " + id);
  return ctx.page.locator("[id=" + JSON.stringify(body) + "]");
}

async function duplicate(title: string) {
  const original = await matchingWindows(title);
  if (original.length !== 1) throw Error("Expected one " + title + " before opening its sibling");
  await focus(original[0]);
  await ctx.page.keyboard.press("ControlOrMeta+Shift+n");
  let ids: string[] = [];
  if (await ctx.until(async () => (ids = await matchingWindows(title)).length === 2, 15_000, 100) < 0) throw Error("Window shortcut did not create its sibling " + JSON.stringify(ids));
  return [original[0], ids.find(id => id !== original[0])!];
}

async function model(id: string) {
  const body = await focus(id);
  const transform = body.getByRole("button", { name: "Transform", exact: true });
  const rotate = body.getByRole("checkbox", { name: "Rotate", exact: true });
  const moveAxes = body.getByRole("checkbox", { name: "Move", exact: true });
  if (!await transform.isVisible()) await body.getByText("Utilities", { exact: true }).click();
  if (!await rotate.isVisible()) await transform.click();
  await rotate.waitFor({ timeout: 8000 });
  await moveAxes.waitFor({ timeout: 8000 });
  return { rotate, moveAxes };
}

const playback = () => ctx.page.getByRole("region", { name: "Playback", exact: true });
const publishedSpeed = async speed => Number(await speed.evaluate(element => element.closest("[data-published-value]")?.getAttribute("data-published-value") ?? Number.NaN));
async function results(id: string) {
  await ctx.panel("Results", true);
  await focus(id);
  const speed = playback().getByRole("slider", { name: "Speed", exact: true });
  const waveform = playback().getByRole("combobox", { name: "Waveform", exact: true });
  await speed.waitFor();
  return { speed, waveform };
}

async function apply(kind: string, id: string, patch: Record<string, unknown>) {
  if (kind === "model") {
    const controls = await model(id);
    for (const [field, value] of Object.entries(patch)) {
      const control = controls[field as keyof typeof controls];
      await control.setChecked(Boolean(value), { timeout: 8000 });
      if (await ctx.until(async () => await control.getAttribute("data-published-value") === String(value), 12_000, 100) < 0) throw Error(field + " did not publish on " + id);
    }
  } else {
    const { speed, waveform } = await results(id);
    const root = playback().locator('[data-slot="slider"]').filter({ has: ctx.page.getByRole("slider", { name: "Speed", exact: true }) });
    const readout = root.locator('[data-slot="slider-value"]');
    if (await readout.isVisible()) {
      await readout.press("Enter");
      const editor = root.getByRole("spinbutton");
      await editor.fill(String(patch.speed));
      await editor.press("Enter");
    } else {
      const start = Number(await ctx.readField({ loc: speed, role: "slider" }));
      const step = Number(await speed.getAttribute("step") ?? 0.05);
      const steps = Math.round((Number(patch.speed) - start) / step);
      if (!Number.isFinite(steps) || Math.abs(steps) > 100) throw Error("Unexpected playback step count " + steps);
      const arrow = steps < 0 ? "ArrowLeft" : "ArrowRight";
      await speed.focus();
      for (let index = 0; index < Math.abs(steps); index++) await ctx.page.keyboard.down(arrow);
      if (steps !== 0) await ctx.page.keyboard.up(arrow);
    }
    if (await ctx.until(async () => await publishedSpeed(speed) === patch.speed, 12_000, 90) < 0) throw Error("Playback speed did not publish on " + id);
    if ((await waveform.textContent())?.trim() !== patch.waveform) {
      const change = await ctx.chooseOption(waveform, new RegExp("^" + patch.waveform + "$"));
      if (!change.ok) throw Error("Could not set waveform on " + id);
    }
  }
}

async function exact(kind: string, id: string, expected: Record<string, unknown>) {
  const controls = kind === "model" ? await model(id) : await results(id);
  let observed: Record<string, unknown> = {};
  async function read() {
    if ("rotate" in controls) return {
      rotate: await controls.rotate.getAttribute("data-published-value") === "true",
      moveAxes: await controls.moveAxes.getAttribute("data-published-value") === "true",
    };
    return {
      speed: Number(await ctx.readField({ loc: controls.speed, role: "slider" })),
      waveform: (await controls.waveform.textContent())?.trim(),
    };
  }
  if (await ctx.until(async () => {
    observed = await read();
    return Object.entries(expected).every(([key, value]) => observed[key] === value);
  }, 12_000, 90) < 0) {
    const mounted = "speed" in controls ? await controls.speed.evaluate(element => ({
      id: element.id,
      published: element.closest("[data-published-value]")?.getAttribute("data-published-value"),
      domValue: element.value,
      focus: document.querySelector('[data-slot="mode-dock-tab"][data-active="true"]')?.getAttribute("data-window-id"),
    })) : null;
    throw Error(id + " expected " + JSON.stringify(expected) + ", read " + JSON.stringify({ observed, mounted }));
  }
  return observed;
}

async function reset(kind: string, id: string, before: Record<string, unknown>) {
  if (kind === "results") {
    await exact(kind, id, before);
    await ctx.page.getByRole("button", { name: "Reset Window Settings", exact: true }).click({ timeout: 8000 });
    return;
  }
  const body = await focus(id);
  if (await body.getByRole("checkbox", { name: "Rotate", exact: true }).isVisible()) {
    await body.getByRole("button", { name: "Transform", exact: true }).click();
  }
  await body.getByText("Actions", { exact: true }).click();
  await body.getByRole("button", { name: "Reset Window Settings", exact: true }).click({ timeout: 8000 });
}

try {
  await ctx.init();
  if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(ctx.page);
  await ctx.boot(90_000);
  await ctx.workbench();
  const documentBefore = JSON.stringify(await ctx.counts());
  await ctx.panel("Artifact", false);
  await ctx.panel("Inspection", false);
  for (const sample of fixture.sameKindEdited.filter(row => row.dimension === dimension)) {
    const title = sample.kind === "model" ? "Model" : "Results";
    const [left, right] = await duplicate(title);
    const ids = { [sample.sibling]: left, [sample.target]: right };
    const before = {};
    for (const edit of sample.edits) {
      phase = sample.id + " initial " + edit.window;
      await exact(sample.kind, ids[edit.window], sample.defaults);
      phase = sample.id + " edit " + edit.window;
      await apply(sample.kind, ids[edit.window], edit.patch);
      before[edit.window] = await exact(sample.kind, ids[edit.window], edit.patch);
    }
    phase = sample.id + " refocus sibling";
    await exact(sample.kind, left, before[sample.sibling]);
    phase = sample.id + " reset target";
    await reset(sample.kind, right, before[sample.target]);
    const after = {};
    for (const [key, expected] of Object.entries(sample.expected)) {
      phase = sample.id + " after reset " + key;
      after[key] = await exact(sample.kind, ids[key], expected as Record<string, unknown>);
    }
    phase = sample.id + " close target";
    await ctx.panel("Results", false);
    await tab(right).locator('[data-slot="mode-dock-tab-close"]').click();
    await tab(right).waitFor({ state: "detached", timeout: 15_000 });
    await exact(sample.kind, left, before[sample.sibling]);
    records.push({ id: sample.id, ids, before, after });
  }
  if (records.length !== 2) throw Error("Both same-kind sibling scenarios are required");
  if (JSON.stringify(await ctx.counts()) !== documentBefore) throw Error("Window changes affected the document roster");
  await verifyReceipt();
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, digest, records }, null, 2));
  console.log("PASS " + dimension + " two independently edited Model and Results windows each survived sibling reset and close");
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, digest, records, phase, error: String(error) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("sibling-windows-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
