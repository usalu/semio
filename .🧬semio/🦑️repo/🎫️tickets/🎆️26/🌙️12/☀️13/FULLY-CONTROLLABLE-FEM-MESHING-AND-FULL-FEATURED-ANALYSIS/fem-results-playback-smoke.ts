import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", "results-playback-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();

if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("The origin is serving an unexpected component");
const fixture = join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/🔣️direction.json");
const cases: { mode: string; phase: number; reverse: boolean; after: number; running: boolean }[] = JSON.parse(readFileSync(fixture, "utf8"));
const playback = () => ctx.page.getByRole("region", { name: "Playback", exact: true });
const slider = (name: string) => playback().getByRole("slider", { name, exact: true });
const button = (name: string) => playback().getByRole("button", { name, exact: true });
const phase = async () => Number(await ctx.readField({ loc: slider("Phase"), role: "slider" }));
const pressed = (name: string) => button(name).getAttribute("aria-pressed", { timeout: 5000 });

async function requireState(description: string, predicate: () => Promise<boolean>) {
  if (await ctx.until(predicate, 20_000, 75) < 0) throw Error(description + " timed out at phase " + await phase());
}
async function setSlider(name: string, value: number) {
  const loc = slider(name);
  await ctx.setField({ loc, role: "slider" }, value);
  await requireState(name + " publication", async () => Math.abs(Number(await ctx.readField({ loc, role: "slider" })) - value) < 0.00001);
}
async function direction(reverse: boolean) {
  if ((await pressed("Play in reverse")) !== String(reverse)) await button("Play in reverse").click();
  await requireState("Playback direction", async () => await pressed("Play in reverse") === String(reverse));
}
async function focusResults() {
  const { x, y, width } = APPS[dimension].resultsClip;
  await ctx.page.mouse.click(Math.round(x + width * 0.1), y + 110);
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  await focusResults();
  await ctx.panel("Results", true);
  const loop = playback().getByRole("combobox", { name: "Loop", exact: true });
  const selected = await ctx.chooseOption(loop, "Once");
  if (!selected.ok) throw Error(selected.why ?? "Once playback is unavailable");
  await requireState("Once playback", async () => (await loop.textContent())?.trim() === "Once");

  await setSlider("Phase", 0.5);
  await button("Step +").click();
  await requireState("Forward step", async () => Math.abs(await phase() - (0.5 + 1 / 24)) < 0.00501);
  await button("Step −").click();
  await requireState("Backward step", async () => Math.abs(await phase() - 0.5) < 0.00001);
  if (await pressed("Play") !== "false") throw Error("Stepping started the playback clock");
  steps.push("step forward and backward at the same stopped phase");

  await direction(false);
  await setSlider("Speed", 0.1);
  await button("Play").click();
  await requireState("Forward playback", async () => await pressed("Play") === "true" && await phase() > 0.51);
  await button("Play").click();
  await requireState("Pause", async () => await pressed("Play") === "false");
  const paused = await phase();
  await ctx.panel("Results", false);
  await ctx.panel("Results", true);
  await requireState("Paused phase after reopening", async () => await pressed("Play") === "false" && Math.abs(await phase() - paused) < 0.00001);
  steps.push("play advances phase and pause survives reopening");

  await setSlider("Speed", 1);
  for (const sample of cases.filter(row => row.mode === "once" && !row.running)) {
    await direction(sample.reverse);
    await setSlider("Phase", sample.phase);
    await button("Play").click();
    await requireState("Once endpoint", async () => await pressed("Play") === "false" && Math.abs(await phase() - sample.after) < 0.00001);
    steps.push("Once stopped at " + sample.after + " during " + (sample.reverse ? "reverse" : "forward") + " playback");
  }
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("results-playback-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
