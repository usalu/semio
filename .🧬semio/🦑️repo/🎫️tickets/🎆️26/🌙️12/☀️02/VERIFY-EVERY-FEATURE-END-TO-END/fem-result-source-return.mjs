import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, address, label] = process.argv.slice(2);
assert.ok(["2d", "3d"].includes(dimension));
assert.match(label ?? "", /^[a-z0-9-]+$/u);
const url = new URL(address);
assert.equal(url.hostname, "127.0.0.1");
url.searchParams.set("plugin", "fem" + dimension);
url.searchParams.set("role", "editor");
const out = fileURLToPath(new URL("./🗑️generated/" + label + "/", import.meta.url));
const browser = await chromium.launch();
const context = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: out });
const evidence = { url: url.href };

async function sample() {
  const caption = await context.caption();
  if (dimension === "2d") return { caption };
  const host = context.page.locator('.semio-world-3d-host[data-instances-json][data-surface-id*="results"]').first();
  const positions = await host.evaluate(element => Object.fromEntries(
    JSON.parse(element.dataset.instancesJson).filter(instance => instance.interactionGranularityId === "node" && Array.isArray(instance.position))
      .map(instance => [instance.id, instance.position]),
  ));
  assert.ok(Object.keys(positions).length > 0, "Results carries authored structural nodes");
  return { caption, positions };
}

function difference(before, after) {
  const keys = Object.keys(before.positions);
  if (keys.length !== Object.keys(after.positions).length || !keys.every(key => key in after.positions)) return Infinity;
  return Math.max(...keys.map(key => Math.hypot(...before.positions[key].map((value, axis) => value - after.positions[key][axis]))));
}

async function selectAndWait(name, record, matches) {
  const source = context.page.getByRole("combobox", { name: "Source", exact: true }).first();
  const chosen = await context.chooseOption(source, new RegExp(name, "i"));
  assert.ok(chosen.ok, "the source menu contains " + name);
  const started = Date.now();
  const samples = [];
  evidence[record] = { samples };
  const elapsed = await context.until(async () => {
    const current = await sample();
    const delta = dimension === "3d" ? difference(evidence.dead, current) : undefined;
    const previous = samples.at(-1);
    if (!previous || previous.caption !== current.caption || previous.delta !== delta) {
      samples.push({ ms: Date.now() - started, caption: current.caption, delta });
    }
    evidence[record].state = current;
    return matches(current, delta);
  }, dimension === "3d" ? 35000 : 100000, 250);
  evidence[record].elapsed = elapsed;
  assert.ok(elapsed >= 0, name + " did not settle with its own results");
}

try {
  await context.init();
  await context.boot(180000);
  await context.panel("Results", true);
  assert.ok(await context.solved(120000) >= 0, "the default Dead Load solved");
  evidence.dead = await sample();
  await selectAndWait("Live", "live", (current, delta) => dimension === "3d"
    ? /^Case: live$/i.test(current.caption) && Number.isFinite(delta) && delta > 1e-6
    : /^Converged\b/.test(current.caption) && current.caption !== evidence.dead.caption);
  await selectAndWait("Dead", "returned", (current, delta) => dimension === "3d"
    ? /^Case: dead$/i.test(current.caption) && delta < 1e-8
    : /^Converged\b/.test(current.caption) && current.caption === evidence.dead.caption);
  assert.equal(context.consoleSince(0).fatal, 0, "the source round-trip has no fatal console entries");
  console.log(dimension, "Dead → Live → Dead restored the initial results");
} finally {
  await mkdir(out, { recursive: true });
  await writeFile(out + "/evidence.json", JSON.stringify(evidence, null, 2));
  await browser.close();
}
